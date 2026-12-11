//! Item repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::{
    Item, ItemImage, ItemStatus, ItemVisibility, PaginationParams, PaginatedResponse,
};

/// Item repository for database operations
pub struct ItemRepository {
    pool: PgPool,
}

impl ItemRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new item
    pub async fn create(&self, item: &Item) -> Result<Item> {
        let item = sqlx::query_as!(
            Item,
            r#"
            INSERT INTO items (id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status, visibility, featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20)
            RETURNING id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
            "#,
            item.id,
            item.sku,
            item.name,
            item.slug,
            item.description,
            item.short_description,
            item.price_cents,
            item.currency,
            item.stock_quantity,
            item.low_stock_threshold,
            item.status as ItemStatus,
            item.visibility as ItemVisibility,
            item.featured,
            item.sort_order,
            item.metadata,
            item.published_at,
            item.created_by,
            item.updated_by,
            item.created_at,
            item.updated_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(item)
    }

    /// Get item by ID
    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Item>> {
        let item = sqlx::query_as!(
            Item,
            r#"
            SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
            FROM items
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(item)
    }

    /// Get item by slug
    pub async fn get_by_slug(&self, slug: &str) -> Result<Option<Item>> {
        let item = sqlx::query_as!(
            Item,
            r#"
            SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
            FROM items
            WHERE slug = $1 AND deleted_at IS NULL
            "#,
            slug
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(item)
    }

    /// Get item by SKU
    pub async fn get_by_sku(&self, sku: &str) -> Result<Option<Item>> {
        let item = sqlx::query_as!(
            Item,
            r#"
            SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
            FROM items
            WHERE sku = $1 AND deleted_at IS NULL
            "#,
            sku
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(item)
    }

    /// Update item
    pub async fn update(&self, item: &Item) -> Result<Item> {
        let item = sqlx::query_as!(
            Item,
            r#"
            UPDATE items
            SET sku = $2, name = $3, slug = $4, description = $5, short_description = $6, price_cents = $7, currency = $8, stock_quantity = $9, low_stock_threshold = $10, status = $11, visibility = $12, featured = $13, sort_order = $14, metadata = $15, published_at = $16, updated_by = $17, updated_at = $18
            WHERE id = $1 AND deleted_at IS NULL
            RETURNING id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
            "#,
            item.id,
            item.sku,
            item.name,
            item.slug,
            item.description,
            item.short_description,
            item.price_cents,
            item.currency,
            item.stock_quantity,
            item.low_stock_threshold,
            item.status as ItemStatus,
            item.visibility as ItemVisibility,
            item.featured,
            item.sort_order,
            item.metadata,
            item.published_at,
            item.updated_by,
            item.updated_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(item)
    }

    /// Soft delete item
    pub async fn soft_delete(&self, id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE items
            SET deleted_at = $2, updated_at = $3
            WHERE id = $1
            "#,
            id,
            DateTime::now(),
            DateTime::now()
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// List items with pagination (for explore page)
    pub async fn list_published(&self, params: PaginationParams) -> Result<PaginatedResponse<Item>> {
        let limit = params.limit.unwrap_or(10).min(50) as i64; // Explore loads 10 at a time
        let cursor = params.cursor.and_then(|c| Uuid::parse_str(&c).ok());

        let items = if let Some(cursor_id) = cursor {
            sqlx::query_as!(
                Item,
                r#"
                SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
                FROM items
                WHERE id < $1 AND status = 'published' AND visibility = 'public' AND deleted_at IS NULL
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
                Item,
                r#"
                SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
                FROM items
                WHERE status = 'published' AND visibility = 'public' AND deleted_at IS NULL
                ORDER BY id DESC
                LIMIT $1
                "#,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        };

        let has_more = items.len() > limit as usize;
        let items: Vec<Item> = items.into_iter().take(limit as usize).collect();

        let next_cursor = items.last().map(|u| u.id.to_string());

        Ok(PaginatedResponse {
            items,
            next_cursor,
            prev_cursor: None,
            has_more,
            total_count: None,
        })
    }

    /// List all items for admin/owner (with filters)
    pub async fn list_all(&self, params: PaginationParams, status: Option<ItemStatus>) -> Result<PaginatedResponse<Item>> {
        let limit = params.limit.unwrap_or(20).min(100) as i64;
        let cursor = params.cursor.and_then(|c| Uuid::parse_str(&c).ok());

        let items = if let Some(status_filter) = status {
            if let Some(cursor_id) = cursor {
                sqlx::query_as!(
                    Item,
                    r#"
                    SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
                    FROM items
                    WHERE id < $1 AND status = $2 AND deleted_at IS NULL
                    ORDER BY id DESC
                    LIMIT $3
                    "#,
                    cursor_id,
                    status_filter as ItemStatus,
                    limit + 1
                )
                .fetch_all(&self.pool)
                .await?
            } else {
                sqlx::query_as!(
                    Item,
                    r#"
                    SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
                    FROM items
                    WHERE status = $1 AND deleted_at IS NULL
                    ORDER BY id DESC
                    LIMIT $2
                    "#,
                    status_filter as ItemStatus,
                    limit + 1
                )
                .fetch_all(&self.pool)
                .await?
            }
        } else if let Some(cursor_id) = cursor {
            sqlx::query_as!(
                Item,
                r#"
                SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
                FROM items
                WHERE id < $1 AND deleted_at IS NULL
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
                Item,
                r#"
                SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
                FROM items
                WHERE deleted_at IS NULL
                ORDER BY id DESC
                LIMIT $1
                "#,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        };

        let has_more = items.len() > limit as usize;
        let items: Vec<Item> = items.into_iter().take(limit as usize).collect();
        let next_cursor = items.last().map(|u| u.id.to_string());

        Ok(PaginatedResponse {
            items,
            next_cursor,
            prev_cursor: None,
            has_more,
            total_count: None,
        })
    }

    /// Get item images
    pub async fn get_images(&self, item_id: Uuid) -> Result<Vec<ItemImage>> {
        let images = sqlx::query_as!(
            ItemImage,
            r#"
            SELECT id, item_id, url, alt_text, sort_order, is_primary, created_at
            FROM item_images
            WHERE item_id = $1
            ORDER BY sort_order ASC
            "#,
            item_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(images)
    }

    /// Add item image
    pub async fn add_image(&self, image: &ItemImage) -> Result<ItemImage> {
        let image = sqlx::query_as!(
            ItemImage,
            r#"
            INSERT INTO item_images (id, item_id, url, alt_text, sort_order, is_primary)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, item_id, url, alt_text, sort_order, is_primary, created_at
            "#,
            image.id,
            image.item_id,
            image.url,
            image.alt_text,
            image.sort_order,
            image.is_primary
        )
        .fetch_one(&self.pool)
        .await?;

        // If this is primary, unset others
        if image.is_primary {
            sqlx::query!(
                r#"
                UPDATE item_images
                SET is_primary = FALSE
                WHERE item_id = $1 AND id != $2
                "#,
                image.item_id,
                image.id
            )
            .execute(&self.pool)
            .await?;
        }

        Ok(image)
    }

    /// Search items
    pub async fn search(&self, query: &str, params: PaginationParams) -> Result<PaginatedResponse<Item>> {
        let limit = params.limit.unwrap_or(20).min(50) as i64;
        let search_query = format!("%{}%", query.to_lowercase());

        let items = sqlx::query_as!(
            Item,
            r#"
            SELECT id, sku, name, slug, description, short_description, price_cents, currency, stock_quantity, low_stock_threshold, status as "status: ItemStatus", visibility as "visibility: ItemVisibility", featured, sort_order, metadata, published_at, created_by, updated_by, created_at, updated_at, deleted_at
            FROM items
            WHERE (LOWER(name) LIKE $1 OR LOWER(description) LIKE $1 OR LOWER(sku) LIKE $1)
            AND status = 'published' AND visibility = 'public' AND deleted_at IS NULL
            ORDER BY
                CASE WHEN LOWER(name) LIKE $2 THEN 0 ELSE 1 END,
                featured DESC,
                created_at DESC
            LIMIT $3
            "#,
            search_query,
            format!("{}%", query.to_lowercase()),
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResponse {
            items,
            next_cursor: None,
            prev_cursor: None,
            has_more: false,
            total_count: None,
        })
    }
}