//! Order repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::{
    Order, OrderItem, OrderStatus, PaginationParams, PaginatedResponse,
};

/// Order repository for database operations
pub struct OrderRepository {
    pool: PgPool,
}

impl OrderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new order with items (transaction)
    pub async fn create(&self, order: &Order, items: &[OrderItem]) -> Result<Order> {
        let mut tx = self.pool.begin().await?;

        let order = sqlx::query_as!(
            Order,
            r#"
            INSERT INTO orders (id, order_number, user_id, status, subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            RETURNING id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
            "#,
            order.id,
            order.order_number,
            order.user_id,
            order.status as OrderStatus,
            order.subtotal_cents,
            order.tax_cents,
            order.shipping_cents,
            order.total_cents,
            order.currency,
            order.shipping_address,
            order.billing_address,
            order.notes,
            order.placed_at,
            order.created_at,
            order.updated_at
        )
        .fetch_one(&mut *tx)
        .await?;

        for item in items {
            sqlx::query!(
                r#"
                INSERT INTO order_items (id, order_id, item_id, item_sku, item_name, unit_price_cents, quantity, total_cents, created_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                "#,
                item.id,
                order.id,
                item.item_id,
                item.item_sku,
                item.item_name,
                item.unit_price_cents,
                item.quantity,
                item.total_cents,
                item.created_at
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(order)
    }

    /// Get order by ID
    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Order>> {
        let order = sqlx::query_as!(
            Order,
            r#"
            SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
            FROM orders
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(order)
    }

    /// Get order by order number
    pub async fn get_by_number(&self, order_number: &str) -> Result<Option<Order>> {
        let order = sqlx::query_as!(
            Order,
            r#"
            SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
            FROM orders
            WHERE order_number = $1
            "#,
            order_number
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(order)
    }

    /// Get order items
    pub async fn get_items(&self, order_id: Uuid) -> Result<Vec<OrderItem>> {
        let items = sqlx::query_as!(
            OrderItem,
            r#"
            SELECT id, order_id, item_id, item_sku, item_name, unit_price_cents, quantity, total_cents, created_at
            FROM order_items
            WHERE order_id = $1
            ORDER BY created_at ASC
            "#,
            order_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(items)
    }

    /// Update order status
    pub async fn update_status(&self, id: Uuid, status: OrderStatus) -> Result<Order> {
        let now = DateTime::now();

        let (confirmed_at, shipped_at, delivered_at, cancelled_at) = match status {
            OrderStatus::Confirmed => (Some(now), None, None, None),
            OrderStatus::Shipped => (None, Some(now), None, None),
            OrderStatus::Delivered => (None, None, Some(now), None),
            OrderStatus::Cancelled => (None, None, None, Some(now)),
            _ => (None, None, None, None),
        };

        let order = sqlx::query_as!(
            Order,
            r#"
            UPDATE orders
            SET status = $2,
                confirmed_at = COALESCE($3, confirmed_at),
                shipped_at = COALESCE($4, shipped_at),
                delivered_at = COALESCE($5, delivered_at),
                cancelled_at = COALESCE($6, cancelled_at),
                updated_at = $7
            WHERE id = $1
            RETURNING id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
            "#,
            id,
            status as OrderStatus,
            confirmed_at,
            shipped_at,
            delivered_at,
            cancelled_at,
            now
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(order)
    }

    /// List orders for user
    pub async fn list_for_user(&self, user_id: Uuid, params: PaginationParams) -> Result<PaginatedResponse<Order>> {
        let limit = params.limit.unwrap_or(20).min(100) as i64;
        let cursor = params.cursor.and_then(|c| Uuid::parse_str(&c).ok());

        let orders = if let Some(cursor_id) = cursor {
            sqlx::query_as!(
                Order,
                r#"
                SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
                FROM orders
                WHERE user_id = $1 AND id < $2
                ORDER BY id DESC
                LIMIT $3
                "#,
                user_id,
                cursor_id,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as!(
                Order,
                r#"
                SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
                FROM orders
                WHERE user_id = $1
                ORDER BY id DESC
                LIMIT $2
                "#,
                user_id,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        };

        let has_more = orders.len() > limit as usize;
        let items: Vec<Order> = orders.into_iter().take(limit as usize).collect();
        let next_cursor = items.last().map(|o| o.id.to_string());

        Ok(PaginatedResponse {
            items,
            next_cursor,
            prev_cursor: None,
            has_more,
            total_count: None,
        })
    }

    /// List all orders (admin)
    pub async fn list_all(&self, params: PaginationParams, status: Option<OrderStatus>) -> Result<PaginatedResponse<Order>> {
        let limit = params.limit.unwrap_or(20).min(100) as i64;
        let cursor = params.cursor.and_then(|c| Uuid::parse_str(&c).ok());

        let orders = if let Some(status_filter) = status {
            if let Some(cursor_id) = cursor {
                sqlx::query_as!(
                    Order,
                    r#"
                    SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
                    FROM orders
                    WHERE id < $1 AND status = $2
                    ORDER BY id DESC
                    LIMIT $3
                    "#,
                    cursor_id,
                    status_filter as OrderStatus,
                    limit + 1
                )
                .fetch_all(&self.pool)
                .await?
            } else {
                sqlx::query_as!(
                    Order,
                    r#"
                    SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
                    FROM orders
                    WHERE status = $1
                    ORDER BY id DESC
                    LIMIT $2
                    "#,
                    status_filter as OrderStatus,
                    limit + 1
                )
                .fetch_all(&self.pool)
                .await?
            }
        } else if let Some(cursor_id) = cursor {
            sqlx::query_as!(
                Order,
                r#"
                SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
                FROM orders
                WHERE id < $1
                ORDER BY id DESC
                LIMIT $2
                "#,
                cursor_id,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as!(
                Order,
                r#"
                SELECT id, order_number, user_id, status as "status: OrderStatus", subtotal_cents, tax_cents, shipping_cents, total_cents, currency, shipping_address, billing_address, notes, placed_at, confirmed_at, shipped_at, delivered_at, cancelled_at, cancel_reason, created_at, updated_at
                FROM orders
                ORDER BY id DESC
                LIMIT $1
                "#,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        };

        let has_more = orders.len() > limit as usize;
        let items: Vec<Order> = orders.into_iter().take(limit as usize).collect();
        let next_cursor = items.last().map(|o| o.id.to_string());

        Ok(PaginatedResponse {
            items,
            next_cursor,
            prev_cursor: None,
            has_more,
            total_count: None,
        })
    }
}