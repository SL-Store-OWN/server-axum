//! Authentication endpoints

use axum::{Router, Json, routing::{post, get}};
use axum_extra::extract::CookieJar;
use axum_extra::headers::{Authorization, authorization::Bearer};
use axum_extra::TypedHeader;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use crate::AppState;
use crate::auth::jwt::{JwtManager, TokenPair};
use crate::auth::password::{hash_password, verify_password, validate_password_strength};
use crate::auth::state::AuthState;
use anyhow::Result;

/// Create auth router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/me", get(get_current_user))
}

/// Register request
#[derive(Deserialize)]
struct RegisterRequest {
    email: String,
    password: String,
    display_name: String,
}

/// Login request
#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

/// Refresh request
#[derive(Deserialize)]
struct RefreshRequest {
    refresh_token: String,
}

/// Auth response
#[derive(Serialize)]
struct AuthResponse {
    user: UserResponse,
    tokens: TokenResponse,
}

/// Token response
#[derive(Serialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: String,
    access_expires_at: chrono::DateTime<chrono::Utc>,
    refresh_expires_at: chrono::DateTime<chrono::Utc>,
}

/// User response
#[derive(Serialize)]
struct UserResponse {
    id: Uuid,
    email: String,
    display_name: String,
    avatar_url: Option<String>,
    role: String,
    email_verified: bool,
}

/// Register new user
async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (axum::http::StatusCode, Json<Value>)> {
    // Validate password strength
    validate_password_strength(&req.password)
        .map_err(|e| (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    // Check if email already exists
    if state.auth.user_repo.get_by_email(&req.email).await.map_err(internal_error)?.is_some() {
        return Err((axum::http::StatusCode::CONFLICT, Json(json!({"error": "Email already registered"}))));
    }

    // Hash password
    let password_hash = hash_password(&req.password,
        state.settings.argon2_memory,
        state.settings.argon2_iterations,
        state.settings.argon2_parallelism
    ).map_err(internal_error)?;

    // Create user
    let user = crate::db::models::User {
        id: Uuid::new_v4(),
        email: req.email.clone(),
        email_verified: false,
        password_hash,
        display_name: req.display_name.clone(),
        avatar_url: None,
        role: crate::db::models::UserRole::Member,
        status: crate::db::models::UserStatus::Active,
        last_login_at: None,
        login_attempts: 0,
        locked_until: None,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        deleted_at: None,
    };

    let user = state.auth.user_repo.create(&user).await.map_err(internal_error)?;

    // Generate tokens
    let jwt_manager = create_jwt_manager(&state.settings)?;
    let tokens = jwt_manager.generate_tokens(user.id, &user.email, &user.role.to_string())?;

    Ok(Json(AuthResponse {
        user: UserResponse {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
            role: user.role.to_string(),
            email_verified: user.email_verified,
        },
        tokens: TokenResponse {
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
            access_expires_at: tokens.access_expires_at,
            refresh_expires_at: tokens.refresh_expires_at,
        },
    }))
}

/// Login user
async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (axum::http::StatusCode, Json<Value>)> {
    // Get user by email
    let user = state.auth.user_repo.get_by_email(&req.email).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid credentials"}))))?;

    // Check account status
    if user.status != crate::db::models::UserStatus::Active {
        return Err((axum::http::StatusCode::FORBIDDEN, Json(json!({"error": "Account is suspended or banned"}))));
    }

    // Check if locked
    if let Some(locked_until) = user.locked_until {
        if locked_until > chrono::Utc::now() {
            return Err((axum::http::StatusCode::TOO_MANY_REQUESTS, Json(json!({"error": "Account temporarily locked"}))));
        }
    }

    // Verify password
    let valid = verify_password(&req.password, &user.password_hash).map_err(internal_error)?;
    if !valid {
        // Increment login attempts
        let attempts = state.auth.user_repo.increment_login_attempts(user.id).await.map_err(internal_error)?;

        // Lock after 5 failed attempts
        if attempts >= 5 {
            let locked_until = chrono::Utc::now() + chrono::Duration::minutes(15);
            state.auth.user_repo.lock_account(user.id, locked_until).await.map_err(internal_error)?;
        }

        // Record failed attempt
        let attempt = crate::db::models::LoginAttempt {
            id: Uuid::new_v4(),
            identifier: req.email.clone(),
            identifier_type: "email".to_string(),
            success: false,
            ip_address: None,
            user_agent: None,
            failure_reason: Some("invalid_password".to_string()),
            created_at: chrono::Utc::now(),
        };
        state.auth.login_attempt_repo.record(&attempt).await.map_err(internal_error)?;

        return Err((axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid credentials"}))));
    }

    // Reset login attempts on successful login
    state.auth.user_repo.update_last_login(user.id, chrono::Utc::now()).await.map_err(internal_error)?;

    // Record successful attempt
    let attempt = crate::db::models::LoginAttempt {
        id: Uuid::new_v4(),
        identifier: req.email.clone(),
        identifier_type: "email".to_string(),
        success: true,
        ip_address: None,
        user_agent: None,
        failure_reason: None,
        created_at: chrono::Utc::now(),
    };
    state.auth.login_attempt_repo.record(&attempt).await.map_err(internal_error)?;

    // Generate tokens
    let jwt_manager = create_jwt_manager(&state.settings)?;
    let tokens = jwt_manager.generate_tokens(user.id, &user.email, &user.role.to_string())?;

    Ok(Json(AuthResponse {
        user: UserResponse {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
            role: user.role.to_string(),
            email_verified: user.email_verified,
        },
        tokens: TokenResponse {
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
            access_expires_at: tokens.access_expires_at,
            refresh_expires_at: tokens.refresh_expires_at,
        },
    }))
}

/// Refresh access token
async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<TokenResponse>, (axum::http::StatusCode, Json<Value>)> {
    let jwt_manager = create_jwt_manager(&state.settings)?;
    let claims = jwt_manager.validate_refresh_token(&req.refresh_token)
        .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid refresh token"}))))?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| internal_error("Invalid user ID"))?;
    let user = state.auth.user_repo.get_by_id(user_id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "User not found"}))))?;

    if user.status != crate::db::models::UserStatus::Active {
        return Err((axum::http::StatusCode::FORBIDDEN, Json(json!({"error": "Account is suspended or banned"}))));
    }

    // Generate new token pair
    let tokens = jwt_manager.generate_tokens(user.id, &user.email, &user.role.to_string())?;

    Ok(Json(TokenResponse {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        access_expires_at: tokens.access_expires_at,
        refresh_expires_at: tokens.refresh_expires_at,
    }))
}

/// Logout (client-side token invalidation)
async fn logout() -> Json<Value> {
    Json(json!({"message": "Logged out successfully"}))
}

/// Get current user
async fn get_current_user(
    State(state): State<AppState>,
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<UserResponse>, (axum::http::StatusCode, Json<Value>)> {
    let jwt_manager = create_jwt_manager(&state.settings)?;
    let claims = jwt_manager.validate_access_token(auth.token())
        .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid token"}))))?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| internal_error("Invalid user ID"))?;
    let user = state.auth.user_repo.get_by_id(user_id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "User not found"}))))?;

    Ok(Json(UserResponse {
        id: user.id,
        email: user.email,
        display_name: user.display_name,
        avatar_url: user.avatar_url,
        role: user.role.to_string(),
        email_verified: user.email_verified,
    }))
}

/// Create JWT manager
fn create_jwt_manager(settings: &crate::config::Settings) -> Result<JwtManager> {
    JwtManager::new(
        std::path::Path::new(&settings.jwt_private_key_path),
        std::path::Path::new(&settings.jwt_public_key_path),
        settings.jwt_access_ttl_duration(),
        settings.jwt_refresh_ttl_duration(),
        "sl-store-own".to_string(),
    )
}

/// Internal error helper
fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, Json<Value>) {
    tracing::error!("Internal error: {}", e);
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Internal server error"})))
}