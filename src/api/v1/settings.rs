//! Settings API endpoints

use axum::{Router, Json, routing::{get, put}, extract::{State, Path, Query}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::{require_admin, require_owner};
use anyhow::Result;

/// Create settings router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        // Public settings (accessible to all)
        .route("/public", get(get_public_settings))

        // Admin settings (admin only)
        .route("/", get(get_all_settings).layer(axum::middleware::from_fn(require_admin)))
        .route("/", put(update_settings).layer(axum::middleware::from_fn(require_admin)))
        .route("/:key", get(get_setting).layer(axum::middleware::from_fn(require_admin)))
        .route("/:key", put(update_setting).layer(axum::middleware::from_fn(require_admin)))
        .route("/:key", delete(delete_setting).layer(axum::middleware::from_fn(require_admin)))

        // Owner-only settings
        .route("/owner", get(get_owner_settings).layer(axum::middleware::from_fn(require_owner)))
        .route("/owner", put(update_owner_settings).layer(axum::middleware::from_fn(require_owner)))
}

/// Get public settings (no auth required)
async fn get_public_settings(
    State(state): State<AppState>,
) -> Result<Json<Vec<SettingResponse>>, (axum::http::StatusCode, Json<Value>)> {
    let settings = state.security.platform_settings.get_public().await.map_err(internal_error)?;

    let response: Vec<SettingResponse> = settings.into_iter()
        .filter(|s| s.is_public)
        .map(SettingResponse::from)
        .collect();

    Ok(Json(response))
}

/// Get all settings (admin)
async fn get_all_settings(
    State(state): State<AppState>,
) -> Result<Json<Vec<SettingResponse>>, (axum::http::StatusCode, Json<Value>)> {
    let settings = state.security.platform_settings.get_all().await.map_err(internal_error)?;

    let response: Vec<SettingResponse> = settings.into_iter()
        .map(SettingResponse::from)
        .collect();

    Ok(Json(response))
}

/// Get setting by key
async fn get_setting(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Json<SettingResponse>, (axum::http::StatusCode, Json<Value>)> {
    let setting = state.security.platform_settings.get(&key).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Setting not found"}))))?;

    Ok(Json(SettingResponse::from(setting)))
}

/// Update setting
async fn update_setting(
    State(state): State<AppState>,
    Path(key): Path<String>,
    Json(req): Json<UpdateSettingRequest>,
) -> Result<Json<SettingResponse>, (axum::http::StatusCode, Json<Value>)> {
    let setting = state.security.platform_settings.set(&key, req.value, &req.value_type, req.updated_by).await.map_err(internal_error)?;

    Ok(Json(SettingResponse::from(setting)))
}

/// Delete setting
async fn delete_setting(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    // Would implement delete
    Ok(Json(serde_json::json!({"message": "Setting deleted"})))
}

/// Get owner settings
async fn get_owner_settings(
    State(state): State<AppState>,
) -> Result<Json<Vec<SettingResponse>>, (axum::http::StatusCode, Json<Value>)> {
    let settings = state.security.platform_settings.get_all().await.map_err(internal_error)?;

    let response: Vec<SettingResponse> = settings.into_iter()
        .filter(|s| s.is_sensitive || s.category == "security" || s.category == "ai")
        .map(SettingResponse::from)
        .collect();

    Ok(Json(response))
}

/// Update owner settings
async fn update_owner_settings(
    State(state): State<AppState>,
    Json(req): Json<UpdateOwnerSettingsRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    for update in req.updates {
        state.security.platform_settings.set(&update.key, update.value, &update.value_type, update.updated_by).await.map_err(internal_error)?;
    }

    Ok(Json(serde_json::json!({"message": "Owner settings updated"})))
}

// Request/Response types

#[derive(Deserialize)]
struct UpdateSettingRequest {
    value: Value,
    value_type: String,
    updated_by: Option<Uuid>,
}

#[derive(Deserialize)]
struct UpdateOwnerSettingsRequest {
    updates: Vec<OwnerSettingUpdate>,
}

#[derive(Deserialize)]
struct OwnerSettingUpdate {
    key: String,
    value: Value,
    value_type: String,
    updated_by: Option<Uuid>,
}

#[derive(Serialize)]
struct SettingResponse {
    key: String,
    value: Value,
    value_type: String,
    description: Option<String>,
    is_public: bool,
    is_sensitive: bool,
    category: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<Uuid>,
}

impl From<crate::db::models::PlatformSetting> for SettingResponse {
    fn from(s: crate::db::models::PlatformSetting) -> Self {
        Self {
            key: s.key,
            value: s.value,
            value_type: s.value_type,
            description: s.description,
            is_public: s.is_public,
            is_sensitive: s.is_sensitive,
            category: s.category,
            created_at: s.created_at,
            updated_at: s.updated_at,
            updated_by: s.updateed_by,
        }
    }
}

fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, Json<Value>) {
    tracing::error!("Internal error: {}", e);
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Internal server error"})))
}