//! AGENTS Session API endpoints

use axum::{Router, Json, routing::{get, post, put, delete}, extract::{State, Path, Query}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::require_member;
use crate::agents::state::AgentsState;
use anyhow::Result;

/// Create sessions router
pub fn create_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_sessions).layer(axum::middleware::from_fn(require_member)))
        .route("/", post(create_session).layer(axum::middleware::from_fn(require_member)))
        .route("/:id", get(get_session).layer(axum::middleware::from_fn(require_member)))
        .route("/:id", put(update_session).layer(axum::middleware::from_fn(require_member)))
        .route("/:id", delete(delete_session).layer(axum::middleware::from_fn(require_member)))
        .route("/:id/archive", post(archive_session).layer(axum::middleware::from_fn(require_member)))
}

/// List sessions for current user
async fn list_sessions(
    State(state): State<AppState>,
    Query(params): Query<ListSessionsParams>,
) -> Result<Json<PaginatedResponse<SessionResponse>>, (axum::http::StatusCode, Json<Value>)> {
    // Get user_id from auth (would be in request extensions)
    // For now, return empty response
    Ok(Json(PaginatedResponse {
        items: vec![],
        next_cursor: None,
        prev_cursor: None,
        has_more: false,
        total_count: None,
    }))
}

/// Create new session
async fn create_session(
    State(state): State<AppState>,
    Json(req): Json<CreateSessionRequest>,
) -> Result<Json<SessionResponse>, (axum::http::StatusCode, Json<Value>)> {
    let session = state.agents.session_manager
        .create_session(
            uuid::Uuid::nil(), // Would come from auth
            req.title,
            req.model_id,
            req.provider_id,
            req.system_prompt,
            req.temperature,
            req.max_tokens,
        ).await.map_err(internal_error)?;

    Ok(Json(SessionResponse::from(session)))
}

/// Get session by ID
async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<SessionResponse>, (axum::http::StatusCode, Json<Value>)> {
    let session = state.agents.session_manager.get_session(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Session not found"}))))?;

    Ok(Json(SessionResponse::from(session)))
}

/// Update session
async fn update_session(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateSessionRequest>,
) -> Result<Json<SessionResponse>, (axum::http::StatusCode, Json<Value>)> {
    let mut session = state.agents.session_manager.get_session(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Session not found"}))))?;

    if let Some(title) = req.title {
        session.title = Some(title);
    }
    if let Some(system_prompt) = req.system_prompt {
        session.system_prompt = system_prompt;
    }
    if let Some(temperature) = req.temperature {
        session.temperature = temperature;
    }
    if let Some(max_tokens) = req.max_tokens {
        session.max_tokens = Some(max_tokens);
    }
    if let Some(tool_choice) = req.tool_choice {
        session.tool_choice = tool_choice;
    }
    if let Some(metadata) = req.metadata {
        session.metadata = metadata;
    }

    session.updated_at = chrono::Utc::now();
    let session = state.agents.session_manager.update_session(&session).await.map_err(internal_error)?;

    Ok(Json(SessionResponse::from(session)))
}

/// Delete session
async fn delete_session(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    state.agents.session_manager.delete_session(id, uuid::Uuid::nil()).await.map_err(internal_error)?;
    Ok(Json(serde_json::json!({"message": "Session deleted"})))
}

/// Archive session
async fn archive_session(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    state.agents.session_manager.archive_session(id, uuid::Uuid::nil()).await.map_err(internal_error)?;
    Ok(Json(serde_json::json!({"message": "Session archived"})))
}

/// Request/Response types

#[derive(Deserialize)]
struct ListSessionsParams {
    limit: Option<u32>,
    cursor: Option<String>,
}

#[derive(Deserialize)]
struct CreateSessionRequest {
    title: Option<String>,
    model_id: Option<Uuid>,
    provider_id: Option<Uuid>,
    system_prompt: Option<String>,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
}

#[derive(Deserialize)]
struct UpdateSessionRequest {
    title: Option<String>,
    system_prompt: Option<String>,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
    tool_choice: Option<String>,
    metadata: Option<Value>,
}

#[derive(Serialize)]
struct SessionResponse {
    id: Uuid,
    user_id: Uuid,
    title: Option<String>,
    model_id: Option<Uuid>,
    provider_id: Option<Uuid>,
    system_prompt: Option<String>,
    temperature: f32,
    max_tokens: Option<u32>,
    tool_choice: String,
    metadata: Value,
    status: String,
    message_count: i32,
    total_tokens: i64,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    ended_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<crate::db::models::AgentSession> for SessionResponse {
    fn from(session: crate::db::models::AgentSession) -> Self {
        Self {
            id: session.id,
            user_id: session.user_id,
            title: session.title,
            model_id: session.model_id,
            provider_id: session.provider_id,
            system_prompt: session.system_prompt,
            temperature: session.temperature.to_string().parse().unwrap_or(0.7),
            max_tokens: session.max_tokens,
            tool_choice: session.tool_choice,
            metadata: session.metadata,
            status: session.status.to_string(),
            message_count: session.message_count,
            total_tokens: session.total_tokens,
            created_at: session.created_at,
            updated_at: session.updated_at,
            ended_at: session.ended_at,
        }
    }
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