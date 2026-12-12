//! WebSocket authentication middleware

use axum::{
    extract::{ws::WebSocketUpgrade, State, Query},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use std::sync::Arc;
use crate::AppState;
use crate::auth::jwt::{JwtManager, Claims};

/// WebSocket authentication query parameters
#[derive(serde::Deserialize)]
pub struct WsAuthQuery {
    pub token: Option<String>,
}

/// Extract and validate JWT from WebSocket upgrade request
pub async fn ws_auth_middleware(
    ws: WebSocketUpgrade,
    State(state): State<Arc<crate::AppState>>,
    headers: HeaderMap,
    query: Query<WsAuthQuery>,
) -> Result<Response, StatusCode> {
    // Try to get token from query parameter first, then Authorization header
    let token = query.token.clone()
        .or_else(|| {
            headers
                .get("authorization")
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Bearer "))
                .map(|s| s.to_string())
        })
        .or_else(|| {
            headers
                .get("sec-websocket-protocol")
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Bearer "))
                .map(|s| s.to_string())
        });

    if token.is_none() {
        // Allow connection but mark as unauthenticated
        // The connection handler will require auth for chat operations
    }

    // Validate token if present
    let mut user_id = None;
    let mut user_role = None;

    if let Some(token) = &token {
        let jwt_manager = JwtManager::new(
            std::path::Path::new(&state.settings.jwt_private_key_path),
            std::path::Path::new(&state.settings.jwt_public_key_path),
            state.settings.jwt_access_ttl_duration(),
            state.settings.jwt_refresh_ttl_duration(),
            "sl-store-own".to_string(),
        ).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        if let Ok(claims) = jwt_manager.validate_access_token(token) {
            if let Ok(uid) = uuid::Uuid::parse_str(&claims.sub) {
                user_id = Some(uid);
                user_role = claims.role.parse().ok();
            }
        }
    }

    // Store auth info in WebSocket upgrade extensions
    // This is a simplified approach - in practice you'd use a custom extractor
    let mut response = ws.on_upgrade(|ws| async move {
        // The connection handler will read auth from the WebSocket connection
        // For now, we'll handle auth in the connection handler
    });

    // Note: Axum doesn't easily support passing data through WebSocket upgrade
    // In practice, you'd use a custom WebSocket upgrade extractor or
    // handle auth in the first message (as we do in connection.rs)
    Ok(response)
}

/// Validate WebSocket token from first message
pub async fn validate_ws_token(
    state: &Arc<crate::AppState>,
    token: &str,
) -> Result<(uuid::Uuid, crate::db::models::UserRole), StatusCode> {
    let jwt_manager = JwtManager::new(
        std::path::Path::new(&state.settings.jwt_private_key_path),
        std::path::Path::new(&state.settings.jwt_public_key_path),
        state.settings.jwt_access_ttl_duration(),
        state.settings.jwt_refresh_ttl_duration(),
        "sl-store-own".to_string(),
    ).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let claims = jwt_manager.validate_access_token(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let role = claims.role.parse()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    Ok((user_id, role))
}