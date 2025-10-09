mod db;
mod entity;
mod handlers;
mod models;
mod services;

use axum::{routing::get, Router};
use std::{path::PathBuf, sync::Arc};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::handlers::{download::download_handler, ws_transcribe_handler, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "echobridge_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Database setup
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./echobridge.db?mode=rwc".to_string());

    tracing::info!("Connecting to database: {}", database_url);
    let db = db::create_connection(&database_url).await?;

    tracing::info!("Running migrations...");
    db::run_migrations(&db).await?;

    // Initialize services
    let whisper_url =
        std::env::var("WHISPER_API_URL").unwrap_or_else(|_| "http://localhost:20001".to_string());
    let whisper = services::WhisperService::new(whisper_url);

    let translator = match (
        std::env::var("BAIDU_APPID").ok(),
        std::env::var("BAIDU_SECRET").ok(),
    ) {
        (Some(appid), Some(secret)) if !appid.is_empty() && !secret.is_empty() => {
            tracing::info!("Baidu Translation service enabled");
            Some(services::TranslatorService::new(appid, secret))
        }
        _ => {
            tracing::warn!("Baidu API credentials not configured, translation disabled");
            None
        }
    };

    // Application state
    let state = Arc::new(AppState {
        db,
        whisper,
        translator,
    });

    // Static asset service (default to frontend dist folder)
    let frontend_dist =
        std::env::var("FRONTEND_DIST_DIR").unwrap_or_else(|_| "../frontend/dist".to_string());
    let frontend_path = PathBuf::from(&frontend_dist);
    let index_path = frontend_path.join("index.html");

    if !index_path.exists() {
        tracing::warn!(
            "Frontend build not found at {} – SPA routes will return 404 until assets are built",
            index_path.display()
        );
    }
    let spa_fallback = ServeDir::new(frontend_path).not_found_service(ServeFile::new(index_path));

    // Build router
    let app = Router::new()
        .route("/ws/transcribe", get(ws_transcribe_handler))
        .route("/download/{task_id}/{format}", get(download_handler))
        .fallback_service(spa_fallback)
        .layer(CorsLayer::permissive())
        .with_state(state);

    // Start server
    let port = std::env::var("PORT").unwrap_or_else(|_| "20000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
