//! Authentication middleware

use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use axum_extra::TypedHeader;
use axum_extra::headers::{Authorization, authorization::Bearer};
use std::sync::Arc;
use crate::auth::jwt::{JwtManager, Claims};
use crate::auth::state::AuthState;
use crate::db::models::UserRole;
use anyhow::Result;

/// Authentication error
#[derive(Debug)]
pub enum AuthError {
    MissingToken,
    InvalidToken,
    ExpiredToken,
    InsufficientPermissions,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AuthError::MissingToken => (StatusCode::UNAUTHORIZED, "Missing authorization token"),
            AuthError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid authorization token"),
            AuthError::ExpiredToken => (StatusCode::UNAUTHORIZED, "Token has expired"),
            AuthError::InsufficientPermissions => (StatusCode::FORBIDDEN, "Insufficient permissions"),
        };

        (status, message).into_response()
    }
}

/// Extract JWT claims from request
pub async fn extract_claims(
    State(state): State<Arc<AuthState>>,
    headers: HeaderMap,
) -> Result<Claims, AuthError> {
    let auth_header = headers
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(AuthError::MissingToken)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(AuthError::InvalidToken)?;

    let jwt_manager = create_jwt_manager(&state.settings)?;
    jwt_manager.validate_access_token(token).map_err(|_| AuthError::InvalidToken)
}

/// Create JWT manager from settings
fn create_jwt_manager(settings: &crate::config::Settings) -> Result<JwtManager> {
    JwtManager::new(
        std::path::Path::new(&settings.jwt_private_key_path),
        std::path::Path::new(&settings.jwt_public_key_path),
        settings.jwt_access_ttl_duration(),
        settings.jwt_refresh_ttl_duration(),
        "sl-store-own".to_string(),
    )
}

/// Authentication middleware - requires valid token
pub async fn auth_middleware(
    State(state): State<Arc<AuthState>>,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    let claims = extract_claims(State(state), request.headers().clone()).await?;

    // Add claims to request extensions
    request.extensions_mut().insert(claims);

    Ok(next.run(request).await)
}

/// Optional authentication middleware - adds claims if valid token present
pub async fn optional_auth_middleware(
    State(state): State<Arc<AuthState>>,
    mut request: Request,
    next: Next,
) -> Response {
    if let Ok(claims) = extract_claims(State(state), request.headers().clone()).await {
        request.extensions_mut().insert(claims);
    }

    next.run(request).await
}

/// Role requirement extractor
pub async fn require_role(
    State(state): State<Arc<AuthState>>,
    required_roles: Vec<UserRole>,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    let claims = extract_claims(State(state), request.headers().clone()).await?;

    let user_role: UserRole = claims.role.parse().map_err(|_| AuthError::InvalidToken)?;

    if !required_roles.contains(&user_role) {
        return Err(AuthError::InsufficientPermissions);
    }

    request.extensions_mut().insert(claims);
    Ok(next.run(request).await)
}

/// Require any of the specified roles
pub async fn require_any_role(
    State(state): State<Arc<AuthState>>,
    required_roles: Vec<UserRole>,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    let claims = extract_claims(State(state), request.headers().clone()).await?;

    let user_role: UserRole = claims.role.parse().map_err(|_| AuthError::InvalidToken)?;

    if !required_roles.contains(&user_role) {
        return Err(AuthError::InsufficientPermissions);
    }

    request.extensions_mut().insert(claims);
    Ok(next.run(request).await)
}

/// Get current user claims from request extensions
pub fn get_current_user(request: &Request) -> Option<&Claims> {
    request.extensions().get::<Claims>()
}

/// Get current user role from request extensions
pub fn get_current_user_role(request: &Request) -> Option<UserRole> {
    request.extensions().get::<Claims>()
        .and_then(|c| c.role.parse().ok())
}