//! AI Model repository

use sqlx::PgPool;
use uuid::Uuid;
use anyhow::Result;

use crate::db::models::AiModel;

pub struct AiModelRepository {
    pool: PgPool,
}

impl AiModelRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_by_provider(&self, provider_id: Uuid) -> Result<Vec<AiModel>> {
        let models = sqlx::query_as!(
            AiModel,
            r#"
            SELECT id, provider_id, model_id, display_name, context_window, max_output, supports_tools, supports_vision, supports_streaming, input_price_per_1k, output_price_per_1k, is_enabled, is_default, capabilities, created_at, updated_at
            FROM ai_models
            WHERE provider_id = $1 AND is_enabled = TRUE
            "#,
            provider_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(models)
    }

    pub async fn get_default(&self, provider_id: Uuid) -> Result<Option<AiModel>> {
        let model = sqlx::query_as!(
            AiModel,
            r#"
            SELECT id, provider_id, model_id, display_name, context_window, max_output, supports_tools, supports_vision, supports_streaming, input_price_per_1k, output_price_per_1k, is_enabled, is_default, capabilities, created_at, updated_at
            FROM ai_models
            WHERE provider_id = $1 AND is_default = TRUE AND is_enabled = TRUE
            LIMIT 1
            "#,
            provider_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(model)
    }
}