//! AGENTS Session Manager
//!
//! Session lifecycle management for AGENTS chat

use std::sync::Arc;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::config::Settings;
use crate::db::repositories::{AgentSessionRepository, AgentMessageRepository};
use crate::db::models::{AgentSession, AgentMessage, SessionStatus, MessageRole, MessageStatus};
use anyhow::Result;
use tracing::{info, warn, debug};

/// Session manager for AGENTS chat
pub struct SessionManager {
    settings: Arc<Settings>,
    session_repo: AgentSessionRepository,
    message_repo: AgentMessageRepository,
}

impl SessionManager {
    /// Create new session manager
    pub fn new(
        settings: Arc<Settings>,
        session_repo: AgentSessionRepository,
        message_repo: AgentMessageRepository,
    ) -> Self {
        Self {
            settings,
            session_repo,
            message_repo,
        }
    }

    /// Create a new session
    pub async fn create_session(
        &self,
        user_id: Uuid,
        title: Option<String>,
        model_id: Option<Uuid>,
        provider_id: Option<Uuid>,
        system_prompt: Option<String>,
        temperature: Option<f32>,
        max_tokens: Option<u32>,
    ) -> Result<AgentSession> {
        let now = Utc::now();

        let session = AgentSession {
            id: Uuid::new_v4(),
            user_id,
            title,
            model_id,
            provider_id,
            system_prompt: system_prompt.unwrap_or_else(|| self.get_default_system_prompt()),
            temperature: temperature.unwrap_or(0.7),
            max_tokens: max_tokens.or(Some(4096)),
            tool_choice: "auto".to_string(),
            metadata: serde_json::json!({}),
            status: SessionStatus::Active,
            message_count: 0,
            total_tokens: 0,
            created_at: now,
            updated_at: now,
            ended_at: None,
        };

        let session = self.session_repo.create(&session).await?;

        info!("Created new session {} for user {}", session.id, user_id);

        Ok(session)
    }

    /// Get session by ID
    pub async fn get_session(&self, session_id: Uuid) -> Result<Option<AgentSession>> {
        self.session_repo.get_by_id(session_id).await
    }

    /// Get sessions for user with pagination
    pub async fn list_sessions(
        &self,
        user_id: Uuid,
        limit: u32,
        cursor: Option<Uuid>,
    ) -> Result<crate::db::models::PaginatedResponse<AgentSession>> {
        let params = crate::db::models::PaginationParams {
            limit: Some(limit),
            cursor: cursor.map(|c| c.to_string()),
            direction: None,
        };

        self.session_repo.list_for_user(user_id, params).await
    }

    /// Update session
    pub async fn update_session(&self, session: &AgentSession) -> Result<AgentSession> {
        self.session_repo.update(session).await
    }

    /// Archive session
    pub async fn archive_session(&self, session_id: Uuid, user_id: Uuid) -> Result<()> {
        let mut session = self.session_repo.get_by_id(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        if session.user_id != user_id {
            return Err(anyhow::anyhow!("Access denied"));
        }

        session.status = crate::db::models::SessionStatus::Archived;
        session.updated_at = Utc::now();
        session.ended_at = Some(Utc::now());

        self.session_repo.update(&session).await?;

        info!("Archived session {}", session_id);
        Ok(())
    }

    /// Delete session
    pub async fn delete_session(&self, session_id: Uuid, user_id: Uuid) -> Result<()> {
        let session = self.session_repo.get_by_id(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        if session.user_id != user_id {
            return Err(anyhow::anyhow!("Access denied"));
        }

        // Soft delete messages first
        // (In real implementation, would soft delete or archive)

        session.status = crate::db::models::SessionStatus::Deleted;
        session.updated_at = Utc::now();

        self.session_repo.update(&session).await?;

        info!("Deleted session {}", session_id);
        Ok(())
    }

    /// Add message to session
    pub async fn add_message(&self, message: &AgentMessage) -> Result<AgentMessage> {
        let message = self.message_repo.create(message).await?;

        // Update session message count
        self.message_repo.increment_message_count(message.session_id).await?;

        debug!("Added message {} to session {}", message.id, message.session_id);

        Ok(message)
    }

    /// Get messages for session
    pub async fn get_messages(
        &self,
        session_id: Uuid,
        limit: u32,
    ) -> Result<Vec<AgentMessage>> {
        self.message_repo.get_for_session(session_id, limit as i64).await
    }

    /// Get default system prompt
    fn get_default_system_prompt(&self) -> String {
        r#"You are AGENTS, an AI assistant for the SL-Store-OWN platform. You help users with:
- Searching and browsing products
- Placing and tracking orders
- Managing their profile and account settings

You have access to tools for searching items, getting item details, creating orders, and managing user profiles.

Guidelines:
- Be helpful, concise, and friendly
- Always use tools when users ask for information you can retrieve
- For order-related actions, use the appropriate tools
- Respect user privacy and only access data they're authorized to see
- If a user asks for something outside your capabilities, explain what you can do instead

Current platform: SL-Store-OWN (single-owner store platform)"#.to_string()
    }

    /// Get session with recent messages
    pub async fn get_session_with_messages(
        &self,
        session_id: Uuid,
        message_limit: u32,
    ) -> Result<Option<(AgentSession, Vec<AgentMessage>)>> {
        let session = self.session_repo.get_by_id(session_id).await?;

        if let Some(session) = session {
            let messages = self.message_repo.get_for_session(session_id, message_limit as i64).await?;
            Ok(Some((session, messages)))
        } else {
            Ok(None)
        }
    }

    /// Update session metadata
    pub async fn update_session_metadata(
        &self,
        session_id: Uuid,
        metadata: serde_json::Value,
    ) -> Result<()> {
        let mut session = self.session_repo.get_by_id(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        session.metadata = metadata;
        session.updated_at = Utc::now();

        self.session_repo.update(&session).await?;

        Ok(())
    }

    /// Clean up old archived sessions
    pub async fn cleanup_old_sessions(&self, older_than: DateTime<Utc>) -> Result<u64> {
        // This would require a custom query in the repository
        // For now, return 0
        Ok(0)
    }
}