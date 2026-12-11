//! Agent Tool repository

use sqlx::PgPool;
use uuid::Uuid;
use anyhow::Result;

use crate::db::models::{AgentTool, UserRole};

pub struct AgentToolRepository {
    pool: PgPool,
}

impl AgentToolRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<Vec<AgentTool>> {
        let tools = sqlx::query_as!(
            AgentTool,
            r#"
            SELECT id, name, display_name, description, parameters, required_roles as "required_roles: Vec<UserRole>", is_enabled, category, rate_limit_rpm, created_at, updated_at
            FROM agent_tools
            WHERE is_enabled = TRUE
            ORDER BY category, name
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(tools)
    }

    pub async fn get_for_roles(&self, roles: &[UserRole]) -> Result<Vec<AgentTool>> {
        // Simplified: get all tools, filter in application code
        self.get_all().await
    }
}