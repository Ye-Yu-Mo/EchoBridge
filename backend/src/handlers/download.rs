use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use chrono::Local;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use std::sync::Arc;

use crate::entity::{transcription_segment, transcription_task};
use crate::handlers::AppState;
use crate::models::TranscriptionSegment;
use crate::services::ExportService;

pub async fn download_handler(
    Path((task_id, format)): Path<(String, String)>,
    State(state): State<Arc<AppState>>,
) -> Result<Response, StatusCode> {
    // Fetch segments from database
    let segment_models = transcription_segment::Entity::find()
        .filter(transcription_segment::Column::TaskId.eq(&task_id))
        .order_by_asc(transcription_segment::Column::Sequence)
        .all(&state.db)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch segments: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    if segment_models.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }

    let task_record = transcription_task::Entity::find_by_id(task_id.clone())
        .one(&state.db)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch task: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    let timestamp = task_record
        .updated_at
        .with_timezone(&Local)
        .format("%Y%m%d-%H%M%S")
        .to_string();
    let base_name = if timestamp.is_empty() {
        task_id.clone()
    } else {
        timestamp
    };

    // Convert SeaORM models to TranscriptionSegment
    let segments: Vec<TranscriptionSegment> = segment_models
        .into_iter()
        .map(|m| TranscriptionSegment {
            id: m.id,
            task_id: m.task_id,
            sequence: m.sequence,
            original_text: m.original_text,
            translated_text: m.translated_text,
            start_time: m.start_time,
            end_time: m.end_time,
            created_at: m.created_at,
        })
        .collect();

    let (content, filename, content_type) = match format.as_str() {
        "txt" => (
            ExportService::export_txt(&segments).into_bytes(),
            format!("{}.txt", base_name),
            "text/plain",
        ),
        "docx" => {
            let content = ExportService::export_docx(&segments).map_err(|e| {
                tracing::error!("Failed to export DOCX: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
            (
                content,
                format!("{}.docx", base_name),
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            )
        }
        "audio" => {
            let temp_dir = std::path::PathBuf::from("./tmp/audio");
            let output_path = temp_dir.join(format!("{}_merged.webm", task_id));

            // Find all chunk files for this task
            let mut entries = tokio::fs::read_dir(&temp_dir).await.map_err(|e| {
                tracing::error!("Failed to read temp directory: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

            let mut chunk_paths = Vec::new();
            while let Some(entry) = entries.next_entry().await.map_err(|e| {
                tracing::error!("Failed to read directory entry: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })? {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();
                if name_str.starts_with(&format!("{}_chunk_", task_id))
                    && name_str.ends_with(".webm")
                {
                    chunk_paths.push(entry.path());
                }
            }

            if chunk_paths.is_empty() {
                tracing::warn!("No audio chunks found for task: {}", task_id);
                return Err(StatusCode::NOT_FOUND);
            }

            // Sort chunks by name (chunk_0000, chunk_0001, ...)
            chunk_paths.sort();

            // Create ffmpeg concat file
            let concat_list_path = temp_dir.join(format!("{}_concat.txt", task_id));
            let mut concat_content = String::new();
            for path in &chunk_paths {
                concat_content.push_str(&format!("file '{}'\n", path.display()));
            }

            tokio::fs::write(&concat_list_path, concat_content)
                .await
                .map_err(|e| {
                    tracing::error!("Failed to write concat list: {}", e);
                    StatusCode::INTERNAL_SERVER_ERROR
                })?;

            // Run ffmpeg to concatenate chunks
            let output = tokio::process::Command::new("ffmpeg")
                .args(&[
                    "-f",
                    "concat",
                    "-safe",
                    "0",
                    "-i",
                    concat_list_path.to_str().unwrap(),
                    "-c",
                    "copy",
                    "-y",
                    output_path.to_str().unwrap(),
                ])
                .output()
                .await
                .map_err(|e| {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        tracing::error!("ffmpeg binary not found: {}", e);
                        StatusCode::SERVICE_UNAVAILABLE
                    } else {
                        tracing::error!("Failed to run ffmpeg: {}", e);
                        StatusCode::INTERNAL_SERVER_ERROR
                    }
                })?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                tracing::error!("ffmpeg concat failed: {}", stderr);
                return Err(StatusCode::INTERNAL_SERVER_ERROR);
            }

            // Read merged audio
            let content = tokio::fs::read(&output_path).await.map_err(|e| {
                tracing::error!("Failed to read merged audio: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

            // Cleanup temporary files
            let _ = tokio::fs::remove_file(&concat_list_path).await;
            let _ = tokio::fs::remove_file(&output_path).await;
            for path in &chunk_paths {
                if let Err(e) = tokio::fs::remove_file(path).await {
                    tracing::warn!("Failed to remove chunk file {:?}: {}", path, e);
                }
            }

            (content, format!("{}.webm", base_name), "audio/webm")
        }
        _ => return Err(StatusCode::BAD_REQUEST),
    };

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", filename),
            ),
        ],
        content,
    )
        .into_response())
}
