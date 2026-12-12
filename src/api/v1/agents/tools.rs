//! AGENTS Tools API endpoints

use axum::{Router, Json, routing::get, extract::{State, Path, Query}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::{require_member, require_admin};
use crate::agents::tool_registry::{ToolRegistry, ToolDefinition};
use anyhow::Result;

/// Create tools router
pub fn create_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_tools).layer(axum::middleware::from_fn(require_member)))
        .route("/:name", get(get_tool).layer(axum::middleware::from_fn(require_member)))
        .route("/schemas", get(get_function_schemas).layer(axum::middleware::from_fn(require_member)))
        .route("/admin", post(create_tool).layer(axum::middleware::from_fn(require_admin)))
        .route("/admin/:name", put(update_tool).layer(axum::middleware::from_fn(require_admin)))
        .route("/admin/:name", delete(delete_tool).layer(axum::middleware::from_fn(require_admin)))
}

/// List all available tools for current user role
async fn list_tools(
    State(state): State<AppState>,
    // user_role would come from auth middleware
) -> Result<Json<Vec<ToolResponse>>, (axum::http::StatusCode, Json<Value>)> {
    // Would get tools from tool_registry.get_tools_for_role(user_role)
    Ok(Json(vec![]))
}

/// Get tool by name
async fn get_tool(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<ToolResponse>, (axum::http::StatusCode, Json<Value>)> {
    // Would get tool from registry
    Err((axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Tool not found"}))))
}

/// Get function schemas for OpenAI function calling
async fn get_function_schemas(
    State(state): State<AppState>,
    // user_role from auth
) -> Result<Json<Vec<Value>>, (axum::http::StatusCode, Json<Value>)> {
    // Would return tool_registry.get_function_schemas_for_role(user_role)
    Ok(Json(vec![]))
}

/// Create tool (admin only)
async fn create_tool(
    State(state): State<AppState>,
    Json(req): Json<CreateToolRequest>,
) -> Result<Json<ToolResponse>, (axum::http::StatusCode, Json<Value>)> {
    // Would create tool in database
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"}))))
}

/// Update tool (admin only)
async fn update_tool(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(req): Json<UpdateToolRequest>,
) -> Result<Json<ToolResponse>, (axum::http::StatusCode, Json<Value>)> {
    // Would update tool in database
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"}))))
}

/// Delete tool (admin only)
async fn delete_tool(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    // Would delete tool from database
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"}))))
}

#[derive(Deserialize)]
struct CreateToolRequest {
    name: String,
    display_name: String,
    description: String,
    parameters: Value,
    required_roles: Vec<crate::db::models::UserRole>,
    category: Option<String>,
    rate_limit_rpm: Option<u32>,
}

#[derive(Deserialize)]
struct UpdateToolRequest {
    display_name: Option<String>,
    description: Option<String>,
    parameters: Option<Value>,
    required_roles: Option<Vec<crate::db::models::UserRole>>,
    is_enabled: Option<bool>,
    category: Option<String>,
    rate_limit_rpm: Option<u32>,
}

#[derive(Serialize)]
struct ToolResponse {
    id: Uuid,
    name: String,
    display_name: String,
    description: String,
    parameters: Value,
    required_roles: Vec<crate::db::models::UserRole>,
    is_enabled: bool,
    category: Option<String>,
    rate_limit_rpm: Option<u32>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, Json<Value>) {
    tracing::error!("Internal error: {}", e);
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Internal server error"})))
}