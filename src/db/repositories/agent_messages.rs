//! Agent Message repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::{AgentMessage, MessageRole, MessageStatus};

pub struct AgentMessageRepository {
    pool: PgPool,
}

impl AgentMessageRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, message: &AgentMessage) -> Result<AgentMessage> {
        let message = sqlx::query_as!(
            AgentMessage,
            r#"
            INSERT INTO agent_messages (id, session_id, role, content, tool_calls, tool_call_id, tool_name, token_count, model_id, provider_id, latency_ms, status, error, metadata, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            RETURNING id, session_id, role as "role: MessageRole", content, tool_calls, tool_call_id, tool_name, token_count, model_id, provider_id, latency_ms, status as "status: MessageStatus", error, metadata, created_at
            "#,
            message.id,
            message.session_id,
            message.role as MessageRole,
            message.content,
            message.tool_calls,
            message.tool_call_id,
            message.tool_name,
            message.token_count,
            message.model_id,
            message.provider_id,
            message.latency_ms,
            message.status as MessageStatus,
            message.error,
            message.metadata,
            message.created_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(message)
    }

    pub async fn get_for_session(&self, session_id: Uuid, limit: i64) -> Result<Vec<AgentMessage>> {
        let messages = sqlx::query_as!(
            AgentMessage,
            r#"
            SELECT id, session_id, role as "role: MessageRole", content, tool_calls, tool_call_id, tool_name, token_count, model_id, provider_id, latency_ms, status as "status: MessageStatus", error, metadata, created_at
            FROM agent_messages
            WHERE session_id = $1
            ORDER BY created_at ASC
            LIMIT $2
            "#,
            session_id,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(messages)
    }

    pub async fn increment_message_count(&self, session_id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE agent_sessions
            SET message_count = message_count + 1, updated_at = $2
            WHERE id = $1
            "#,
            session_id,
            DateTime::now()
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}