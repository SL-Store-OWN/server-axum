//! Admin API endpoints

use axum::{Router, Json, routing::{get, post, put, delete}, extract::{State, Path, Query}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::{require_admin, get_current_user};
use anyhow::Result;

/// Create admin router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        // Dashboard
        .route("/dashboard", get(get_dashboard).layer(axum::middleware::from_fn(require_admin)))

        // User management
        .route("/users", get(list_users).layer(axum::middleware::from_fn(require_admin)))
        .route("/users/:id", get(get_user).layer(axum::middleware::from_fn(require_admin)))
        .route("/users/:id", put(update_user).layer(axum::middleware::from_fn(require_admin)))
        .route("/users/:id/suspend", post(suspend_user).layer(axum::middleware::from_fn(require_admin)))
        .route("/users/:id/ban", post(ban_user).layer(axum::middleware::from_fn(require_admin)))

        // Order management
        .route("/orders", get(list_all_orders).layer(axum::middleware::from_fn(require_admin)))
        .route("/orders/:id", get(get_order).layer(axum::middleware::from_fn(require_admin)))
        .route("/orders/:id/status", put(update_order_status).layer(axum::middleware::from_fn(require_admin)))

        // Item management
        .route("/items", get(list_all_items).layer(axum::middleware::from_fn(require_admin)))
        .route("/items", post(create_item).layer(axum::middleware::from_fn(require_admin)))
        .route("/items/:id", put(update_item).layer(axum::middleware::from_fn(require_admin)))
        .route("/items/:id/archive", post(archive_item).layer(axum::middleware::from_fn(require_admin)))

        // AI key management
        .route("/ai-keys", get(list_ai_keys).layer(axum::middleware::from_fn(require_admin)))
        .route("/ai-keys", post(add_ai_key).layer(axum::middleware::from_fn(require_admin)))
        .route("/ai-keys/:id/revoke", post(revoke_ai_key).layer(axum::middleware::from_fn(require_admin)))
        .route("/ai-keys/:id/rotate", post(rotate_ai_key).layer(axum::middleware::from_fn(require_admin)))

        // Analytics
        .route("/analytics", get(get_analytics).layer(axum::middleware::from_fn(require_admin)))

        // Platform settings
        .route("/settings", get(get_platform_settings).layer(axum::middleware::from_fn(require_admin)))
        .route("/settings", put(update_platform_settings).layer(axum::middleware::from_fn(require_admin)))
}

/// Dashboard response
#[derive(Serialize)]
struct DashboardResponse {
    total_users: u64,
    total_orders: u64,
    total_revenue_cents: i64,
    total_items: u64,
    pending_orders: u64,
    active_sessions: u64,
    ai_usage_today: AiUsageStats,
}

#[derive(Serialize)]
struct AiUsageStats {
    total_requests: u64,
    total_tokens: u64,
    total_cost_usd: f64,
    by_provider: std::collections::HashMap<String, ProviderUsage>,
}

#[derive(Serialize)]
struct ProviderUsage {
    requests: u64,
    tokens: u64,
    cost_usd: f64,
}

/// Get admin dashboard
async fn get_dashboard(
    State(_state): State<AppState>,
) -> Result<Json<DashboardResponse>, (axum::http::StatusCode, Json<Value>)> {
    // Would query database for stats
    Ok(Json(DashboardResponse {
        total_users: 0,
        total_orders: 0,
        total_revenue_cents: 0,
        total_items: 0,
        pending_orders: 0,
        active_sessions: 0,
        ai_usage_today: AiUsageStats {
            total_requests: 0,
            total_tokens: 0,
            total_cost_usd: 0.0,
            by_provider: std::collections::HashMap::new(),
        },
    }))
}

/// List users
async fn list_users(
    State(_state): State<AppState>,
    Query(params): Query<ListUsersParams>,
) -> Result<Json<PaginatedResponse<UserResponse>>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(PaginatedResponse {
        items: vec![],
        next_cursor: None,
        prev_cursor: None,
        has_more: false,
        total_count: None,
    }))
}

/// Get user by ID
async fn get_user(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "User not found"}))))
}

/// Update user
async fn update_user(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"}))))
}

/// Suspend user
async fn suspend_user(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "User suspended"})))
}

/// Ban user
async fn ban_user(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "User banned"})))
}

/// List all orders
async fn list_all_orders(
    State(_state): State<AppState>,
    Query(params): Query<ListOrdersParams>,
) -> Result<Json<PaginatedResponse<OrderResponse>>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(PaginatedResponse {
        items: vec![],
        next_cursor: None,
        prev_cursor: None,
        has_more: false,
        total_count: None,
    }))
}

/// Get order
async fn get_order(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Order not found"}))))
}

/// Update order status
async fn update_order_status(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateOrderStatusRequest>,
) -> Result<Json<OrderResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"}))))
}

/// List all items
async fn list_all_items(
    State(_state): State<AppState>,
    Query(params): Query<ListItemsParams>,
) -> Result<Json<PaginatedResponse<ItemResponse>>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(PaginatedResponse {
        items: vec![],
        next_cursor: None,
        prev_cursor: None,
        has_more: false,
        total_count: None,
    }))
}

/// Create item (admin)
async fn create_item(
    State(_state): State<AppState>,
    Json(req): Json<CreateItemRequest>,
) -> Result<Json<ItemResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"})))
}

/// Update item (admin)
async fn update_item(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateItemRequest>,
) -> Result<Json<ItemResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"})))
}

/// Archive item
async fn archive_item(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "Item archived"})))
}

/// List AI keys
async fn list_ai_keys(
    State(_state): State<AppState>,
) -> Result<Json<Vec<AiKeyResponse>>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(vec![]))
}

/// Add AI key
async fn add_ai_key(
    State(_state): State<AppState>,
    Json(req): Json<AddAiKeyRequest>,
) -> Result<Json<AiKeyResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"})))
}

/// Revoke AI key
async fn revoke_ai_key(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "AI key revoked"})))
}

/// Rotate AI key
async fn rotate_ai_key(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<AiKeyResponse>, (axum::http::StatusCode, Json<Value>)> {
    Err((axum::http::StatusCode::NOT_IMPLEMENTED, Json(serde_json::json!({"error": "Not implemented"})))
}

/// Get analytics
async fn get_analytics(
    State(_state): State<AppState>,
    Query(params): Query<AnalyticsParams>,
) -> Result<Json<AnalyticsResponse>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(AnalyticsResponse {
        period: params.period.unwrap_or_else(|| "day".to_string()),
        orders: OrderAnalytics { total: 0, revenue_cents: 0, avg_order_value_cents: 0 },
        users: UserAnalytics { total: 0, new: 0, active: 0 },
        items: ItemAnalytics { total: 0, sold: 0, revenue_cents: 0 },
        ai: AiAnalytics { total_requests: 0, total_tokens: 0, total_cost_usd: 0.0, by_provider: std::collections::HashMap::new() },
    }))
}

/// Get platform settings
async fn get_platform_settings(
    State(_state): State<AppState>,
) -> Result<Json<Vec<PlatformSettingResponse>>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(vec![]))
}

/// Update platform settings
async fn update_platform_settings(
    State(_state): State<AppState>,
    Json(req): Json<UpdatePlatformSettingsRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    Ok(Json(serde_json::json!({"message": "Settings updated"})))
}

// Request/Response types

#[derive(Deserialize)]
struct ListUsersParams {
    limit: Option<u32>,
    cursor: Option<String>,
    role: Option<String>,
    status: Option<String>,
}

#[derive(Deserialize)]
struct UpdateUserRequest {
    display_name: Option<String>,
    email: Option<String>,
    role: Option<String>,
    status: Option<String>,
}

#[derive(Deserialize)]
struct ListOrdersParams {
    limit: Option<u32>,
    cursor: Option<String>,
    status: Option<String>,
    user_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct UpdateOrderStatusRequest {
    status: String,
    cancel_reason: Option<String>,
}

#[derive(Deserialize)]
struct ListItemsParams {
    limit: Option<u32>,
    cursor: Option<String>,
    status: Option<String>,
    visibility: Option<String>,
}

#[derive(Deserialize)]
struct CreateItemRequest {
    sku: String,
    name: String,
    slug: String,
    description: String,
    short_description: Option<String>,
    price_cents: i64,
    currency: Option<String>,
    stock_quantity: Option<i32>,
    low_stock_threshold: Option<i32>,
    visibility: Option<String>,
    featured: Option<bool>,
    sort_order: Option<i32>,
    metadata: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct UpdateItemRequest {
    sku: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    description: Option<String>,
    short_description: Option<String>,
    price_cents: Option<i64>,
    currency: Option<String>,
    stock_quantity: Option<i32>,
    low_stock_threshold: Option<i32>,
    status: Option<String>,
    visibility: Option<String>,
    featured: Option<bool>,
    sort_order: Option<i32>,
    metadata: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct AnalyticsParams {
    period: Option<String>, // day, week, month, year
    start_date: Option<chrono::DateTime<chrono::Utc>>,
    end_date: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Deserialize)]
struct AddAiKeyRequest {
    provider_id: Uuid,
    key: String,
    label: Option<String>,
}

#[derive(Deserialize)]
struct UpdatePlatformSettingsRequest {
    settings: Vec<PlatformSettingUpdate>,
}

#[derive(Deserialize)]
struct PlatformSettingUpdate {
    key: String,
    value: serde_json::Value,
    value_type: String,
    is_public: Option<bool>,
    is_sensitive: Option<bool>,
    category: Option<String>,
}

#[derive(Serialize)]
struct UserResponse {
    id: Uuid,
    email: String,
    display_name: String,
    avatar_url: Option<String>,
    role: String,
    status: String,
    email_verified: bool,
    last_login_at: Option<chrono::DateTime<chrono::Utc>>,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct OrderResponse {
    id: Uuid,
    order_number: String,
    user_id: Uuid,
    status: String,
    subtotal_cents: i64,
    tax_cents: i64,
    shipping_cents: i64,
    total_cents: i64,
    currency: String,
    placed_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct ItemResponse {
    id: Uuid,
    sku: String,
    name: String,
    slug: String,
    description: String,
    price_cents: i64,
    currency: String,
    stock_quantity: i32,
    status: String,
    visibility: String,
    featured: bool,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct AiKeyResponse {
    id: Uuid,
    provider_id: Uuid,
    key_prefix: String,
    key_suffix: String,
    label: Option<String>,
    is_active: bool,
    is_healthy: bool,
    last_checked_at: Option<chrono::DateTime<chrono::Utc>>,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct AnalyticsResponse {
    period: String,
    orders: OrderAnalytics,
    users: UserAnalytics,
    items: ItemAnalytics,
    ai: AiAnalytics,
}

#[derive(Serialize)]
struct OrderAnalytics {
    total: u64,
    revenue_cents: i64,
    avg_order_value_cents: i64,
}

#[derive(Serialize)]
struct UserAnalytics {
    total: u64,
    new: u64,
    active: u64,
}

#[derive(Serialize)]
struct ItemAnalytics {
    total: u64,
    sold: u64,
    revenue_cents: i64,
}

#[derive(Serialize)]
struct AiAnalytics {
    total_requests: u64,
    total_tokens: u64,
    total_cost_usd: f64,
    by_provider: std::collections::HashMap<String, ProviderUsage>,
}

#[derive(Serialize)]
struct ProviderUsage {
    requests: u64,
    tokens: u64,
    cost_usd: f64,
}

#[derive(Serialize)]
struct PlatformSettingResponse {
    key: String,
    value: serde_json::Value,
    value_type: String,
    description: Option<String>,
    is_public: bool,
    category: String,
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