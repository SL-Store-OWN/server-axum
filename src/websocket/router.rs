//! WebSocket router for AGENTS

use axum::{
    extract::{ws::WebSocketUpgrade, State},
    response::Response,
    routing::get,
    Router,
};
use std::sync::Arc;
use crate::AppState;

/// Create WebSocket router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/ws", get(ws_handler))
        .route("/agents/ws", get(ws_handler))
}

/// WebSocket handler
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<crate::AppState>>,
) -> Response {
    ws.on_upgrade(|ws| handle_socket(ws, state))
}

/// Handle WebSocket connection
async fn handle_socket(ws: axum::extract::ws::WebSocket, state: Arc<crate::AppState>) {
    use crate::websocket::connection::WsConnection;
    use crate::agents::state::AgentsState;

    let (mut conn, _sender) = WsConnection::new();
    conn.handle_websocket(ws, state.agents.clone()).await;
}