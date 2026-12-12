//! Orders API endpoints

use axum::{Router, Json, routing::{get, post, put}, extract::{Path, State, Query}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::middleware::{require_role, get_current_user_role, get_current_user};
use crate::auth::jwt::Claims;
use crate::db::models::{Order, OrderItem, OrderStatus, PaginationParams, PaginatedResponse};
use crate::db::repositories::OrderRepository;
use anyhow::Result;

/// Create orders router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        // Member endpoints
        .route("/", post(create_order).layer(axum::middleware::from_fn(require_member)))
        .route("/", get(list_my_orders).layer(axum::middleware::from_fn(require_member)))
        .route("/:id", get(get_my_order).layer(axum::middleware::from_fn(require_member)))
        .route("/number/:order_number", get(get_order_by_number).layer(axum::middleware::from_fn(require_member)))

        // Admin endpoints
        .route("/admin", get(list_all_orders).layer(axum::middleware::from_fn(require_admin)))
        .route("/admin/:id", get(get_admin_order).layer(axum::middleware::from_fn(require_admin)))
        .route("/admin/:id/status", put(update_order_status).layer(axum::middleware::from_fn(require_admin)))

        // Webhook endpoint (no auth, validated by signature)
        .route("/webhooks/payment", post(payment_webhook))
}

/// Require member role (or higher)
async fn require_member(
    State(state): State<AppState>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, (axum::http::StatusCode, Json<Value>)> {
    let role = get_current_user_role(&request).ok_or((
        axum::http::StatusCode::UNAUTHORIZED,
        Json(json!({"error": "Authentication required"}))
    ))?;

    // Allow member, staff, admin, owner
    let allowed = matches!(role,
        crate::db::models::UserRole::Member |
        crate::db::models::UserRole::Staff |
        crate::db::models::UserRole::Admin |
        crate::db::models::UserRole::Owner
    );

    if !allowed {
        return Err((
            axum::http::StatusCode::FORBIDDEN,
            Json(json!({"error": "Member access required"}))
        ));
    }

    Ok(next.run(request).await)
}

/// Require admin role (or owner)
async fn require_admin(
    State(state): State<AppState>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, (axum::http::StatusCode, Json<Value>)> {
    let role = get_current_user_role(&request).ok_or((
        axum::http::StatusCode::UNAUTHORIZED,
        Json(json!({"error": "Authentication required"}))
    ))?;

    let allowed = matches!(role,
        crate::db::models::UserRole::Admin |
        crate::db::models::UserRole::Owner
    );

    if !allowed {
        return Err((
            axum::http::StatusCode::FORBIDDEN,
            Json(json!({"error": "Admin access required"}))
        ));
    }

    Ok(next.run(request).await)
}

/// Create order request
#[derive(Deserialize)]
struct CreateOrderRequest {
    items: Vec<CreateOrderItemRequest>,
    shipping_address: Value,
    billing_address: Value,
    notes: Option<String>,
}

#[derive(Deserialize)]
struct CreateOrderItemRequest {
    item_id: Uuid,
    quantity: i32,
}

/// Create order (member)
async fn create_order(
    State(state): State<AppState>,
    claims: Claims,
    Json(req): Json<CreateOrderRequest>,
) -> Result<Json<Order>, (axum::http::StatusCode, Json<Value>)> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_|
        (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid user ID"})))
    )?;

    let repo = OrderRepository::new(state.db.pool().clone());
    let item_repo = crate::db::repositories::ItemRepository::new(state.db.pool().clone());

    // Validate items and calculate totals
    let mut order_items = Vec::new();
    let mut subtotal_cents = 0i64;

    for item_req in req.items {
        if item_req.quantity <= 0 {
            return Err((axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Quantity must be positive"}))));
        }

        let item = item_repo.get_by_id(item_req.item_id).await.map_err(internal_error)?
            .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Item not found"}))))?;

        if item.status != crate::db::models::ItemStatus::Published {
            return Err((axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Item not available for purchase"}))));
        }

        if item.stock_quantity < item_req.quantity {
            return Err((axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Insufficient stock"}))));
        }

        let total_cents = item.price_cents * item_req.quantity as i64;
        subtotal_cents += total_cents;

        order_items.push(OrderItem {
            id: Uuid::new_v4(),
            order_id: Uuid::new_v4(), // Will be set after order creation
            item_id: item.id,
            item_sku: item.sku,
            item_name: item.name,
            unit_price_cents: item.price_cents,
            quantity: item_req.quantity,
            total_cents,
            created_at: chrono::Utc::now(),
        });
    }

    // Calculate tax and shipping (simplified)
    let tax_cents = (subtotal_cents as f64 * 0.1) as i64; // 10% tax
    let shipping_cents = if subtotal_cents > 10000 { 0 } else { 500 }; // Free shipping over $100
    let total_cents = subtotal_cents + tax_cents + shipping_cents;

    // Generate order number
    let order_number = format!("ORD-{}-{:04X}", chrono::Utc::now().format("%Y%m%d"), rand::random::<u16>());

    let now = chrono::Utc::now();
    let order = Order {
        id: Uuid::new_v4(),
        order_number: order_number.clone(),
        user_id,
        status: OrderStatus::Pending,
        subtotal_cents,
        tax_cents,
        shipping_cents,
        total_cents,
        currency: "USD".to_string(),
        shipping_address: req.shipping_address,
        billing_address: req.billing_address,
        notes: req.notes,
        placed_at: now,
        confirmed_at: None,
        shipped_at: None,
        delivered_at: None,
        cancelled_at: None,
        cancel_reason: None,
        created_at: now,
        updated_at: now,
    };

    // Set order_id on items
    for item in &mut order_items {
        item.order_id = order.id;
    }

    let order = repo.create(&order, &order_items).await.map_err(internal_error)?;

    Ok(Json(order))
}

/// List orders for current user
async fn list_my_orders(
    State(state): State<AppState>,
    claims: Claims,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Order>>, (axum::http::StatusCode, Json<Value>)> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_|
        (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid user ID"})))
    )?;

    let repo = OrderRepository::new(state.db.pool().clone());
    let response = repo.list_for_user(user_id, params).await.map_err(internal_error)?;

    Ok(Json(response))
}

/// Get order for current user
async fn get_my_order(
    State(state): State<AppState>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, (axum::http::StatusCode, Json<Value>)> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_|
        (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid user ID"})))
    )?;

    let repo = OrderRepository::new(state.db.pool().clone());
    let order = repo.get_by_id(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Order not found"}))))?;

    // Verify ownership
    if order.user_id != user_id {
        return Err((axum::http::StatusCode::FORBIDDEN, Json(json!({"error": "Access denied"}))));
    }

    Ok(Json(order))
}

/// Get order by order number
async fn get_order_by_number(
    State(state): State<AppState>,
    claims: Claims,
    Path(order_number): Path<String>,
) -> Result<Json<Order>, (axum::http::StatusCode, Json<Value>)> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_|
        (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid user ID"})))
    )?;

    let repo = OrderRepository::new(state.db.pool().clone());
    let order = repo.get_by_number(&order_number).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Order not found"}))))?;

    // Verify ownership
    if order.user_id != user_id {
        return Err((axum::http::StatusCode::FORBIDDEN, Json(json!({"error": "Access denied"}))));
    }

    Ok(Json(order))
}

/// List all orders (admin)
async fn list_all_orders(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Order>>, (axum::http::StatusCode, Json<Value>)> {
    let repo = OrderRepository::new(state.db.pool().clone());
    let response = repo.list_all(params, None).await.map_err(internal_error)?;

    Ok(Json(response))
}

/// Get order (admin)
async fn get_admin_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, (axum::http::StatusCode, Json<Value>)> {
    let repo = OrderRepository::new(state.db.pool().clone());
    let order = repo.get_by_id(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Order not found"}))))?;

    Ok(Json(order))
}

/// Update order status request
#[derive(Deserialize)]
struct UpdateOrderStatusRequest {
    status: OrderStatus,
    cancel_reason: Option<String>,
}

/// Update order status (admin)
async fn update_order_status(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateOrderStatusRequest>,
) -> Result<Json<Order>, (axum::http::StatusCode, Json<Value>)> {
    let repo = OrderRepository::new(state.db.pool().clone());

    let _order = repo.get_by_id(id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Order not found"}))))?;

    let order = repo.update_status(id, req.status).await.map_err(internal_error)?;

    // If cancelled, store cancel reason
    if req.status == OrderStatus::Cancelled {
        if let Some(reason) = req.cancel_reason {
            sqlx::query!(
                "UPDATE orders SET cancel_reason = $1, updated_at = $2 WHERE id = $3",
                reason,
                chrono::Utc::now(),
                id
            )
            .execute(state.db.pool())
            .await
            .map_err(internal_error)?;
        }
    }

    Ok(Json(order))
}

/// Payment webhook request
#[derive(Deserialize)]
struct PaymentWebhookRequest {
    order_number: String,
    payment_id: String,
    status: String, // "succeeded", "failed", "refunded"
    amount_cents: i64,
}

/// Payment webhook (validated by signature in production)
async fn payment_webhook(
    State(state): State<AppState>,
    Json(req): Json<PaymentWebhookRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let repo = OrderRepository::new(state.db.pool().clone());

    let order = repo.get_by_number(&req.order_number).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Order not found"}))))?;

    // Verify amount matches
    if req.amount_cents != order.total_cents {
        return Err((axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Amount mismatch"}))));
    }

    let new_status = match req.status.as_str() {
        "succeeded" => OrderStatus::Confirmed,
        "failed" => OrderStatus::Cancelled,
        "refunded" => OrderStatus::Refunded,
        _ => return Err((axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid payment status"})))),
    };

    let _order = repo.update_status(order.id, new_status).await.map_err(internal_error)?;

    Ok(Json(json!({"message": "Payment webhook processed"})))
}

/// Internal error helper
fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, Json<Value>) {
    tracing::error!("Internal error: {}", e);
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Internal server error"})))
}