//! AI Provider repository

use sqlx::PgPool;
use uuid::Uuid;
use anyhow::Result;

use crate::db::models::AiProvider;

pub struct AiProviderRepository {
    pool: PgPool,
}

impl AiProviderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<Vec<AiProvider>> {
        let providers = sqlx::query_as!(
            AiProvider,
            r#"
            SELECT id, name, display_name, base_url, api_protocol, auth_header, auth_scheme, required_headers, is_default, is_enabled, priority, rate_limit_rpm, rate_limit_tpm, created_at, updated_at
            FROM ai_providers
            WHERE is_enabled = TRUE
            ORDER BY priority ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(providers)
    }

    pub async fn get_by_name(&self, name: &str) -> Result<Option<AiProvider>> {
        let provider = sqlx::query_as!(
            AiProvider,
            r#"
            SELECT id, name, display_name, base_url, api_protocol, auth_header, auth_scheme, required_headers, is_default, is_enabled, priority, rate_limit_rpm, rate_limit_tpm, created_at, updated_at
            FROM ai_providers
            WHERE name = $1
            "#,
            name
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(provider)
    }
}