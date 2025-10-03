use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use serde_json::json;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::entity::{transcription_segment, transcription_task};
use crate::handlers::AppState;
use crate::models::{TaskStatus, TranscriptionSegment, TranscriptionTask};
use crate::services::AudioBuffer;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

const _AUDIO_CHUNK_THRESHOLD: usize = 64_000; // unused: we process each chunk immediately now

pub async fn handle_transcription(socket: WebSocket, state: Arc<AppState>) {
    let (sender, receiver) = socket.split();

    if let Err(e) = handle_session(sender, receiver, state).await {
        tracing::error!("WebSocket session error: {}", e);
    }
}

async fn handle_session(
    mut sender: futures::stream::SplitSink<WebSocket, Message>,
    mut receiver: futures::stream::SplitStream<WebSocket>,
    state: Arc<AppState>,
) -> Result<()> {
    let task = create_task(&state).await?;
    let task_id = task.id.clone();

    send_json(&mut sender, json!({"task_id": &task_id, "status": "ready"})).await?;
    tracing::info!("Task created: {}", task_id);

    let audio_buffer = Arc::new(Mutex::new(AudioBuffer::new(task_id.clone())));
    let mut sequence_counter = 0i32;

    while let Some(msg) = receiver.next().await {
        match msg? {
            Message::Binary(data) => {
                handle_audio_chunk(
                    &mut sender,
                    &data,
                    &task_id,
                    &audio_buffer,
                    &mut sequence_counter,
                    &state,
                )
                .await?;
            }
            Message::Text(text) => {
                if text == "end" {
                    // Process remaining audio
                    process_remaining_audio(
                        &mut sender,
                        &task_id,
                        &audio_buffer,
                        &mut sequence_counter,
                        &state,
                    )
                    .await?;

                    finish_task(&mut sender, &task_id, &state).await?;
                    break;
                }
            }
            Message::Close(_) => {
                tracing::info!("Client closed: {}", task_id);
                break;
            }
            _ => {}
        }
    }

    Ok(())
}

async fn create_task(state: &AppState) -> Result<TranscriptionTask> {
    let task = TranscriptionTask::new();

    let active_model = transcription_task::ActiveModel {
        id: Set(task.id.clone()),
        created_at: Set(task.created_at),
        updated_at: Set(task.updated_at),
        status: Set(task.status.as_str().to_string()),
    };

    active_model.insert(&state.db).await?;

    Ok(task)
}

async fn handle_audio_chunk(
    sender: &mut futures::stream::SplitSink<WebSocket, Message>,
    data: &[u8],
    task_id: &str,
    audio_buffer: &Arc<Mutex<AudioBuffer>>,
    sequence_counter: &mut i32,
    state: &AppState,
) -> Result<()> {
    tracing::debug!("Audio chunk: {} bytes for task {}", data.len(), task_id);

    {
        let mut buffer = audio_buffer.lock().await;
        buffer.append(data).await.map_err(|e| {
            tracing::error!("Failed to append audio: {}", e);
            format!("Failed to save audio: {}", e)
        })?;
    }

    // Process immediately for real-time behavior
    process_audio_buffer(sender, task_id, audio_buffer, sequence_counter, state).await?;

    send_json(sender, json!({"status": "processing", "bytes": data.len()})).await?;
    Ok(())
}

async fn process_audio_buffer(
    sender: &mut futures::stream::SplitSink<WebSocket, Message>,
    task_id: &str,
    audio_buffer: &Arc<Mutex<AudioBuffer>>,
    sequence_counter: &mut i32,
    state: &AppState,
) -> Result<()> {
    // Save buffer to temporary file
    let audio_file = {
        let buffer = audio_buffer.lock().await;
        buffer.save_to_file().await?
    };

    tracing::info!("Processing audio file: {:?}", audio_file);

    // Transcribe audio using Whisper
    let original_text = state
        .whisper
        .transcribe(&audio_file)
        .await
        .unwrap_or_else(|e| {
            tracing::error!("Whisper transcribe failed: {}", e);
            format!("[Transcription failed: {}]", e)
        });

    // Translate using Baidu API if configured
    let translated_text = match &state.translator {
        Some(translator) => translator
            .translate(&original_text)
            .await
            .unwrap_or_else(|e| {
                tracing::error!("Baidu translation failed: {}", e);
                original_text.clone()
            }),
        None => original_text.clone(),
    };

    // Save to database
    let segment = TranscriptionSegment::new(
        task_id.to_string(),
        *sequence_counter,
        original_text.clone(),
        translated_text.clone(),
    );

    let active_model = transcription_segment::ActiveModel {
        id: Set(segment.id.clone()),
        task_id: Set(segment.task_id.clone()),
        sequence: Set(segment.sequence),
        original_text: Set(segment.original_text.clone()),
        translated_text: Set(segment.translated_text.clone()),
        start_time: Set(segment.start_time),
        end_time: Set(segment.end_time),
        created_at: Set(segment.created_at),
    };

    active_model.insert(&state.db).await?;

    // Send to frontend
    send_json(
        sender,
        json!({
            "original_text": original_text,
            "translated_text": translated_text,
            "sequence": *sequence_counter
        }),
    )
    .await?;

    *sequence_counter += 1;

    // Clear buffer
    audio_buffer.lock().await.clear();

    Ok(())
}

async fn process_remaining_audio(
    sender: &mut futures::stream::SplitSink<WebSocket, Message>,
    task_id: &str,
    audio_buffer: &Arc<Mutex<AudioBuffer>>,
    sequence_counter: &mut i32,
    state: &AppState,
) -> Result<()> {
    let buffer_size = audio_buffer.lock().await.size();

    if buffer_size > 0 {
        tracing::info!("Processing remaining {} bytes", buffer_size);
        process_audio_buffer(sender, task_id, audio_buffer, sequence_counter, state).await?;
        return Ok(());
    }

    Ok(())
}

async fn finish_task(
    sender: &mut futures::stream::SplitSink<WebSocket, Message>,
    task_id: &str,
    state: &AppState,
) -> Result<()> {
    let task = transcription_task::Entity::find_by_id(task_id.to_string())
        .one(&state.db)
        .await?
        .ok_or("Task not found")?;

    let mut active_model: transcription_task::ActiveModel = task.into();
    active_model.status = Set(TaskStatus::Completed.as_str().to_string());
    active_model.updated_at = Set(chrono::Utc::now());
    active_model.update(&state.db).await?;

    send_json(sender, json!({"status": "completed", "task_id": task_id})).await
}

async fn send_json(
    sender: &mut futures::stream::SplitSink<WebSocket, Message>,
    value: serde_json::Value,
) -> Result<()> {
    sender
        .send(Message::Text(value.to_string().into()))
        .await
        .map_err(|e| e.into())
}
