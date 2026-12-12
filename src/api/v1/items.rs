//! Items API endpoints

use axum::{Router, Json, routing::{get, post, put, delete}, extract::{Path, State, Query, Multipart}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::{require_role, get_current_user_role};
use crate::db::models::{Item, ItemStatus, ItemVisibility, ItemImage, PaginationParams, PaginatedResponse};
use crate::db::repositories::ItemRepository;
use anyhow::Result;
use std::sync::Arc;

/// Create items router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        // Public endpoints
        .route("/", get(list_items))
        .route("/search", get(search_items))
        .route("/:slug", get(get_item_by_slug))
        .route("/:id/images", get(get_item_images))

        // Owner-only endpoints
        .route("/", post(create_item).layer(axum::middleware::from_fn(require_owner)))
        .route("/:id", put(update_item).layer(axum::middleware::from_fn(require_owner)))
        .route("/:id", delete(delete_item).layer(axum::middleware::from_fn(require_owner)))
        .route("/:id/images", post(add_item_image).layer(axum::middleware::from_fn(require_owner)))
}

/// Require owner role middleware
async fn require_owner(
    State(state): State<AppState>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, (axum::http::StatusCode, Json<Value>)> {
    let role = get_current_user_role(&request).ok_or((
        axum::http::StatusCode::UNAUTHORIZED,
        Json(json!({"error": "Authentication required"}))
    ))?;

    if role != crate::db::models::UserRole::Owner {
        return Err((
            axum::http::StatusCode::FORBIDDEN,
            Json(json!({"error": "Owner access required"}))
        ));
    }

    Ok(next.run(request).await)
}

/// List items (public explore - cursor pagination, 10 items)
async fn list_items(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Item>>, (axum::http::StatusCode, Json<Value>)> {
    // Explore page loads 10 items at a time
    let mut params = params;
    params.limit = Some(params.limit.unwrap_or(10).min(50));

    let repo = ItemRepository::new(state.db.pool().clone());
    let response = repo.list_published(params).await.map_err(internal_error)?;

    Ok(Json(response))
}

/// Search items
async fn search_items(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Result<Json<PaginatedResponse<Item>>, (axum::http::StatusCode, Json<Value>)> {
    let repo = ItemRepository::new(state.db.pool().clone());

    let mut pagination = PaginationParams {
        limit: params.limit,
        cursor: params.cursor,
        direction: params.direction,
    };
    pagination.limit = Some(pagination.limit.unwrap_or(20).min(50));

    let response = repo.search(&params.query, pagination).await.map_err(internal_error)?;

    Ok(Json(response))
}

/// Get item by slug (public detail page)
async fn get_item_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Item>, (axum::http::StatusCode, Json<Value>)> {
    let repo = ItemRepository::new(state.db.pool().clone());
    let item = repo.get_by_slug(&slug).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Item not found"}))))?;

    Ok(Json(item))
}

/// Get item images
async fn get_item_images(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<ItemImage>>, (axum::http::StatusCode, Json<Value>)> {
    let repo = ItemRepository::new(state.db.pool().clone());

    // Verify item exists
    let _item = repo.get_by_id(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Item not found"}))))?;

    let images = repo.get_images(id).await.map_err(internal_error)?;

    Ok(Json(images))
}

/// Create item request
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
    visibility: Option<ItemVisibility>,
    featured: Option<bool>,
    sort_order: Option<i32>,
    metadata: Option<Value>,
}

/// Create item (owner only)
async fn create_item(
    State(state): State<AppState>,
    Json(req): Json<CreateItemRequest>,
) -> Result<Json<Item>, (axum::http::StatusCode, Json<Value>)> {
    // Get owner user ID from auth
    let owner_id = get_owner_id(&state).await?;

    let now = chrono::Utc::now();
    let item = Item {
        id: Uuid::new_v4(),
        sku: req.sku,
        name: req.name,
        slug: req.slug,
        description: req.description,
        short_description: req.short_description,
        price_cents: req.price_cents,
        currency: req.currency.unwrap_or_else(|| "USD".to_string()),
        stock_quantity: req.stock_quantity.unwrap_or(0),
        low_stock_threshold: req.low_stock_threshold.unwrap_or(5),
        status: ItemStatus::Draft,
        visibility: req.visibility.unwrap_or(ItemVisibility::Public),
        featured: req.featured.unwrap_or(false),
        sort_order: req.sort_order.unwrap_or(0),
        metadata: req.metadata.unwrap_or_else(|| Value::Object(serde_json::Map::new())),
        published_at: None,
        created_by: owner_id,
        updated_by: owner_id,
        created_at: now,
        updated_at: now,
        deleted_at: None,
    };

    let repo = ItemRepository::new(state.db.pool().clone());
    let item = repo.create(&item).await.map_err(internal_error)?;

    Ok(Json(item))
}

/// Update item request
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
    status: Option<ItemStatus>,
    visibility: Option<ItemVisibility>,
    featured: Option<bool>,
    sort_order: Option<i32>,
    metadata: Option<Value>,
}

/// Update item (owner only)
async fn update_item(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateItemRequest>,
) -> Result<Json<Item>, (axum::http::StatusCode, Json<Value>)> {
    let repo = ItemRepository::new(state.db.pool().clone());

    let mut item = repo.get_by_id(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Item not found"}))))?;

    // Update fields
    if let Some(sku) = req.sku { item.sku = sku; }
    if let Some(name) = req.name { item.name = name; }
    if let Some(slug) = req.slug { item.slug = slug; }
    if let Some(description) = req.description { item.description = description; }
    if let Some(short_description) = req.short_description { item.short_description = Some(short_description); }
    if let Some(price_cents) = req.price_cents { item.price_cents = price_cents; }
    if let Some(currency) = req.currency { item.currency = currency; }
    if let Some(stock_quantity) = req.stock_quantity { item.stock_quantity = stock_quantity; }
    if let Some(low_stock_threshold) = req.low_stock_threshold { item.low_stock_threshold = low_stock_threshold; }
    if let Some(status) = req.status {
        item.status = status;
        if status == ItemStatus::Published && item.published_at.is_none() {
            item.published_at = Some(chrono::Utc::now());
        }
    }
    if let Some(visibility) = req.visibility { item.visibility = visibility; }
    if let Some(featured) = req.featured { item.featured = featured; }
    if let Some(sort_order) = req.sort_order { item.sort_order = sort_order; }
    if let Some(metadata) = req.metadata { item.metadata = metadata; }

    item.updated_by = get_owner_id(&state).await?;
    item.updated_at = chrono::Utc::now();

    let item = repo.update(&item).await.map_err(internal_error)?;

    Ok(Json(item))
}

/// Delete item (owner only)
async fn delete_item(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let repo = ItemRepository::new(state.db.pool().clone());

    let _item = repo.get_by_id(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Item not found"}))))?;

    repo.soft_delete(id).await.map_err(internal_error)?;

    Ok(Json(json!({"message": "Item deleted"})))
}

/// Add item image request
#[derive(Deserialize)]
struct AddImageRequest {
    url: String,
    alt_text: Option<String>,
    sort_order: Option<i32>,
    is_primary: Option<bool>,
}

/// Add item image (owner only)
async fn add_item_image(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<AddImageRequest>,
) -> Result<Json<ItemImage>, (axum::http::StatusCode, Json<Value>)> {
    let repo = ItemRepository::new(state.db.pool().clone());

    let _item = repo.get_by_id(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Item not found"}))))?;

    let image = ItemImage {
        id: Uuid::new_v4(),
        item_id: id,
        url: req.url,
        alt_text: req.alt_text,
        sort_order: req.sort_order.unwrap_or(0),
        is_primary: req.is_primary.unwrap_or(false),
        created_at: chrono::Utc::now(),
    };

    let image = repo.add_image(&image).await.map_err(internal_error)?;

    Ok(Json(image))
}

/// Search parameters
#[derive(Deserialize)]
struct SearchParams {
    query: String,
    limit: Option<u32>,
    cursor: Option<String>,
    direction: Option<String>,
}

/// Get owner ID from state (would come from auth middleware in real implementation)
async fn get_owner_id(state: &AppState) -> Result<Uuid, (axum::http::StatusCode, Json<Value>)> {
    // In real implementation, this would come from request extensions
    // For now, get the owner user from database
    let user_repo = crate::db::repositories::UserRepository::new(state.db.pool().clone());
    let owner = user_repo.get_owner().await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Owner not found"}))))?;

    Ok(owner.id)
}

/// Internal error helper
fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, Json<Value>) {
    tracing::error!("Internal error: {}", e);
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Internal server error"})))
}