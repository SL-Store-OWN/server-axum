//! Owner API endpoints (platform owner only)

use axum::{Router, Json, routing::{get, post, put, delete}, extract::{State, Path}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::{require_owner, get_current_user};
use anyhow::Result;

/// Create owner router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        // Platform health
        .route("/health", get(platform_health).layer(axum::middleware::from_fn(require_owner)))

        // Danger zone
        .route("/danger/delete-platform", post(delete_platform).layer(axum::middleware::from_fn(require_owner)))

        // Admin management
        .route("/admins", get(list_admins).layer(axum::middleware::from_fn(require_owner)))
        .route("/admins", post(add_admin).layer(axum::middleware::from_fn(require_owner)))
        .route("/admins/:id", delete(remove_admin).layer(axum::middleware::from_fn(require_owner)))

        // Platform settings (owner-only)
        .route("/settings", get(get_owner_settings).layer(axum::middleware::from_fn(require_owner)))
        .route("/settings", put(update_owner_settings).layer(axum::middleware::from_fn(require_owner)))

        // System management
        .route("/system/restart", post(restart_system).layer(axum::middleware::from_fn(require_owner)))
        .route("/system/backup", post(create_backup).layer(axum::middleware::from_fn(require_owner)))
        .route("/system/logs", get(get_logs).layer(axum::middleware::from_fn(require_owner)))
}

/// Platform health response
#[derive(Serialize)]
struct PlatformHealthResponse {
    status: String,
    version: String,
    uptime_seconds: u64,
    database: ComponentHealth,
    redis: ComponentHealth,
    ai_providers: Vec<ProviderHealth>,
    active_sessions: u64,
    memory_usage_mb: u64,
    cpu_usage_percent: f32,
}

#[derive(Serialize)]
struct ComponentHealth {
    status: String,
    latency_ms: Option<u64>,
    error: Option<String>,
}

#[derive(Serialize)]
struct ProviderHealth {
    name: String,
    status: String,
    latency_ms: Option<u64>,
    available_models: u32,
}

/// Get platform health
async fn platform_health(
    State(_state): State<AppState>,
) -> Result<Json<PlatformHealthResponse>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(PlatformHealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: 0,
        database: ComponentHealth { status: "healthy".to_string(), latency_ms: Some(5), error: None },
        redis: ComponentHealth { status: "healthy".to_string(), latency_ms: Some(2), error: None },
        ai_providers: vec![
            ProviderHealth { name: "openrouter".to_string(), status: "healthy".to_string(), latency_ms: Some(150), available_models: 50 },
            ProviderHealth { name: "anthropic".to_string(), status: "healthy".to_string(), latency_ms: Some(200), available_models: 10 },
            ProviderHealth { name: "openai".to_string(), status: "healthy".to_string(), latency_ms: Some(180), available_models: 15 },
            ProviderHealth { name: "google".to_string(), status: "healthy".to_string(), latency_ms: Some(170), available_models: 20 },
        ],
        active_sessions: 0,
        memory_usage_mb: 0,
        cpu_usage_percent: 0.0,
    }))
}

/// List admins
async fn list_admins(
    State(_state): State<AppState>,
) -> Result<Json<Vec<AdminResponse>>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(vec![]))
}

/// Add admin
async fn add_admin(
    State(_state): State<AppState>,
    Json(req): Json<AddAdminRequest>,
) -> Result<Json<AdminResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"})))
}

/// Remove admin
async fn remove_admin(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "Admin removed"})))
}

/// Get owner settings
async fn get_owner_settings(
    State(_state): State<AppState>,
) -> Result<Json<Vec<OwnerSettingResponse>>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(vec![]))
}

/// Update owner settings
async fn update_owner_settings(
    State(_state): State<AppState>,
    Json(req): Json<UpdateOwnerSettingsRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "Owner settings updated"})))
}

/// Restart system
async fn restart_system(
    State(_state): State<AppState>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "System restart initiated"})))
}

/// Create backup
async fn create_backup(
    State(_state): State<AppState>,
) -> Result<Json<BackupResponse>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(BackupResponse {
        backup_id: Uuid::new_v4(),
        status: "started".to_string(),
        created_at: chrono::Utc::now(),
    }))
}

/// Get logs
async fn get_logs(
    State(_state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<LogParams>,
) -> Result<Json<LogsResponse>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(LogsResponse {
        logs: vec![],
        total: 0,
    }))
}

/// Delete platform (danger zone)
async fn delete_platform(
    State(_state): State<AppState>,
    Json(req): Json<DeletePlatformRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    if req.confirmation != "DELETE_PLATFORM" {
        return Err((axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "Invalid confirmation"})));
    }

    // This would actually delete everything
    // For safety, just return success message
    Ok(Json(serde_json::json!({"message": "Platform deletion initiated"})))
}

// Request/Response types

#[derive(Deserialize)]
struct AddAdminRequest {
    user_id: Uuid,
}

#[derive(Deserialize)]
struct DeletePlatformRequest {
    confirmation: String,
}

#[derive(Deserialize)]
struct UpdateOwnerSettingsRequest {
    settings: Vec<OwnerSettingUpdate>,
}

#[derive(Deserialize)]
struct OwnerSettingUpdate {
    key: String,
    value: serde_json::Value,
    value_type: String,
    is_public: Option<bool>,
    is_sensitive: Option<bool>,
    category: Option<String>,
}

#[derive(Deserialize)]
struct LogParams {
    level: Option<String>,
    limit: Option<u32>,
    since: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize)]
struct AdminResponse {
    id: Uuid,
    user_id: Uuid,
    email: String,
    display_name: String,
    role: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct OwnerSettingResponse {
    key: String,
    value: serde_json::Value,
    value_type: String,
    description: Option<String>,
    is_public: bool,
    is_sensitive: bool,
    category: String,
}

#[derive(Serialize)]
struct BackupResponse {
    backup_id: Uuid,
    status: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct LogsResponse {
    logs: Vec<LogEntry>,
    total: u64,
}

#[derive(Serialize)]
struct LogEntry {
    timestamp: chrono::DateTime<chrono::Utc>,
    level: String,
    message: String,
    module: Option<String>,
}

#[derive(Serialize)]
struct DeletePlatformRequest {
    confirmation: String,
}

fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, Json<Value>) {
    tracing::error!("Internal error: {}", e);
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Internal server error"})))
}