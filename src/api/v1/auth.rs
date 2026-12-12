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
use crate::auth::email::{generate_verification_token, verify_email_token, generate_password_reset_token, verify_password_reset_token};
use crate::auth::state::AuthState;
use crate::db::repositories::UserSession;
use anyhow::Result;

/// Create auth router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/me", get(get_current_user))
        .route("/sessions", get(list_sessions))
        .route("/sessions/:session_id", delete(revoke_session))
        .route("/verify-email", post(verify_email))
        .route("/resend-verification", post(resend_verification))
        .route("/forgot-password", post(forgot_password))
        .route("/reset-password", post(reset_password))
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

    // Create session
    let access_claims = jwt_manager.validate_access_token(&tokens.access_token)?;
    let refresh_claims = jwt_manager.validate_refresh_token(&tokens.refresh_token)?;

    let session = UserSession {
        id: Uuid::new_v4(),
        user_id: user.id,
        device_fingerprint: "web".to_string(), // Would be extracted from request headers
        ip_address: None,
        user_agent: None,
        access_token_jti: access_claims.jti,
        refresh_token_jti: refresh_claims.jti,
        expires_at: tokens.refresh_expires_at,
        created_at: chrono::Utc::now(),
        last_used_at: chrono::Utc::now(),
        revoked_at: None,
    };
    state.auth.session_repo.create(&session).await.map_err(internal_error)?;

    // Send verification email
    let verify_token = generate_verification_token(user.id);
    state.auth.email_service.send_verification_email(&user, &verify_token).await.map_err(internal_error)?;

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

    // Create session
    let access_claims = jwt_manager.validate_access_token(&tokens.access_token)?;
    let refresh_claims = jwt_manager.validate_refresh_token(&tokens.refresh_token)?;

    // Check concurrent session limit
    let active_sessions = state.auth.session_repo.list_for_user(user.id).await.map_err(internal_error)?;
    if active_sessions.len() >= state.settings.session_max_concurrent as usize {
        // Revoke oldest session
        if let Some(oldest) = active_sessions.last() {
            state.auth.session_repo.revoke(oldest.id).await.map_err(internal_error)?;
        }
    }

    let session = UserSession {
        id: Uuid::new_v4(),
        user_id: user.id,
        device_fingerprint: "web".to_string(),
        ip_address: None,
        user_agent: None,
        access_token_jti: access_claims.jti,
        refresh_token_jti: refresh_claims.jti,
        expires_at: tokens.refresh_expires_at,
        created_at: chrono::Utc::now(),
        last_used_at: chrono::Utc::now(),
        revoked_at: None,
    };
    state.auth.session_repo.create(&session).await.map_err(internal_error)?;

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

    // Revoke old session
    if let Some(old_session) = state.auth.session_repo.get_by_refresh_jti(&claims.jti).await.map_err(internal_error)? {
        state.auth.session_repo.revoke(old_session.id).await.map_err(internal_error)?;
    }

    // Generate new token pair
    let tokens = jwt_manager.generate_tokens(user.id, &user.email, &user.role.to_string())?;

    // Create new session
    let access_claims = jwt_manager.validate_access_token(&tokens.access_token)?;
    let refresh_claims = jwt_manager.validate_refresh_token(&tokens.refresh_token)?;

    let session = UserSession {
        id: Uuid::new_v4(),
        user_id: user.id,
        device_fingerprint: "web".to_string(),
        ip_address: None,
        user_agent: None,
        access_token_jti: access_claims.jti,
        refresh_token_jti: refresh_claims.jti,
        expires_at: tokens.refresh_expires_at,
        created_at: chrono::Utc::now(),
        last_used_at: chrono::Utc::now(),
        revoked_at: None,
    };
    state.auth.session_repo.create(&session).await.map_err(internal_error)?;

    Ok(Json(TokenResponse {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        access_expires_at: tokens.access_expires_at,
        refresh_expires_at: tokens.refresh_expires_at,
    }))
}

/// Logout (revoke session)
async fn logout(
    State(state): State<AppState>,
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let jwt_manager = create_jwt_manager(&state.settings)?;
    let claims = jwt_manager.validate_access_token(auth.token())
        .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid token"}))))?;

    // Revoke session
    if let Some(session) = state.auth.session_repo.get_by_access_jti(&claims.jti).await.map_err(internal_error)? {
        state.auth.session_repo.revoke(session.id).await.map_err(internal_error)?;
    }

    Ok(Json(json!({"message": "Logged out successfully"})))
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

/// List active sessions for current user
async fn list_sessions(
    State(state): State<AppState>,
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
) -> Result<Json<Vec<SessionInfo>>, (axum::http::StatusCode, Json<Value>)> {
    let jwt_manager = create_jwt_manager(&state.settings)?;
    let claims = jwt_manager.validate_access_token(auth.token())
        .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid token"}))))?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| internal_error("Invalid user ID"))?;

    let sessions = state.auth.session_repo.list_for_user(user_id).await.map_err(internal_error)?;

    let session_infos: Vec<SessionInfo> = sessions.into_iter().map(|s| SessionInfo {
        id: s.id,
        device_fingerprint: s.device_fingerprint,
        ip_address: s.ip_address.map(|ip| ip.to_string()),
        user_agent: s.user_agent,
        created_at: s.created_at,
        last_used_at: s.last_used_at,
        is_current: s.access_token_jti == claims.jti,
    }).collect();

    Ok(Json(session_infos))
}

/// Revoke a specific session
async fn revoke_session(
    State(state): State<AppState>,
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
    axum::extract::Path(session_id): axum::extract::Path<Uuid>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let jwt_manager = create_jwt_manager(&state.settings)?;
    let claims = jwt_manager.validate_access_token(auth.token())
        .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid token"}))))?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| internal_error("Invalid user ID"))?;

    // Verify session belongs to user
    let sessions = state.auth.session_repo.list_for_user(user_id).await.map_err(internal_error)?;
    if !sessions.iter().any(|s| s.id == session_id) {
        return Err((axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "Session not found"}))));
    }

    state.auth.session_repo.revoke(session_id).await.map_err(internal_error)?;

    Ok(Json(json!({"message": "Session revoked"})))
}

/// Session info for listing
#[derive(Serialize)]
struct SessionInfo {
    id: Uuid,
    device_fingerprint: String,
    ip_address: Option<String>,
    user_agent: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
    last_used_at: chrono::DateTime<chrono::Utc>,
    is_current: bool,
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

/// Verify email request
#[derive(Deserialize)]
struct VerifyEmailRequest {
    token: String,
}

/// Verify email endpoint
async fn verify_email(
    State(state): State<AppState>,
    Json(req): Json<VerifyEmailRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let user_id = verify_email_token(&req.token)
        .ok_or_else(|| (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid or expired verification token"}))))?;

    let mut user = state.auth.user_repo.get_by_id(user_id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "User not found"}))))?;

    user.email_verified = true;
    user.updated_at = chrono::Utc::now();
    state.auth.user_repo.update(&user).await.map_err(internal_error)?;

    Ok(Json(json!({"message": "Email verified successfully"})))
}

/// Resend verification request
#[derive(Deserialize)]
struct ResendVerificationRequest {
    email: String,
}

/// Resend verification email
async fn resend_verification(
    State(state): State<AppState>,
    Json(req): Json<ResendVerificationRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let user = state.auth.user_repo.get_by_email(&req.email).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "User not found"}))))?;

    if user.email_verified {
        return Err((axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Email already verified"}))));
    }

    let token = generate_verification_token(user.id);
    state.auth.email_service.send_verification_email(&user, &token).await.map_err(internal_error)?;

    Ok(Json(json!({"message": "Verification email sent"})))
}

/// Forgot password request
#[derive(Deserialize)]
struct ForgotPasswordRequest {
    email: String,
}

/// Forgot password endpoint
async fn forgot_password(
    State(state): State<AppState>,
    Json(req): Json<ForgotPasswordRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let user = state.auth.user_repo.get_by_email(&req.email).await.map_err(internal_error)?;

    // Always return success to prevent email enumeration
    if let Some(user) = user {
        let token = generate_password_reset_token(user.id);
        state.auth.email_service.send_password_reset_email(&user, &token).await.map_err(internal_error)?;
    }

    Ok(Json(json!({"message": "If the email exists, a password reset link has been sent"})))
}

/// Reset password request
#[derive(Deserialize)]
struct ResetPasswordRequest {
    token: String,
    password: String,
}

/// Reset password endpoint
async fn reset_password(
    State(state): State<AppState>,
    Json(req): Json<ResetPasswordRequest>,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    let user_id = verify_password_reset_token(&req.token)
        .ok_or_else(|| (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid or expired reset token"}))))?;

    // Validate password strength
    validate_password_strength(&req.password)
        .map_err(|e| (axum::http::StatusCode::BAD_REQUEST, Json(json!({"error": e.to_string()}))))?;

    let password_hash = hash_password(&req.password,
        state.settings.argon2_memory,
        state.settings.argon2_iterations,
        state.settings.argon2_parallelism
    ).map_err(internal_error)?;

    let mut user = state.auth.user_repo.get_by_id(user_id).await.map_err(internal_error)?
        .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(json!({"error": "User not found"}))))?;

    user.password_hash = password_hash;
    user.updated_at = chrono::Utc::now();
    user.login_attempts = 0;
    user.locked_until = None;
    state.auth.user_repo.update(&user).await.map_err(internal_error)?;

    Ok(Json(json!({"message": "Password reset successfully"})))
}