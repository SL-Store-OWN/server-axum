//! Rate limiter implementation using Redis

use redis::{AsyncCommands, Client as RedisClient, ConnectionManager};
use std::sync::Arc;
use std::time::Duration;
use anyhow::Result;
use tracing::{debug, warn};

/// Rate limiter using Redis token bucket
pub struct RateLimiter {
    redis: ConnectionManager,
}

impl RateLimiter {
    pub fn new(redis_url: &str) -> Result<Self> {
        let client = RedisClient::open(redis_url)?;
        let manager = ConnectionManager::new(client)?;
        Ok(Self { redis: manager })
    }

    /// Check and consume a token from the bucket
    /// Returns (allowed, remaining_tokens, retry_after_seconds)
    pub async fn check_limit(
        &mut self,
        key: &str,
        max_tokens: u32,
        refill_rate: f64, // tokens per second
    ) -> Result<(bool, u32, u64)> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();

        let bucket_key = format!("ratelimit:{}", key);

        // Lua script for atomic token bucket
        let script = redis::Script::new(r#"
            local key = KEYS[1]
            local max_tokens = tonumber(ARGV[1])
            local refill_rate = tonumber(ARGV[2])
            local now = tonumber(ARGV[3])
            local cost = tonumber(ARGV[4])

            local bucket = redis.call('HMGET', key, 'tokens', 'last_refill')
            local tokens = tonumber(bucket[1])
            local last_refill = tonumber(bucket[2])

            if tokens == nil then
                tokens = max_tokens
                last_refill = now
            end

            -- Refill tokens
            local elapsed = now - last_refill
            local new_tokens = math.min(max_tokens, tokens + elapsed * refill_rate)

            if new_tokens >= cost then
                new_tokens = new_tokens - cost
                redis.call('HMSET', key, 'tokens', new_tokens, 'last_refill', now)
                redis.call('EXPIRE', key, math.ceil(max_tokens / refill_rate) + 10)
                return {1, new_tokens, 0}
            else
                local retry_after = math.ceil((cost - new_tokens) / refill_rate)
                redis.call('HMSET', key, 'tokens', new_tokens, 'last_refill', now)
                redis.call('EXPIRE', key, math.ceil(max_tokens / refill_rate) + 10)
                return {0, new_tokens, retry_after}
            end
        "#);

        let result: (i32, f64, i64) = script
            .key(&bucket_key)
            .arg(max_tokens)
            .arg(refill_rate)
            .arg(now)
            .arg(1)
            .invoke_async(&mut self.redis)
            .await?;

        let allowed = result.0 == 1;
        let remaining = result.1.floor() as u32;
        let retry_after = if allowed { 0 } else { result.2 as u64 };

        Ok((allowed, remaining, retry_after))
    }

    /// Simple fixed window rate limiter (for login attempts)
    pub async fn check_fixed_window(
        &mut self,
        key: &str,
        max_requests: u32,
        window_seconds: u64,
    ) -> Result<(bool, u32, u64)> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let window_start = now - (now % window_seconds);
        let bucket_key = format!("ratelimit:fixed:{}:{}", key, window_start);

        let count: u32 = self.redis.incr(&bucket_key, 1).await?;

        if count == 1 {
            let _: () = self.redis.expire(&bucket_key, window_seconds as usize).await?;
        }

        let allowed = count <= max_requests;
        let remaining = if allowed { max_requests - count } else { 0 };
        let retry_after = if allowed { 0 } else { window_seconds - (now % window_seconds) };

        if !allowed {
            warn!("Rate limit exceeded for key: {}", key);
        }

        Ok((allowed, remaining, retry_after))
    }
}

/// Rate limiter state for use in middleware
#[derive(Clone)]
pub struct RateLimiterState {
    pub limiter: Arc<tokio::sync::Mutex<RateLimiter>>,
}

impl RateLimiterState {
    pub fn new(redis_url: &str) -> Result<Self> {
        Ok(Self {
            limiter: Arc::new(tokio::sync::Mutex::new(RateLimiter::new(redis_url)?)),
        })
    }
}