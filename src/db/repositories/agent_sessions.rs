//! Agent Session repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::{AgentSession, SessionStatus, PaginationParams, PaginatedResponse};

pub struct AgentSessionRepository {
    pool: PgPool,
}

impl AgentSessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, session: &AgentSession) -> Result<AgentSession> {
        let session = sqlx::query_as!(
            AgentSession,
            r#"
            INSERT INTO agent_sessions (id, user_id, title, model_id, provider_id, system_prompt, temperature, max_tokens, tool_choice, metadata, status, message_count, total_tokens, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            RETURNING id, user_id, title, model_id, provider_id, system_prompt, temperature, max_tokens, tool_choice, metadata, status as "status: SessionStatus", message_count, total_tokens, created_at, updated_at, ended_at
            "#,
            session.id,
            session.user_id,
            session.title,
            session.model_id,
            session.provider_id,
            session.system_prompt,
            session.temperature,
            session.max_tokens,
            session.tool_choice,
            session.metadata,
            session.status as SessionStatus,
            session.message_count,
            session.total_tokens,
            session.created_at,
            session.updated_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(session)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<AgentSession>> {
        let session = sqlx::query_as!(
            AgentSession,
            r#"
            SELECT id, user_id, title, model_id, provider_id, system_prompt, temperature, max_tokens, tool_choice, metadata, status as "status: SessionStatus", message_count, total_tokens, created_at, updated_at, ended_at
            FROM agent_sessions
            WHERE id = $1 AND status != 'deleted'
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(session)
    }

    pub async fn list_for_user(&self, user_id: Uuid, params: PaginationParams) -> Result<PaginatedResponse<AgentSession>> {
        let limit = params.limit.unwrap_or(20).min(100) as i64;
        let cursor = params.cursor.and_then(|c| Uuid::parse_str(&c).ok());

        let sessions = if let Some(cursor_id) = cursor {
            sqlx::query_as!(
                AgentSession,
                r#"
                SELECT id, user_id, title, model_id, provider_id, system_prompt, temperature, max_tokens, tool_choice, metadata, status as "status: SessionStatus", message_count, total_tokens, created_at, updated_at, ended_at
                FROM agent_sessions
                WHERE user_id = $1 AND id < $2 AND status != 'deleted'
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
                AgentSession,
                r#"
                SELECT id, user_id, title, model_id, provider_id, system_prompt, temperature, max_tokens, tool_choice, metadata, status as "status: SessionStatus", message_count, total_tokens, created_at, updated_at, ended_at
                FROM agent_sessions
                WHERE user_id = $1 AND status != 'deleted'
                ORDER BY id DESC
                LIMIT $2
                "#,
                user_id,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        };

        let has_more = sessions.len() > limit as usize;
        let items: Vec<AgentSession> = sessions.into_iter().take(limit as usize).collect();
        let next_cursor = items.last().map(|s| s.id.to_string());

        Ok(PaginatedResponse {
            items,
            next_cursor,
            prev_cursor: None,
            has_more,
            total_count: None,
        })
    }
}