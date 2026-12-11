//! Environment Config repository

use sqlx::PgPool;
use uuid::Uuid;
use anyhow::Result;

use crate::db::models::EnvConfig;

pub struct EnvConfigRepository {
    pool: PgPool,
}

impl EnvConfigRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get(&self, environment: &str, key: &str) -> Result<Option<EnvConfig>> {
        let config = sqlx::query_as!(
            EnvConfig,
            r#"
            SELECT id, environment, key, value, is_secret, description, created_at, updated_at
            FROM env_config
            WHERE environment = $1 AND key = $2
            "#,
            environment,
            key
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(config)
    }
}