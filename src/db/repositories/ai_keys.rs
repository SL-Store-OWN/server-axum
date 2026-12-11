//! AI Key repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::AiApiKey;

pub struct AiKeyRepository {
    pool: PgPool,
}

impl AiKeyRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_healthy_keys(&self, provider_id: Uuid) -> Result<Vec<AiApiKey>> {
        let keys = sqlx::query_as!(
            AiApiKey,
            r#"
            SELECT id, provider_id, key_hash, key_prefix, key_suffix, label, is_active, is_healthy, last_checked_at, last_used_at, error_count, total_requests, total_tokens, expires_at, created_at, updated_at
            FROM ai_api_keys
            WHERE provider_id = $1 AND is_active = TRUE AND is_healthy = TRUE
            ORDER BY last_used_at ASC NULLS FIRST
            "#,
            provider_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(keys)
    }

    pub async fn report_success(&self, key_id: Uuid, tokens: i64) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE ai_api_keys
            SET error_count = 0, last_used_at = $2, total_requests = total_requests + 1, total_tokens = total_tokens + $3, updated_at = $2
            WHERE id = $1
            "#,
            key_id,
            DateTime::now(),
            tokens
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn report_error(&self, key_id: Uuid, is_expired: bool) -> Result<()> {
        if is_expired {
            sqlx::query!(
                r#"
                UPDATE ai_api_keys
                SET is_active = FALSE, error_count = error_count + 1, updated_at = $2
                WHERE id = $1
                "#,
                key_id,
                DateTime::now()
            )
            .execute(&self.pool)
            .await?;
        } else {
            sqlx::query!(
                r#"
                UPDATE ai_api_keys
                SET error_count = error_count + 1, updated_at = $2
                WHERE id = $1
                "#,
                key_id,
                DateTime::now()
            )
            .execute(&self.pool)
            .await?;
        }
        Ok(())
    }
}