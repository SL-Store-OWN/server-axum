//! Security middleware

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use std::net::SocketAddr;
use std::sync::Arc;
use crate::AppState;
use crate::security::rate_limiter::RateLimiterState;
use crate::security::audit::AuditLogger;
use tracing::{debug, warn};

/// Rate limiting middleware
pub async fn rate_limit_middleware(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, (StatusCode, String)> {
    let limiter = &state.security.rate_limiter;
    let path = request.uri().path().to_string();
    let method = request.method().to_string();

    // Determine rate limit based on path
    let (max_requests, window_seconds) = if path.starts_with("/api/v1/auth/login") {
        (10, 60) // 10 per minute for login
    } else if path.starts_with("/api/v1/auth/") {
        (30, 60) // 30 per minute for other auth
    } else if path.starts_with("/api/v1/agents/") {
        (30, 60) // 30 per minute for agents
    } else if path.starts_with("/api/v1/") {
        (60, 60) // 60 per minute for API
    } else {
        (120, 60) // 120 per minute for others
    };

    let key = format!("{}:{}", addr, path);

    let mut limiter = limiter.limiter.lock().await;
    let (allowed, remaining, retry_after) = limiter
        .check_fixed_window(&key, max_requests, window_seconds)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Rate limiter error".to_string()))?;

    // Add rate limit headers
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        "X-RateLimit-Limit",
        max_requests.to_string().parse().unwrap(),
    );
    response.headers_mut().insert(
        "X-RateLimit-Remaining",
        remaining.to_string().parse().unwrap(),
    );
    response.headers_mut().insert(
        "X-RateLimit-Reset",
        (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() + retry_after)
            .to_string()
            .parse()
            .unwrap(),
    );

    if !allowed {
        warn!("Rate limit exceeded for {} {}", addr, path);
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            format!("Rate limit exceeded. Retry after {} seconds", retry_after),
        ));
    }

    Ok(response)
}

/// Security headers middleware
pub async fn security_headers_middleware(
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;

    let headers = response.headers_mut();

    // Content Security Policy
    headers.insert(
        "Content-Security-Policy",
        "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self'; connect-src 'self' wss:; frame-ancestors 'none'; base-uri 'self'; form-action 'self'".parse().unwrap(),
    );

    // Other security headers
    headers.insert("X-Frame-Options", "DENY".parse().unwrap());
    headers.insert("X-Content-Type-Options", "nosniff".parse().unwrap());
    headers.insert("Referrer-Policy", "strict-origin-when-cross-origin".parse().unwrap());
    headers.insert("Permissions-Policy", "camera=(), microphone=(), geolocation=()".parse().unwrap());
    headers.insert("X-DNS-Prefetch-Control", "off".parse().unwrap());
    headers.insert("X-Download-Options", "noopen".parse().unwrap());
    headers.insert("X-Permitted-Cross-Domain-Policies", "none".parse().unwrap());

    // HSTS (only in production)
    // headers.insert("Strict-Transport-Security", "max-age=31536000; includeSubDomains; preload".parse().unwrap());

    response
}

/// Audit logging middleware
pub async fn audit_middleware(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Response {
    let start = std::time::Instant::now();
    let path = request.uri().path().to_string();
    let method = request.method().to_string();
    let user_agent = headers.get("user-agent").and_then(|h| h.to_str().ok()).map(|s| s.to_string());

    // Get user ID from auth if present (would be in extensions)
    let user_id = request.extensions().get::<crate::auth::jwt::Claims>()
        .and_then(|c| uuid::Uuid::parse_str(&c.sub).ok());

    let response = next.run(request).await;

    let duration = start.elapsed();
    let status = response.status().as_u16();

    // Log API access
    let audit = &state.security.audit_logger;
    let _ = audit.log_data_access(
        user_id.unwrap_or_default(),
        "api",
        uuid::Uuid::nil(), // Would be resource ID from path
        &format!("{} {}", method, path),
        Some(addr),
    ).await;

    // Add timing header
    response.headers_mut().insert(
        "X-Response-Time",
        format!("{}ms", duration.as_millis()).parse().unwrap(),
    );

    response
}

/// CORS middleware (additional to tower-http cors)
pub async fn cors_middleware(
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;

    // Ensure CORS headers are present
    if !response.headers().contains_key("access-control-allow-origin") {
        response.headers_mut().insert(
            "access-control-allow-origin",
            "*".parse().unwrap(),
        );
    }

    response
}