//! Rate Limit repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::RateLimitBucket;

pub struct RateLimitRepository {
    pool: PgPool,
}

impl RateLimitRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get(&self, identifier: &str, bucket_type: &str) -> Result<Option<RateLimitBucket>> {
        let bucket = sqlx::query_as!(
            RateLimitBucket,
            r#"
            SELECT id, identifier, bucket_type, requests_count, window_start, window_duration, blocked_until, created_at, updated_at
            FROM rate_limit_buckets
            WHERE identifier = $1 AND bucket_type = $2
            "#,
            identifier,
            bucket_type
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(bucket)
    }

    pub async fn increment(&self, identifier: &str, bucket_type: &str, window_duration: chrono::Duration) -> Result<i32> {
        let now = DateTime::now();
        let window_start = now - window_duration;

        let count = sqlx::query!(
            r#"
            INSERT INTO rate_limit_buckets (id, identifier, bucket_type, requests_count, window_start, window_duration, created_at, updated_at)
            VALUES ($1, $2, $3, 1, $4, $5, $6, $7)
            ON CONFLICT (identifier, bucket_type) DO UPDATE SET
                requests_count = rate_limit_buckets.requests_count + 1,
                window_start = CASE
                    WHEN rate_limit_buckets.window_start < $4 THEN $4
                    ELSE rate_limit_buckets.window_start
                END,
                updated_at = $7
            RETURNING requests_count
            "#,
            Uuid::new_v4(),
            identifier,
            bucket_type,
            window_start,
            sqlx::postgres::PgInterval::try_from(window_duration).unwrap(),
            now,
            now
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.requests_count)
    }
}