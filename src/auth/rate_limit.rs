//! Login rate limiting

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use crate::auth::state::AuthState;
use crate::db::repositories::RateLimitRepository;
use tracing::warn;

/// Login rate limiter
#[derive(Clone)]
pub struct LoginRateLimiter {
    repo: RateLimitRepository,
    max_attempts: u32,
    window: Duration,
    lockout_duration: Duration,
}

impl LoginRateLimiter {
    pub fn new(repo: RateLimitRepository, max_attempts: u32, window_minutes: u64, lockout_minutes: u64) -> Self {
        Self {
            repo,
            max_attempts,
            window: Duration::from_secs(window_minutes * 60),
            lockout_duration: Duration::from_secs(lockout_minutes * 60),
        }
    }

    /// Check if identifier is rate limited
    pub async fn check(&self, identifier: &str) -> Result<(), RateLimitExceeded> {
        let count = self.repo.increment(identifier, "login", chrono::Duration::from_std(self.window).unwrap()).await.map_err(|_| RateLimitExceeded)?;

        if count > self.max_attempts {
            warn!("Rate limit exceeded for identifier: {}", identifier);
            return Err(RateLimitExceeded);
        }

        Ok(())
    }
}

/// Rate limit exceeded error
#[derive(Debug)]
pub struct RateLimitExceeded;

impl IntoResponse for RateLimitExceeded {
    fn into_response(self) -> Response {
        (StatusCode::TOO_MANY_REQUESTS, "Too many login attempts. Please try again later.").into_response()
    }
}

/// Login rate limit middleware
pub async fn login_rate_limit(
    State(state): State<Arc<AuthState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, RateLimitExceeded> {
    // Get identifier (email from body or IP)
    let identifier = extract_identifier(&request, addr).await;

    let limiter = LoginRateLimiter::new(
        state.login_attempt_repo.clone(),
        state.settings.rate_limit_login_rpm,
        15, // 15 minute window
        15, // 15 minute lockout
    );

    limiter.check(&identifier).await?;

    Ok(next.run(request).await)
}

/// Extract identifier from request (email or IP)
async fn extract_identifier(request: &Request, addr: SocketAddr) -> String {
    // Try to get email from request body (would need body parsing)
    // For now, use IP address
    addr.to_string()
}