use axum::{
    extract::{State, WebSocketUpgrade},
    response::Response,
};
use sea_orm::DatabaseConnection;
use std::sync::Arc;

pub mod download;
pub mod ws_handler;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub whisper: crate::services::WhisperService,
    pub translator: Option<crate::services::TranslatorService>,
}

pub async fn ws_transcribe_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> Response {
    ws.on_upgrade(move |socket| ws_handler::handle_transcription(socket, state))
}
