//! AGENTS Provider Manager
//!
//! Multi-provider AI abstraction with unified interface for OpenRouter, Anthropic, OpenAI, Google, etc.

use std::collections::HashMap;
use std::sync::Arc;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::config::Settings;
use crate::db::repositories::{AiProviderRepository, AiModelRepository};
use crate::db::models::{AiProvider, AiModel};
use anyhow::Result;
use tracing::{info, warn, debug};

/// Chat completion request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stream: Option<bool>,
    pub tools: Option<Vec<ToolDefinition>>,
    pub tool_choice: Option<ToolChoice>,
}

/// Chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub tool_call_id: Option<String>,
    pub name: Option<String>,
}

/// Tool definition for function calling
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub r#type: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolFunction {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// Tool choice configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolChoice {
    None,
    Auto,
    Required,
    Specific { r#type: String, function: ToolFunctionName },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolFunctionName {
    pub name: String,
}

/// Tool call from model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub r#type: String,
    pub function: ToolCallFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallFunction {
    pub name: String,
    pub arguments: String,
}

/// Chat completion response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<ChatChoice>,
    pub usage: Option<Usage>,
}

/// Chat choice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoice {
    pub index: u32,
    pub message: ChatMessage,
    pub finish_reason: Option<String>,
}

/// Token usage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Streaming response chunk
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamingChunk {
    pub id: String,
    pub model: String,
    pub choices: Vec<StreamingChoice>,
}

/// Streaming choice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamingChoice {
    pub index: u32,
    pub delta: ChatMessage,
    pub finish_reason: Option<String>,
}

/// Model information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub display_name: String,
    pub context_window: u32,
    pub max_output: u32,
    pub supports_tools: bool,
    pub supports_vision: bool,
    pub supports_streaming: bool,
    pub input_price_per_1k: Option<f64>,
    pub output_price_per_1k: Option<f64>,
}

/// Provider trait for unified AI interface
#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse>;
    async fn stream_chat(&self, request: ChatRequest) -> Result<Box<dyn futures::Stream<Item = Result<StreamingChunk>> + Send + Unpin>>;
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;
    fn name(&self) -> &str;
    fn protocol(&self) -> &str;
}

/// Provider manager for multi-provider AI abstraction
pub struct ProviderManager {
    settings: Arc<Settings>,
    providers: HashMap<String, Arc<dyn AiProvider>>,
    default_provider: String,
    fallback_chain: Vec<String>,
    provider_repo: AiProviderRepository,
    model_repo: AiModelRepository,
}

impl ProviderManager {
    /// Create new provider manager
    pub async fn new(
        settings: Arc<Settings>,
        provider_repo: AiProviderRepository,
        model_repo: AiModelRepository,
    ) -> Result<Self> {
        let providers_config = AiProviderConfig::from_settings(&settings);

        let mut providers = HashMap::new();
        let mut fallback_chain = Vec::new();
        let mut default_provider = settings.default_ai_provider.clone();

        for config in providers_config {
            let provider: Arc<dyn AiProvider> = match config.name.as_str() {
                "openrouter" => Arc::new(OpenRouterProvider::new(config)?),
                "anthropic" => Arc::new(AnthropicProvider::new(config)?),
                "openai" => Arc::new(OpenAiProvider::new(config)?),
                "google" => Arc::new(GoogleProvider::new(config)?),
                _ => {
                    warn!("Unknown provider: {}", config.name);
                    continue;
                }
            };

            providers.insert(config.name.clone(), provider);
            fallback_chain.push(config.name.clone());

            if config.is_default {
                default_provider = config.name.clone();
            }
        }

        // Sort fallback chain by priority
        fallback_chain.sort_by(|a, b| {
            let pa = providers.get(a).map(|p| p.name()).unwrap_or(a);
            let pb = providers.get(b).map(|p| p.name()).unwrap_or(b);
            pa.cmp(pb)
        });

        Ok(Self {
            settings,
            providers,
            default_provider,
            fallback_chain,
            provider_repo,
            model_repo,
        })
    }

    /// Get provider by name
    pub fn get_provider(&self, name: &str) -> Option<Arc<dyn AiProvider>> {
        self.providers.get(name).cloned()
    }

    /// Get default provider
    pub fn get_default_provider(&self) -> Result<Arc<dyn AiProvider>> {
        self.get_provider(&self.default_provider)
            .ok_or_else(|| anyhow::anyhow!("Default provider not found: {}", self.default_provider))
    }

    /// Execute chat completion with failover
    pub async fn chat_completion(&self, mut request: ChatRequest) -> Result<ChatResponse> {
        let providers_to_try = self.get_provider_chain(&request.model);

        let mut last_error = None;

        for provider_name in providers_to_try {
            if let Some(provider) = self.get_provider(&provider_name) {
                debug!("Trying provider: {}", provider_name);

                match provider.chat_completion(request.clone()).await {
                    Ok(response) => {
                        debug!("Provider {} succeeded", provider_name);
                        return Ok(response);
                    }
                    Err(e) => {
                        warn!("Provider {} failed: {}", provider_name, e);
                        last_error = Some(e);
                        // Continue to next provider
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("All providers failed")))
    }

    /// Stream chat with failover
    pub async fn stream_chat(&self, request: ChatRequest) -> Result<Box<dyn futures::Stream<Item = Result<StreamingChunk>> + Send + Unpin>> {
        let providers_to_try = self.get_provider_chain(&request.model);

        for provider_name in providers_to_try {
            if let Some(provider) = self.get_provider(&provider_name) {
                debug!("Trying streaming provider: {}", provider_name);

                match provider.stream_chat(request.clone()).await {
                    Ok(stream) => {
                        debug!("Streaming provider {} succeeded", provider_name);
                        return Ok(stream);
                    }
                    Err(e) => {
                        warn!("Streaming provider {} failed: {}", provider_name, e);
                        // Continue to next provider
                    }
                }
            }
        }

        Err(anyhow::anyhow!("All streaming providers failed"))
    }

    /// Get provider chain for a model (default -> fallback)
    fn get_provider_chain(&self, model: &str) -> Vec<String> {
        // For now, use fallback chain
        // In future, could check which provider has the model
        self.fallback_chain.clone()
    }

    /// List all available models across providers
    pub async fn list_all_models(&self) -> Result<Vec<ModelInfo>> {
        let mut all_models = Vec::new();

        for provider in self.providers.values() {
            match provider.list_models().await {
                Ok(models) => all_models.extend(models),
                Err(e) => warn!("Failed to list models from {}: {}", provider.name(), e),
            }
        }

        Ok(all_models)
    }
}

/// Provider configuration
#[derive(Debug, Clone)]
pub struct AiProviderConfig {
    pub name: String,
    pub base_url: String,
    pub api_keys: Vec<String>,
    pub protocol: String,
    pub rate_limit_rpm: Option<u32>,
    pub rate_limit_tpm: Option<u32>,
    pub priority: u32,
    pub is_default: bool,
    pub enabled: bool,
}

impl AiProviderConfig {
    pub fn from_settings(settings: &Settings) -> Vec<Self> {
        let mut providers = Vec::new();

        if !settings.openrouter_api_keys.is_empty() {
            providers.push(Self {
                name: "openrouter".to_string(),
                base_url: "https://openrouter.ai/api/v1".to_string(),
                api_keys: settings.openrouter_api_keys.clone(),
                protocol: "openai-compatible".to_string(),
                rate_limit_rpm: Some(1000),
                rate_limit_tpm: Some(100000),
                priority: 10,
                is_default: settings.default_ai_provider == "openrouter",
                enabled: true,
            });
        }

        if !settings.anthropic_api_keys.is_empty() {
            providers.push(Self {
                name: "anthropic".to_string(),
                base_url: "https://api.anthropic.com".to_string(),
                api_keys: settings.anthropic_api_keys.clone(),
                protocol: "anthropic-messages".to_string(),
                rate_limit_rpm: Some(500),
                rate_limit_tpm: Some(50000),
                priority: 20,
                is_default: settings.default_ai_provider == "anthropic",
                enabled: true,
            });
        }

        if !settings.openai_api_keys.is_empty() {
            providers.push(Self {
                name: "openai".to_string(),
                base_url: "https://api.openai.com/v1".to_string(),
                api_keys: settings.openai_api_keys.clone(),
                protocol: "openai-native".to_string(),
                rate_limit_rpm: Some(500),
                rate_limit_tpm: Some(50000),
                priority: 30,
                is_default: settings.default_ai_provider == "openai",
                enabled: true,
            });
        }

        if !settings.google_api_keys.is_empty() {
            providers.push(Self {
                name: "google".to_string(),
                base_url: "https://generativelanguage.googleapis.com/v1beta/openai/".to_string(),
                api_keys: settings.google_api_keys.clone(),
                protocol: "openai-compatible".to_string(),
                rate_limit_rpm: Some(1000),
                rate_limit_tpm: Some(100000),
                priority: 40,
                is_default: settings.default_ai_provider == "google",
                enabled: true,
            });
        }

        // Sort by priority
        providers.sort_by_key(|p| p.priority);
        providers
    }
}

/// OpenRouter provider implementation
pub struct OpenRouterProvider {
    config: AiProviderConfig,
    client: reqwest::Client,
    current_key_index: std::sync::atomic::AtomicUsize,
}

impl OpenRouterProvider {
    pub fn new(config: AiProviderConfig) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()?;

        Ok(Self {
            config,
            client,
            current_key_index: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    fn get_next_key(&self) -> String {
        let idx = self.current_key_index.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % self.config.api_keys.len();
        self.config.api_keys[idx].clone()
    }
}

#[async_trait]
impl AiProvider for OpenRouterProvider {
    async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse> {
        let api_key = self.get_next_key();

        let response = self.client
            .post(&format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("HTTP-Referer", "https://sl-store-own.com")
            .header("X-Title", "SL-Store-OWN")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("OpenRouter API error: {}", error));
        }

        let chat_response: ChatResponse = response.json().await?;
        Ok(chat_response)
    }

    async fn stream_chat(&self, request: ChatRequest) -> Result<Box<dyn futures::Stream<Item = Result<StreamingChunk>> + Send + Unpin>> {
        let api_key = self.get_next_key();
        let mut request = request;
        request.stream = Some(true);

        let response = self.client
            .post(&format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("HTTP-Referer", "https://sl-store-own.com")
            .header("X-Title", "SL-Store-OWN")
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("OpenRouter streaming error: {}", error));
        }

        // Convert response stream to StreamingChunk stream
        let stream = response.bytes_stream().map(|chunk_result| {
            chunk_result
                .map_err(|e| anyhow::anyhow!("Stream error: {}", e))
                .and_then(|bytes| {
                    // Parse SSE format
                    let text = String::from_utf8_lossy(&bytes);
                    for line in text.lines() {
                        if line.starts_with("data: ") {
                            let data = &line[6..];
                            if data == "[DONE]" {
                                continue;
                            }
                            if let Ok(chunk) = serde_json::from_str::<StreamingChunk>(data) {
                                return Ok(chunk);
                            }
                        }
                    }
                    Err(anyhow::anyhow!("Failed to parse SSE chunk"))
                })
        });

        Ok(Box::new(stream))
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        let api_key = self.get_next_key();

        let response = self.client
            .get(&format!("{}/models", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("OpenRouter models error: {}", error));
        }

        #[derive(Deserialize)]
        struct ModelsResponse {
            data: Vec<OpenRouterModel>,
        }

        #[derive(Deserialize)]
        struct OpenRouterModel {
            id: String,
            name: String,
            context_length: u32,
            pricing: Option<OpenRouterPricing>,
            architecture: Option<OpenRouterArchitecture>,
        }

        #[derive(Deserialize)]
        struct OpenRouterPricing {
            prompt: String,
            completion: String,
        }

        #[derive(Deserialize)]
        struct OpenRouterArchitecture {
            modality: String,
        }

        let models_response: ModelsResponse = response.json().await?;

        let models = models_response.data.into_iter().map(|m| ModelInfo {
            id: m.id.clone(),
            display_name: m.name,
            context_window: m.context_length,
            max_output: m.context_length / 4, // Estimate
            supports_tools: true,
            supports_vision: m.architecture.as_ref().map(|a| a.modality.contains("image")).unwrap_or(false),
            supports_streaming: true,
            input_price_per_1k: m.pricing.as_ref().and_then(|p| p.prompt.parse().ok()),
            output_price_per_1k: m.pricing.as_ref().and_then(|p| p.completion.parse().ok()),
        }).collect();

        Ok(models)
    }

    fn name(&self) -> &str {
        "openrouter"
    }

    fn protocol(&self) -> &str {
        "openai-compatible"
    }
}

/// Anthropic provider implementation
pub struct AnthropicProvider {
    config: AiProviderConfig,
    client: reqwest::Client,
    current_key_index: std::sync::atomic::AtomicUsize,
}

impl AnthropicProvider {
    pub fn new(config: AiProviderConfig) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()?;

        Ok(Self {
            config,
            client,
            current_key_index: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    fn get_next_key(&self) -> String {
        let idx = self.current_key_index.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % self.config.api_keys.len();
        self.config.api_keys[idx].clone()
    }
}

#[async_trait]
impl AiProvider for AnthropicProvider {
    async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse> {
        // Anthropic uses different API format - convert to their format
        let api_key = self.get_next_key();

        // For now, use OpenAI-compatible endpoint if available
        // Anthropic also provides OpenAI-compatible endpoint at /v1/
        let response = self.client
            .post(&format!("{}/v1/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("anthropic-version", "2023-06-01")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("Anthropic API error: {}", error));
        }

        let chat_response: ChatResponse = response.json().await?;
        Ok(chat_response)
    }

    async fn stream_chat(&self, request: ChatRequest) -> Result<Box<dyn futures::Stream<Item = Result<StreamingChunk>> + Send + Unpin>> {
        // Similar to OpenRouter but with Anthropic headers
        let api_key = self.get_next_key();
        let mut request = request;
        request.stream = Some(true);

        let response = self.client
            .post(&format!("{}/v1/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("anthropic-version", "2023-06-01")
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("Anthropic streaming error: {}", error));
        }

        let stream = response.bytes_stream().map(|chunk_result| {
            chunk_result
                .map_err(|e| anyhow::anyhow!("Stream error: {}", e))
                .and_then(|bytes| {
                    let text = String::from_utf8_lossy(&bytes);
                    for line in text.lines() {
                        if line.starts_with("data: ") {
                            let data = &line[6..];
                            if data == "[DONE]" { continue; }
                            if let Ok(chunk) = serde_json::from_str::<StreamingChunk>(data) {
                                return Ok(chunk);
                            }
                        }
                    }
                    Err(anyhow::anyhow!("Failed to parse SSE chunk"))
                })
        });

        Ok(Box::new(stream))
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        // Anthropic doesn't have a models list endpoint in OpenAI-compatible mode
        // Return known models
        Ok(vec![
            ModelInfo {
                id: "claude-3-5-sonnet-20241022".to_string(),
                display_name: "Claude 3.5 Sonnet".to_string(),
                context_window: 200000,
                max_output: 8192,
                supports_tools: true,
                supports_vision: true,
                supports_streaming: true,
                input_price_per_1k: Some(3.0),
                output_price_per_1k: Some(15.0),
            },
            ModelInfo {
                id: "claude-3-opus-20240229".to_string(),
                display_name: "Claude 3 Opus".to_string(),
                context_window: 200000,
                max_output: 4096,
                supports_tools: true,
                supports_vision: true,
                supports_streaming: true,
                input_price_per_1k: Some(15.0),
                output_price_per_1k: Some(75.0),
            },
        ])
    }

    fn name(&self) -> &str {
        "anthropic"
    }

    fn protocol(&self) -> &str {
        "anthropic-messages"
    }
}

/// OpenAI provider implementation
pub struct OpenAiProvider {
    config: AiProviderConfig,
    client: reqwest::Client,
    current_key_index: std::sync::atomic::AtomicUsize,
}

impl OpenAiProvider {
    pub fn new(config: AiProviderConfig) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()?;

        Ok(Self {
            config,
            client,
            current_key_index: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    fn get_next_key(&self) -> String {
        let idx = self.current_key_index.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % self.config.api_keys.len();
        self.config.api_keys[idx].clone()
    }
}

#[async_trait]
impl AiProvider for OpenAiProvider {
    async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse> {
        let api_key = self.get_next_key();

        let response = self.client
            .post(&format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("OpenAI API error: {}", error));
        }

        let chat_response: ChatResponse = response.json().await?;
        Ok(chat_response)
    }

    async fn stream_chat(&self, request: ChatRequest) -> Result<Box<dyn futures::Stream<Item = Result<StreamingChunk>> + Send + Unpin>> {
        let api_key = self.get_next_key();
        let mut request = request;
        request.stream = Some(true);

        let response = self.client
            .post(&format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("OpenAI streaming error: {}", error));
        }

        let stream = response.bytes_stream().map(|chunk_result| {
            chunk_result
                .map_err(|e| anyhow::anyhow!("Stream error: {}", e))
                .and_then(|bytes| {
                    let text = String::from_utf8_lossy(&bytes);
                    for line in text.lines() {
                        if line.starts_with("data: ") {
                            let data = &line[6..];
                            if data == "[DONE]" { continue; }
                            if let Ok(chunk) = serde_json::from_str::<StreamingChunk>(data) {
                                return Ok(chunk);
                            }
                        }
                    }
                    Err(anyhow::anyhow!("Failed to parse SSE chunk"))
                })
        });

        Ok(Box::new(stream))
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        let api_key = self.get_next_key();

        let response = self.client
            .get(&format!("{}/models", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("OpenAI models error: {}", error));
        }

        #[derive(Deserialize)]
        struct ModelsResponse {
            data: Vec<OpenAiModel>,
        }

        #[derive(Deserialize)]
        struct OpenAiModel {
            id: String,
        }

        let models_response: ModelsResponse = response.json().await?;

        let models = models_response.data.into_iter().filter_map(|m| {
            // Map known models to ModelInfo
            match m.id.as_str() {
                "gpt-4o" => Some(ModelInfo {
                    id: m.id,
                    display_name: "GPT-4o".to_string(),
                    context_window: 128000,
                    max_output: 4096,
                    supports_tools: true,
                    supports_vision: true,
                    supports_streaming: true,
                    input_price_per_1k: Some(5.0),
                    output_price_per_1k: Some(15.0),
                }),
                "gpt-4o-mini" => Some(ModelInfo {
                    id: m.id,
                    display_name: "GPT-4o Mini".to_string(),
                    context_window: 128000,
                    max_output: 16384,
                    supports_tools: true,
                    supports_vision: true,
                    supports_streaming: true,
                    input_price_per_1k: Some(0.15),
                    output_price_per_1k: Some(0.6),
                }),
                _ => None,
            }
        }).collect();

        Ok(models)
    }

    fn name(&self) -> &str {
        "openai"
    }

    fn protocol(&self) -> &str {
        "openai-native"
    }
}

/// Google provider implementation (via OpenAI-compatible endpoint)
pub struct GoogleProvider {
    config: AiProviderConfig,
    client: reqwest::Client,
    current_key_index: std::sync::atomic::AtomicUsize,
}

impl GoogleProvider {
    pub fn new(config: AiProviderConfig) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()?;

        Ok(Self {
            config,
            client,
            current_key_index: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    fn get_next_key(&self) -> String {
        let idx = self.current_key_index.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % self.config.api_keys.len();
        self.config.api_keys[idx].clone()
    }
}

#[async_trait]
impl AiProvider for GoogleProvider {
    async fn chat_completion(&self, request: ChatRequest) -> Result<ChatResponse> {
        let api_key = self.get_next_key();

        let response = self.client
            .post(&format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("Google API error: {}", error));
        }

        let chat_response: ChatResponse = response.json().await?;
        Ok(chat_response)
    }

    async fn stream_chat(&self, request: ChatRequest) -> Result<Box<dyn futures::Stream<Item = Result<StreamingChunk>> + Send + Unpin>> {
        let api_key = self.get_next_key();
        let mut request = request;
        request.stream = Some(true);

        let response = self.client
            .post(&format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(anyhow::anyhow!("Google streaming error: {}", error));
        }

        let stream = response.bytes_stream().map(|chunk_result| {
            chunk_result
                .map_err(|e| anyhow::anyhow!("Stream error: {}", e))
                .and_then(|bytes| {
                    let text = String::from_utf8_lossy(&bytes);
                    for line in text.lines() {
                        if line.starts_with("data: ") {
                            let data = &line[6..];
                            if data == "[DONE]" { continue; }
                            if let Ok(chunk) = serde_json::from_str::<StreamingChunk>(data) {
                                return Ok(chunk);
                            }
                        }
                    }
                    Err(anyhow::anyhow!("Failed to parse SSE chunk"))
                })
        });

        Ok(Box::new(stream))
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        Ok(vec![
            ModelInfo {
                id: "gemini-1.5-pro".to_string(),
                display_name: "Gemini 1.5 Pro".to_string(),
                context_window: 1000000,
                max_output: 8192,
                supports_tools: true,
                supports_vision: true,
                supports_streaming: true,
                input_price_per_1k: Some(3.5),
                output_price_per_1k: Some(10.5),
            },
            ModelInfo {
                id: "gemini-1.5-flash".to_string(),
                display_name: "Gemini 1.5 Flash".to_string(),
                context_window: 1000000,
                max_output: 8192,
                supports_tools: true,
                supports_vision: true,
                supports_streaming: true,
                input_price_per_1k: Some(0.075),
                output_price_per_1k: Some(0.3),
            },
        ])
    }

    fn name(&self) -> &str {
        "google"
    }

    fn protocol(&self) -> &str {
        "openai-compatible"
    }
}