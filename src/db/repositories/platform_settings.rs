//! Platform Setting repository

use sqlx::PgPool;
use uuid::Uuid;
use anyhow::Result;

use crate::db::models::PlatformSetting;

pub struct PlatformSettingRepository {
    pool: PgPool,
}

impl PlatformSettingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get(&self, key: &str) -> Result<Option<PlatformSetting>> {
        let setting = sqlx::query_as!(
            PlatformSetting,
            r#"
            SELECT id, key, value, value_type, description, is_public, is_sensitive, category, created_at, updated_at, updated_by
            FROM platform_settings
            WHERE key = $1
            "#,
            key
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(setting)
    }

    pub async fn get_public(&self) -> Result<Vec<PlatformSetting>> {
        let settings = sqlx::query_as!(
            PlatformSetting,
            r#"
            SELECT id, key, value, value_type, description, is_public, is_sensitive, category, created_at, updated_at, updated_by
            FROM platform_settings
            WHERE is_public = TRUE
            ORDER BY category, key
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(settings)
    }

    pub async fn set(&self, key: &str, value: serde_json::Value, value_type: &str, updated_by: Option<Uuid>) -> Result<PlatformSetting> {
        let setting = sqlx::query_as!(
            PlatformSetting,
            r#"
            INSERT INTO platform_settings (id, key, value, value_type, is_sensitive, category, updated_by, created_at, updated_at)
            VALUES ($1, $2, $3, $4, FALSE, 'general', $5, $6, $7)
            ON CONFLICT (key) DO UPDATE SET
                value = $3,
                value_type = $4,
                updated_by = $5,
                updated_at = $7
            RETURNING id, key, value, value_type, description, is_public, is_sensitive, category, created_at, updated_at, updated_by
            "#,
            Uuid::new_v4(),
            key,
            value,
            value_type,
            updated_by,
            DateTime::now(),
            DateTime::now()
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(setting)
    }
}