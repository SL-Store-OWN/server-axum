//! AGENTS Work Continuation
//!
//! Cross-provider/key work serialization and resumption for seamless failover

use std::sync::Arc;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::config::PqcManager;
use crate::agents::provider_manager::{ChatMessage, ToolCall};
use crate::agents::key_manager::KeyManager;
use crate::agents::provider_manager::ProviderManager;
use anyhow::Result;
use tracing::{info, warn, debug, error};

/// Serialized work state for cross-provider continuation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkContinuation {
    pub session_id: Uuid,
    pub message_history: Vec<ChatMessage>,
    pub pending_tool_calls: Vec<PendingToolCall>,
    pub partial_response: Option<String>,
    pub model_context: ModelContext,
    pub checkpoint: Checkpoint,
}

/// Pending tool call that needs to be completed after resume
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
    pub status: ToolCallStatus,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToolCallStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
}

/// Model context for provider-specific state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelContext {
    pub provider_id: String,
    pub model_id: String,
    pub temperature: f32,
    pub system_prompt: Option<String>,
    pub max_tokens: Option<u32>,
    pub tool_choice: String,
}

/// Checkpoint for serialization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub timestamp: DateTime<Utc>,
    pub message_index: usize,
    pub token_count: u64,
    pub provider_id: String,
    pub model_id: String,
}

/// Encrypted continuation payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedContinuation {
    pub data: Vec<u8>,
    pub algorithm: String,
    pub version: u32,
    pub created_at: DateTime<Utc>,
}

/// Work continuation manager
pub struct WorkContinuationManager {
    pqc: Arc<PqcManager>,
    key_manager: Arc<KeyManager>,
    provider_manager: Arc<ProviderManager>,
    redis: Arc<redis::aio::ConnectionManager>,
    ttl: std::time::Duration,
}

impl WorkContinuationManager {
    /// Create new work continuation manager
    pub fn new(
        pqc: Arc<PqcManager>,
        key_manager: Arc<KeyManager>,
        provider_manager: Arc<ProviderManager>,
        redis_url: &str,
    ) -> Result<Self> {
        let client = redis::Client::open(redis_url)?;
        let redis = Arc::new(redis::aio::ConnectionManager::new(client)?);

        Ok(Self {
            pqc,
            key_manager,
            provider_manager,
            redis,
            ttl: std::time::Duration::from_secs(3600), // 1 hour TTL
        })
    }

    /// Create work continuation from current session state
    pub async fn create_continuation(
        &self,
        session_id: Uuid,
        message_history: Vec<ChatMessage>,
        pending_tool_calls: Vec<ToolCall>,
        partial_response: Option<String>,
        model_context: ModelContext,
        current_message_index: usize,
        token_count: u64,
    ) -> Result<WorkContinuation> {
        let checkpoint = Checkpoint {
            timestamp: Utc::now(),
            message_index: current_message_index,
            token_count,
            provider_id: model_context.provider_id.clone(),
            model_id: model_context.model_id.clone(),
        };

        let pending_tool_calls: Vec<PendingToolCall> = pending_tool_calls
            .into_iter()
            .map(|tc| PendingToolCall {
                id: tc.id,
                name: tc.function.name,
                arguments: serde_json::from_str(&tc.function.arguments).unwrap_or_default(),
                status: ToolCallStatus::Pending,
                result: None,
                error: None,
            })
            .collect();

        let continuation = WorkContinuation {
            session_id,
            message_history,
            pending_tool_calls,
            partial_response,
            model_context,
            checkpoint,
        };

        // Store in Redis with encryption
        self.store_continuation(&continuation).await?;

        Ok(continuation)
    }

    /// Store continuation in Redis with PQC encryption
    async fn store_continuation(&self, continuation: &WorkContinuation) -> Result<()> {
        let serialized = serde_json::to_vec(continuation)?;
        let encrypted = self.pqc.encrypt_for_storage(&serialized)?;

        let enc_continuation = EncryptedContinuation {
            data: encrypted.data,
            algorithm: encrypted.algorithm,
            version: encrypted.version,
            created_at: Utc::now(),
        };

        let key = format!("work_continuation:{}", continuation.session_id);
        let serialized = serde_json::to_vec(&enc_continuation)?;

        let mut conn = (*self.redis).clone();
        redis::cmd("SETEX")
            .arg(&key)
            .arg(self.ttl.as_secs())
            .arg(&serialized)
            .query_async(&mut conn)
            .await?;

        debug!("Stored work continuation for session {}", continuation.session_id);
        Ok(())
    }

    /// Retrieve and decrypt continuation from Redis
    pub async fn get_continuation(&self, session_id: Uuid) -> Result<Option<WorkContinuation>> {
        let key = format!("work_continuation:{}", session_id);
        let mut conn = (*self.redis).clone();

        let data: Option<Vec<u8>> = redis::cmd("GET")
            .arg(&key)
            .query_async(&mut conn)
            .await?;

        if let Some(data) = data {
            let enc_continuation: EncryptedContinuation = serde_json::from_slice(&data)?;
            let decrypted = self.pqc.decrypt_from_storage(&crate::security::encryption::EncryptedData {
                data: enc_continuation.data,
                algorithm: enc_continuation.algorithm,
                version: enc_continuation.version,
            })?;

            let continuation: WorkContinuation = serde_json::from_slice(&decrypted)?;
            Ok(Some(continuation))
        } else {
            Ok(None)
        }
    }

    /// Resume work on a new provider/key
    pub async fn resume_on_provider(
        &self,
        session_id: Uuid,
        new_provider_id: String,
        new_model_id: String,
    ) -> Result<WorkContinuation> {
        let mut continuation = self.get_continuation(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("No continuation found for session {}", session_id))?;

        info!("Resuming session {} on provider {} model {}", session_id, new_provider_id, new_model_id);

        // Update model context for new provider
        continuation.model_context.provider_id = new_provider_id.clone();
        continuation.model_context.model_id = new_model_id.clone();
        continuation.checkpoint.provider_id = new_provider_id;
        continuation.model_context.checkpoint.model_id = new_model_id;
        continuation.checkpoint.timestamp = Utc::now();

        // Re-store with updated context
        self.store_continuation(&continuation).await?;

        Ok(continuation)
    }

    /// Get next pending tool call
    pub fn get_next_pending_tool(&self, continuation: &WorkContinuation) -> Option<&PendingToolCall> {
        continuation.pending_tool_calls.iter()
            .find(|tc| matches!(tc.status, ToolCallStatus::Pending))
    }

    /// Mark tool call as in progress
    pub async fn mark_tool_in_progress(&self, session_id: Uuid, tool_call_id: &str) -> Result<()> {
        let mut continuation = self.get_continuation(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("No continuation found"))?;

        if let Some(tool) = continuation.pending_tool_calls.iter_mut()
            .find(|tc| tc.id == tool_call_id) {
            tool.status = ToolCallStatus::InProgress;
        }

        self.store_continuation(&continuation).await?;
        Ok(())
    }

    /// Mark tool call as completed
    pub async fn mark_tool_completed(
        &self,
        session_id: Uuid,
        tool_call_id: &str,
        result: serde_json::Value,
    ) -> Result<()> {
        let mut continuation = self.get_continuation(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("No continuation found"))?;

        if let Some(tool) = continuation.pending_tool_calls.iter_mut()
            .find(|tc| tc.id == tool_call_id) {
            tool.status = ToolCallStatus::Completed;
            tool.result = Some(result);
        }

        self.store_continuation(&continuation).await?;
        Ok(())
    }

    /// Mark tool call as failed
    pub async fn mark_tool_failed(
        &self,
        session_id: Uuid,
        tool_call_id: &str,
        error: String,
    ) -> Result<()> {
        let mut continuation = self.get_continuation(session_id).await?
            .ok_or_else(|| anyhow::anyhow!("No continuation found"))?;

        if let Some(tool) = continuation.pending_tool_calls.iter_mut()
            .find(|tc| tc.id == tool_call_id) {
            tool.status = ToolCallStatus::Failed;
            tool.error = Some(error);
        }

        self.store_continuation(&continuation).await?;
        Ok(())
    }

    /// Delete continuation (cleanup)
    pub async fn delete_continuation(&self, session_id: Uuid) -> Result<()> {
        let key = format!("work_continuation:{}", session_id);
        let mut conn = (*self.redis).clone();
        redis::cmd("DEL")
            .arg(&key)
            .query_async(&mut conn)
            .await?;
        Ok(())
    }

    /// Get continuation metadata without full state
    pub async fn get_continuation_info(&self, session_id: Uuid) -> Result<Option<ContinuationInfo>> {
        let key = format!("work_continuation:{}", session_id);
        let mut conn = (*self.redis).clone();

        let exists: bool = redis::cmd("EXISTS")
            .arg(&key)
            .query_async(&mut conn)
            .await?;

        if !exists {
            return Ok(None);
        }

        let ttl: i64 = redis::cmd("TTL")
            .arg(&key)
            .query_async(&mut conn)
            .await?;

        Ok(Some(ContinuationInfo {
            session_id,
            ttl_seconds: ttl as u64,
            exists: true,
        }))
    }
}

/// Continuation info for monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinuationInfo {
    pub session_id: Uuid,
    pub ttl_seconds: u64,
    pub exists: bool,
}