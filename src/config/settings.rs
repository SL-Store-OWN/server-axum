//! Application settings and configuration

use std::sync::Arc;
use std::time::Duration;

use config::{Config, Environment, File};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use url::Url;

/// Main application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Application environment
    pub app_env: AppEnv,
    /// Server host
    pub app_host: String,
    /// Server port
    pub app_port: u16,
    /// Public URL
    pub app_url: Url,
    /// Database URL
    pub database_url: String,
    /// Database max connections
    pub database_max_connections: u32,
    /// Redis URL
    pub redis_url: String,
    /// JWT private key path
    pub jwt_private_key_path: String,
    /// JWT public key path
    pub jwt_public_key_path: String,
    /// JWT access token TTL (seconds)
    pub jwt_access_ttl: u64,
    /// JWT refresh token TTL (seconds)
    pub jwt_refresh_ttl: u64,
    /// Argon2 memory cost (KB)
    pub argon2_memory: u32,
    /// Argon2 iterations
    pub argon2_iterations: u32,
    /// Argon2 parallelism
    pub argon2_parallelism: u32,
    /// PQC KEM algorithm
    pub pqc_kem_algorithm: String,
    /// PQC signature algorithm
    pub pqc_sig_algorithm: String,
    /// PQC key directory
    pub pqc_key_dir: String,
    /// AI Provider API keys (comma-separated)
    pub openrouter_api_keys: Vec<String>,
    pub anthropic_api_keys: Vec<String>,
    pub openai_api_keys: Vec<String>,
    pub google_api_keys: Vec<String>,
    /// Default AI provider
    pub default_ai_provider: String,
    /// Rate limiting
    pub rate_limit_login_rpm: u32,
    pub rate_limit_api_rpm: u32,
    pub rate_limit_chat_rpm: u32,
    pub rate_limit_tool_rpm: u32,
    /// CORS origins
    pub cors_origins: Vec<String>,
    /// CSRF secret
    pub csrf_secret: String,
    /// Max concurrent sessions per user
    pub session_max_concurrent: u32,
    /// Log level
    pub log_level: String,
    /// Audit log retention days
    pub audit_log_retention_days: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AppEnv {
    Development,
    Staging,
    Production,
}

impl Settings {
    /// Load settings from environment and config files
    pub fn new() -> anyhow::Result<Self> {
        // Load .env file if present
        dotenv().ok();

        let builder = Config::builder()
            // Default values
            .set_default("app_env", "development")?
            .set_default("app_host", "0.0.0.0")?
            .set_default("app_port", 3000)?
            .set_default("app_url", "http://localhost:3000")?
            .set_default("database_url", "postgresql://postgres:postgres@localhost:5432/sl_store_own")?
            .set_default("database_max_connections", 20)?
            .set_default("redis_url", "redis://localhost:6379/0")?
            .set_default("jwt_private_key_path", "./keys/jwt_private.pem")?
            .set_default("jwt_public_key_path", "./keys/jwt_public.pem")?
            .set_default("jwt_access_ttl", 900)?
            .set_default("jwt_refresh_ttl", 604800)?
            .set_default("argon2_memory", 65536)?
            .set_default("argon2_iterations", 3)?
            .set_default("argon2_parallelism", 4)?
            .set_default("pqc_kem_algorithm", "ML-KEM-768")?
            .set_default("pqc_sig_algorithm", "ML-DSA-65")?
            .set_default("pqc_key_dir", "./keys/pqc/")?
            .set_default("default_ai_provider", "openrouter")?
            .set_default("rate_limit_login_rpm", 10)?
            .set_default("rate_limit_api_rpm", 60)?
            .set_default("rate_limit_chat_rpm", 30)?
            .set_default("rate_limit_tool_rpm", 10)?
            .set_default("session_max_concurrent", 5)?
            .set_default("log_level", "debug")?
            .set_default("audit_log_retention_days", 2555)?;

        // Add config file if exists
        let builder = if std::path::Path::new("config.toml").exists() {
            builder.add_source(File::with_name("config"))
        } else {
            builder
        };

        // Environment variables override
        let builder = builder.add_source(Environment::with_prefix("APP").separator("_"));

        let settings: Settings = builder.build()?.try_deserialize()?;

        // Parse comma-separated API keys
        // Note: This is handled by the deserializer for Vec<String> from comma-separated env var

        Ok(settings)
    }

    /// Get JWT access token TTL as Duration
    pub fn jwt_access_ttl_duration(&self) -> Duration {
        Duration::from_secs(self.jwt_access_ttl)
    }

    /// Get JWT refresh token TTL as Duration
    pub fn jwt_refresh_ttl_duration(&self) -> Duration {
        Duration::from_secs(self.jwt_refresh_ttl)
    }

    /// Check if running in production
    pub fn is_production(&self) -> bool {
        self.app_env == AppEnv::Production
    }

    /// Check if running in development
    pub fn is_development(&self) -> bool {
        self.app_env == AppEnv::Development
    }
}

/// AI Provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProviderConfig {
    pub name: String,
    pub base_url: String,
    pub api_keys: Vec<String>,
    pub protocol: String,
    pub rate_limit_rpm: Option<u32>,
    pub rate_limit_tpm: Option<u32>,
    pub priority: u32,
    pub enabled: bool,
}

impl AiProviderConfig {
    /// Create from settings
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
                enabled: true,
            });
        }

        // Sort by priority (lower = higher priority)
        providers.sort_by_key(|p| p.priority);
        providers
    }
}