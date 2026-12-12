//! AGENTS Message Processor
//!
//! Handles message processing, tool calls, and provider coordination

use std::sync::Arc;
use uuid::Uuid;
use chrono::Utc;
use crate::config::Settings;
use crate::agents::{
    SessionManager, ProviderManager, KeyManager, ToolRegistry,
    provider_manager::{ChatRequest, ChatMessage, ChatResponse, ToolCall, ToolChoice},
};
use crate::db::repositories::AgentMessageRepository;
use crate::db::models::{AgentMessage, MessageRole, MessageStatus};
use anyhow::Result;
use tracing::{info, warn, debug, error};

/// Message processor for AGENTS chat
pub struct MessageProcessor {
    settings: Arc<Settings>,
    session_manager: Arc<SessionManager>,
    provider_manager: Arc<ProviderManager>,
    key_manager: Arc<KeyManager>,
    tool_registry: Arc<ToolRegistry>,
    message_repo: AgentMessageRepository,
}

impl MessageProcessor {
    /// Create new message processor
    pub fn new(
        settings: Arc<Settings>,
        session_manager: Arc<SessionManager>,
        provider_manager: Arc<ProviderManager>,
        key_manager: Arc<KeyManager>,
        tool_registry: Arc<ToolRegistry>,
        message_repo: AgentMessageRepository,
    ) -> Self {
        Self {
            settings,
            session_manager,
            provider_manager,
            key_manager,
            tool_registry,
            message_repo,
        }
    }

    /// Process a user message and generate response
    pub async fn process_message(
        &self,
        session_id: Uuid,
        user_id: Uuid,
        content: String,
        user_role: crate::db::models::UserRole,
    ) -> Result<ChatResponse> {
        let session = self.session_manager.get_session(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        if session.user_id != user_id {
            return Err(anyhow::anyhow!("Access denied"));
        }

        // Save user message
        let user_message = crate::db::models::AgentMessage {
            id: Uuid::new_v4(),
            session_id,
            role: crate::db::models::MessageRole::User,
            content: Some(content.clone()),
            tool_calls: None,
            tool_call_id: None,
            tool_name: None,
            token_count: 0,
            model_id: session.model_id,
            provider_id: session.provider_id,
            latency_ms: None,
            status: crate::db::models::MessageStatus::Completed,
            error: None,
            metadata: serde_json::json!({}),
            created_at: chrono::Utc::now(),
        };
        self.session_manager.add_message(&user_message).await?;

        // Build chat request
        let messages = self.build_chat_messages(session_id, &session).await?;

        let tools = self.tool_registry.get_function_schemas_for_role(user_role);

        let request = crate::agents::provider_manager::ChatRequest {
            model: session.model_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "default".to_string()),
            messages,
            temperature: Some(session.temperature),
            max_tokens: session.max_tokens,
            stream: Some(false),
            tools: if tools.is_empty() { None } else { Some(tools) },
            tool_choice: Some(match session.tool_choice.as_str() {
                "auto" => crate::agents::provider_manager::ToolChoice::Auto,
                "none" => crate::agents::provider_manager::ToolChoice::None,
                "required" => crate::agents::provider_manager::ToolChoice::Required,
                _ => crate::agents::provider_manager::ToolChoice::Auto,
            }),
        };

        // Process with provider (includes failover)
        let response = self.provider_manager.chat_completion(request).await?;

        // Save assistant message
        let assistant_message = crate::db::models::AgentMessage {
            id: Uuid::new_v4(),
            session_id,
            role: crate::db::models::MessageRole::Assistant,
            content: response.choices.first().and_then(|c| c.message.content.clone()),
            tool_calls: response.choices.first().and_then(|c| c.message.tool_calls.clone()),
            tool_call_id: None,
            tool_name: None,
            token_count: response.usage.as_ref().map(|u| u.total_tokens).unwrap_or(0) as i32,
            model_id: session.model_id,
            provider_id: session.provider_id,
            latency_ms: None,
            status: crate::db::models::MessageStatus::Completed,
            error: None,
            metadata: serde_json::json!({
                "finish_reason": response.choices.first().and_then(|c| c.finish_reason.clone()),
            }),
            created_at: chrono::Utc::now(),
        };
        self.session_manager.add_message(&assistant_message).await?;

        // Handle tool calls if any
        if let Some(tool_calls) = response.choices.first().and_then(|c| c.message.tool_calls.clone()) {
            if !tool_calls.is_empty() {
                self.handle_tool_calls(session_id, user_id, tool_calls, user_role).await?;
            }
        }

        Ok(response)
    }

    /// Process streaming message
    pub async fn process_streaming_message(
        &self,
        session_id: Uuid,
        user_id: Uuid,
        content: String,
        user_role: crate::db::models::UserRole,
    ) -> Result<Box<dyn futures::Stream<Item = Result<crate::agents::provider_manager::StreamingChunk>> + Send + Unpin>> {
        let session = self.session_manager.get_session(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("Session not found"))?;

        if session.user_id != user_id {
            return Err(anyhow::anyhow!("Access denied"));
        }

        // Save user message
        let user_message = crate::db::models::AgentMessage {
            id: Uuid::new_v4(),
            session_id,
            role: crate::db::models::MessageRole::User,
            content: Some(content.clone()),
            tool_calls: None,
            tool_call_id: None,
            tool_name: None,
            token_count: 0,
            model_id: session.model_id,
            provider_id: session.provider_id,
            latency_ms: None,
            status: crate::db::models::MessageStatus::Completed,
            error: None,
            metadata: serde_json::json!({}),
            created_at: chrono::Utc::now(),
        };
        self.session_manager.add_message(&user_message).await?;

        // Build chat request
        let messages = self.build_chat_messages(session_id, &session).await?;

        let tools = self.tool_registry.get_function_schemas_for_role(user_role);

        let request = crate::agents::provider_manager::ChatRequest {
            model: session.model_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "default".to_string()),
            messages,
            temperature: Some(session.temperature),
            max_tokens: session.max_tokens,
            stream: Some(true),
            tools: self.tool_registry.get_function_schemas_for_role(user_role),
            tool_choice: Some(crate::agents::provider_manager::ToolChoice::Auto),
        };

        // Get streaming response
        let stream = self.provider_manager.stream_chat(request).await?;

        Ok(stream)
    }

    /// Build chat message history for session
    async fn build_chat_messages(
        &self,
        session_id: Uuid,
        session: &crate::db::models::AgentSession,
    ) -> Result<Vec<ChatMessage>> {
        let mut messages = Vec::new();

        // Add system prompt
        if let Some(system_prompt) = &session.system_prompt {
            messages.push(ChatMessage {
                role: "system".to_string(),
                content: Some(system_prompt.clone()),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            });
        }

        // Get recent messages (last 20)
        let recent_messages = self.session_manager.get_messages(session_id, 20).await?;

        for msg in recent_messages.iter().rev() {
            let chat_msg = ChatMessage {
                role: msg.role.to_string(),
                content: msg.content.clone(),
                tool_calls: msg.tool_calls.clone(),
                tool_call_id: msg.tool_call_id.clone(),
                name: msg.tool_name.clone(),
            };
            messages.push(chat_msg);
        }

        Ok(messages)
    }

    /// Handle tool calls from assistant
    async fn handle_tool_calls(
        &self,
        session_id: Uuid,
        user_id: Uuid,
        tool_calls: Vec<crate::agents::provider_manager::ToolCall>,
        user_role: crate::db::models::UserRole,
    ) -> Result<()> {
        for tool_call in tool_calls {
            debug!("Executing tool: {}", tool_call.function.name);

            // Save tool call message
            let tool_call_msg = crate::db::models::AgentMessage {
                id: Uuid::new_v4(),
                session_id,
                role: crate::db::models::MessageRole::Assistant,
                content: None,
                tool_calls: Some(serde_json::to_value(vec![tool_call.clone()])?),
                tool_call_id: Some(tool_call.id.clone()),
                tool_name: Some(tool_call.function.name.clone()),
                token_count: 0,
                model_id: None,
                provider_id: None,
                latency_ms: None,
                status: crate::db::models::MessageStatus::Completed,
                error: None,
                metadata: serde_json::json!({}),
                created_at: chrono::Utc::now(),
            };
            self.session_manager.add_message(&tool_call_msg).await?;

            // Execute tool
            let tool_context = crate::agents::tool_registry::ToolContext {
                user_id,
                session_id,
                user_role,
                session_data: std::collections::HashMap::new(),
            };

            let tc = crate::agents::tool_registry::ToolCall {
                id: tool_call.id.clone(),
                name: tool_call.function.name.clone(),
                arguments: serde_json::from_str(&tool_call.function.arguments)?,
            };

            let result = self.tool_registry.execute_tool(&tc, &tool_context).await?;

            // Save tool result message
            let tool_result_msg = crate::db::models::AgentMessage {
                id: Uuid::new_v4(),
                session_id,
                role: crate::db::models::MessageRole::Tool,
                content: Some(serde_json::to_string(&result.result)?),
                tool_calls: None,
                tool_call_id: Some(tool_call.id.clone()),
                tool_name: Some(tool_call.function.name.clone()),
                token_count: 0,
                model_id: None,
                provider_id: None,
                latency_ms: None,
                status: crate::db::models::MessageStatus::Completed,
                error: result.error.clone(),
                metadata: serde_json::json!({}),
                created_at: chrono::Utc::now(),
            };
            self.session_manager.add_message(&tool_result_msg).await?;

            // If tool failed, log error
            if let Some(error) = result.error {
                warn!("Tool {} failed: {}", tc.name, error);
            }
        }

        Ok(())
    }

    /// Get session context for tool execution
    pub async fn get_session_context(
        &self,
        session_id: Uuid,
    ) -> Result<Option<crate::agents::tool_registry::ToolContext>> {
        let session = self.session_manager.get_session(session_id).await?;

        if let Some(session) = session {
            Ok(Some(crate::agents::tool_registry::ToolContext {
                user_id: session.user_id,
                session_id,
                user_role: crate::db::models::UserRole::Member, // Would need to fetch from user
                session_data: std::collections::HashMap::new(),
            }))
        } else {
            Ok(None)
        }
    }
}