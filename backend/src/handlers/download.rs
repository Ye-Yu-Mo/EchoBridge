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
