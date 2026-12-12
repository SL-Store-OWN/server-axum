//! AGENTS Key Manager
//!
//! Multi-key management with health checks, rotation, and failover

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use uuid::Uuid;
use chrono::{DateTime, Utc, Duration as ChronoDuration};
use crate::config::Settings;
use crate::db::repositories::AiKeyRepository;
use crate::db::models::{AiApiKey, AiProvider};
use anyhow::Result;
use tracing::{info, warn, debug, error};

/// Key health status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyHealth {
    Healthy,
    Unhealthy,
    Expired,
    RateLimited,
}

/// Key manager for multi-key per provider with health tracking
pub struct KeyManager {
    settings: Arc<Settings>,
    key_repo: AiKeyRepository,
    provider_repo: crate::db::repositories::AiProviderRepository,
    health_check_interval: Duration,
    failure_threshold: u32,
    recovery_interval: Duration,
    // Cache for healthy keys per provider
    healthy_keys_cache: Arc<RwLock<std::collections::HashMap<Uuid, Vec<CachedKey>>>>,
}

#[derive(Debug, Clone)]
struct CachedKey {
    key: AiApiKey,
    health: KeyHealth,
    last_checked: DateTime<Utc>,
}

impl KeyManager {
    /// Create new key manager
    pub fn new(
        settings: Arc<Settings>,
        key_repo: AiKeyRepository,
        provider_repo: crate::db::repositories::AiProviderRepository,
    ) -> Self {
        Self {
            settings,
            key_repo,
            provider_repo,
            health_check_interval: Duration::from_secs(300), // 5 minutes
            failure_threshold: 3,
            recovery_interval: Duration::from_secs(3600), // 1 hour
            healthy_keys_cache: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Get a healthy key for the given provider
    pub async fn get_healthy_key(&self, provider_id: Uuid) -> Result<AiApiKey> {
        // Check cache first
        {
            let cache = self.healthy_keys_cache.read().await;
            if let Some(keys) = cache.get(&provider_id) {
                for cached in keys {
                    if cached.health == KeyHealth::Healthy {
                        debug!("Using cached healthy key {} for provider {}", cached.key.id, provider_id);
                        return Ok(cached.key.clone());
                    }
                }
            }
        }

        // Fetch from database
        let keys = self.key_repo.get_healthy_keys(provider_id).await?;

        if keys.is_empty() {
            return Err(anyhow::anyhow!("No healthy keys available for provider {}", provider_id));
        }

        // Update cache
        let mut cache = self.healthy_keys_cache.write().await;
        let cached_keys: Vec<CachedKey> = keys.iter().map(|k| CachedKey {
            key: k.clone(),
            health: KeyHealth::Healthy,
            last_checked: Utc::now(),
        }).collect();
        cache.insert(provider_id, cached_keys);

        // Return first healthy key (least recently used)
        Ok(keys[0].clone())
    }

    /// Report successful key usage
    pub async fn report_success(&self, key_id: Uuid, tokens: u64) -> Result<()> {
        self.key_repo.report_success(key_id, tokens as i64).await?;

        // Update cache
        let mut cache = self.healthy_keys_cache.write().await;
        for keys in cache.values_mut() {
            for cached in keys {
                if cached.key.id == key_id {
                    cached.health = KeyHealth::Healthy;
                    cached.last_checked = Utc::now();
                    break;
                }
            }
        }

        Ok(())
    }

    /// Report key error
    pub async fn report_error(&self, key_id: Uuid, error: &str) -> Result<()> {
        // Classify error
        let is_expired = self.is_key_expired_error(error);
        let is_rate_limited = self.is_rate_limited_error(error);

        if is_expired {
            error!("Key {} expired: {}", key_id, error);
            self.key_repo.report_error(key_id, true).await?;
        } else if is_rate_limited {
            warn!("Key {} rate limited: {}", key_id, error);
            self.key_repo.report_error(key_id, false).await?;
        } else {
            warn!("Key {} error: {}", key_id, error);
            self.key_repo.report_error(key_id, false).await?;
        }

        // Update cache
        let mut cache = self.healthy_keys_cache.write().await;
        for keys in cache.values_mut() {
            for cached in keys {
                if cached.key.id == key_id {
                    if is_expired {
                        cached.health = KeyHealth::Expired;
                    } else if is_rate_limited {
                        cached.health = KeyHealth::RateLimited;
                    } else {
                        cached.health = KeyHealth::Unhealthy;
                    }
                    break;
                }
            }
        }

        Ok(())
    }

    /// Check if error indicates expired/invalid key
    fn is_key_expired_error(&self, error: &str) -> bool {
        let error_lower = error.to_lowercase();
        error_lower.contains("expired") ||
        error_lower.contains("invalid") ||
        error_lower.contains("unauthorized") ||
        error_lower.contains("401") ||
        error_lower.contains("403") ||
        error_lower.contains("revoked") ||
        error_lower.contains("deleted")
    }

    /// Check if error indicates rate limiting
    fn is_rate_limited_error(&self, error: &str) -> bool {
        let error_lower = error.to_lowercase();
        error_lower.contains("rate limit") ||
        error_lower.contains("429") ||
        error_lower.contains("too many requests") ||
        error_lower.contains("quota exceeded")
    }

    /// Start background health check task
    pub async fn start_health_checks(self: Arc<Self>) {
        let mut interval = tokio::time::interval(self.health_check_interval);

        loop {
            interval.tick().await;

            if let Err(e) = self.run_health_checks().await {
                error!("Health check failed: {}", e);
            }
        }
    }

    /// Run health checks on all active keys
    async fn run_health_checks(&self) -> Result<()> {
        info!("Running AI key health checks");

        let providers = self.provider_repo.get_all().await?;

        for provider in providers {
            if !provider.is_enabled { continue; }

            let keys = self.key_repo.get_healthy_keys(provider.id).await?;

            for key in keys {
                if let Err(e) = self.check_key_health(&provider, &key).await {
                    warn!("Health check failed for key {}: {}", key.id, e);
                }
            }
        }

        // Also try to recover unhealthy keys
        self.recover_unhealthy_keys().await?;

        Ok(())
    }

    /// Check health of a specific key
    async fn check_key_health(&self, provider: &AiProvider, key: &AiApiKey) -> Result<()> {
        debug!("Checking health of key {} for provider {}", key.id, provider.name);

        // Make a lightweight test request (e.g., list models)
        let test_request = crate::agents::provider_manager::ChatRequest {
            model: "test".to_string(),
            messages: vec![],
            temperature: Some(0.0),
            max_tokens: Some(1),
            stream: Some(false),
            tools: None,
            tool_choice: None,
        };

        // We'd need a provider instance to test - simplified for now
        // In real implementation, use the provider manager to test

        // For now, just update last_checked
        // Real implementation would make actual API call

        Ok(())
    }

    /// Attempt to recover unhealthy keys
    async fn recover_unhealthy_keys(&self) -> Result<()> {
        // This would query keys marked unhealthy and retry them
        // Implementation depends on database query capabilities
        Ok(())
    }

    /// Switch to next available key for a provider (failover)
    pub async fn failover_key(&self, provider_id: Uuid, failed_key_id: Uuid) -> Result<AiApiKey> {
        warn!("Failing over from key {} for provider {}", failed_key_id, provider_id);

        // Mark failed key as unhealthy
        self.key_repo.report_error(failed_key_id, false).await?;

        // Get next healthy key
        self.get_healthy_key(provider_id).await
    }

    /// Get key statistics
    pub async fn get_key_stats(&self, provider_id: Uuid) -> Result<KeyStats> {
        let keys = self.key_repo.get_healthy_keys(provider_id).await?;

        let total = keys.len();
        let healthy = keys.iter().filter(|k| k.is_healthy).count();
        let total_requests: i64 = keys.iter().map(|k| k.total_requests).sum();
        let total_tokens: i64 = keys.iter().map(|k| k.total_tokens).sum();

        Ok(KeyStats {
            provider_id,
            total_keys: total as u32,
            healthy_keys: healthy as u32,
            total_requests,
            total_tokens,
        })
    }
}

/// Key statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct KeyStats {
    pub provider_id: Uuid,
    pub total_keys: u32,
    pub healthy_keys: u32,
    pub total_requests: i64,
    pub total_tokens: i64,
}