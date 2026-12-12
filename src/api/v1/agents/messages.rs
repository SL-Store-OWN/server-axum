//! AGENTS Messages API endpoints

use axum::{Router, Json, routing::{get, post}, extract::{State, Path, Query}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::require_member;
use anyhow::Result;

/// Create messages router
pub fn create_router() -> Router<AppState> {
    Router::new()
        .route("/:session_id", get(list_messages).layer(axum::middleware::from_fn(require_member)))
        .route("/:session_id", post(send_message).layer(axum::middleware::from_fn(require_member)))
}

/// List messages for a session
async fn list_messages(
    State(_state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Query(params): Query<ListMessagesParams>,
) -> Result<Json<PaginatedResponse<MessageResponse>>, (axum::http::StatusCode, Json<Value>)> {
    // Would fetch messages from session
    Ok(Json(PaginatedResponse {
        items: vec![],
        next_cursor: None,
        prev_cursor: None,
        has_more: false,
        total_count: None,
    }))
}

/// Send a message (non-streaming)
async fn send_message(
    State(_state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(req): Json<SendMessageRequest>,
) -> Result<Json<MessageResponse>, (axum::http::StatusCode, Json<Value>)> {
    // Would process message through message_processor
    Ok(Json(MessageResponse {
        id: uuid::Uuid::new_v4(),
        session_id,
        role: "assistant".to_string(),
        content: Some("Response would be generated here".to_string()),
        tool_calls: None,
        token_count: 0,
        status: "completed".to_string(),
        created_at: chrono::Utc::now(),
    }))
}

#[derive(Deserialize)]
struct ListMessagesParams {
    limit: Option<u32>,
    cursor: Option<String>,
}

#[derive(Deserialize)]
struct SendMessageRequest {
    content: String,
}

#[derive(Serialize)]
struct MessageResponse {
    id: Uuid,
    session_id: Uuid,
    role: String,
    content: Option<String>,
    tool_calls: Option<Value>,
    token_count: i32,
    status: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct PaginatedResponse<T> {
    items: Vec<T>,
    next_cursor: Option<String>,
    prev_cursor: Option<String>,
    has_more: bool,
    total_count: Option<u64>,
}

fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, Json<Value>) {
    tracing::error!("Internal error: {}", e);
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Internal server error"})))
}