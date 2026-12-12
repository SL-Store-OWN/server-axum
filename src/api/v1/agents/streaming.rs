//! AGENTS Streaming API endpoints

use axum::{Router, routing::get, extract::{State, Path, Query, ws::WebSocketUpgrade}, response::Response};
use serde::Deserialize;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::require_member;
use crate::websocket::router::ws_handler;

/// Create streaming router
pub fn create_router() -> Router<AppState> {
    Router::new()
        .route("/ws", get(ws_handler))
        .route("/agents/ws", get(ws_handler))
}

/// WebSocket upgrade handler for AGENTS streaming
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(_state): State<AppState>,
) -> Response {
    ws.on_upgrade(|ws| async move {
        // WebSocket handling is done in websocket::connection
        // This is a placeholder - actual implementation in websocket module
    })
}

/// Streaming query parameters
#[derive(Deserialize)]
struct StreamingParams {
    session_id: Uuid,
    token: Option<String>, // JWT token for auth
}