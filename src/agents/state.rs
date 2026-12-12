//! AGENTS state container

use std::sync::Arc;
use crate::config::Settings;
use crate::db::repositories::{
    AiProviderRepository, AiKeyRepository, AiModelRepository,
    AgentSessionRepository, AgentMessageRepository, AgentToolRepository,
};
use crate::agents::{
    ProviderManager, KeyManager, ToolRegistry,
    SessionManager, MessageProcessor, WorkContinuationManager,
};
use anyhow::Result;

/// AGENTS state containing all agent-related components
#[derive(Clone)]
pub struct AgentsState {
    pub settings: Arc<Settings>,
    pub provider_manager: Arc<ProviderManager>,
    pub key_manager: Arc<KeyManager>,
    pub tool_registry: Arc<ToolRegistry>,
    pub session_manager: Arc<SessionManager>,
    pub message_processor: Arc<MessageProcessor>,
    pub work_continuation: Arc<WorkContinuationManager>,
}

impl AgentsState {
    pub async fn new(
        settings: Arc<Settings>,
        pool: sqlx::PgPool,
    ) -> Result<Self> {
        // Repositories
        let provider_repo = AiProviderRepository::new(pool.clone());
        let key_repo = AiKeyRepository::new(pool.clone());
        let model_repo = AiModelRepository::new(pool.clone());
        let session_repo = AgentSessionRepository::new(pool.clone());
        let message_repo = AgentMessageRepository::new(pool.clone());
        let tool_repo = AgentToolRepository::new(pool.clone());

        // Provider Manager
        let provider_manager = Arc::new(ProviderManager::new(
            settings.clone(),
            provider_repo,
            model_repo,
        ).await?);

        // Key Manager
        let key_manager = Arc::new(KeyManager::new(
            settings.clone(),
            key_repo,
            provider_manager.clone(),
        ));

        // Tool Registry
        let tool_registry = Arc::new(ToolRegistry::new(
            tool_repo,
        ));

        // Session Manager
        let session_manager = Arc::new(SessionManager::new(
            settings.clone(),
            session_repo,
            message_repo,
            provider_manager.clone(),
            key_manager.clone(),
            tool_registry.clone(),
        ));

        // Message Processor
        let message_processor = Arc::new(MessageProcessor::new(
            settings.clone(),
            provider_manager.clone(),
            key_manager.clone(),
            tool_registry.clone(),
            session_manager.clone(),
        ));

        // Work Continuation Manager
        let work_continuation = Arc::new(WorkContinuationManager::new(
            provider_manager.pqc.clone(),
            key_manager.clone(),
            provider_manager.clone(),
            &settings.redis_url,
        )?);

        Ok(Self {
            settings,
            provider_manager,
            key_manager,
            tool_registry,
            session_manager,
            message_processor,
            work_continuation,
        })
    }
}