//! Session repository for tracking active user sessions

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// User session for device tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub device_fingerprint: String,
    pub ip_address: Option<std::net::IpAddr>,
    pub user_agent: Option<String>,
    pub access_token_jti: String,
    pub refresh_token_jti: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Session repository
pub struct SessionRepository {
    pool: PgPool,
}

impl SessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new session
    pub async fn create(&self, session: &UserSession) -> Result<UserSession> {
        let session = sqlx::query_as!(
            UserSession,
            r#"
            INSERT INTO user_sessions (id, user_id, device_fingerprint, ip_address, user_agent, access_token_jti, refresh_token_jti, expires_at, created_at, last_used_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING id, user_id, device_fingerprint, ip_address, user_agent, access_token_jti, refresh_token_jti, expires_at, created_at, last_used_at, revoked_at
            "#,
            session.id,
            session.user_id,
            session.device_fingerprint,
            session.ip_address,
            session.user_agent,
            session.access_token_jti,
            session.refresh_token_jti,
            session.expires_at,
            session.created_at,
            session.last_used_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(session)
    }

    /// Get session by refresh token JTI
    pub async fn get_by_refresh_jti(&self, refresh_token_jti: &str) -> Result<Option<UserSession>> {
        let session = sqlx::query_as!(
            UserSession,
            r#"
            SELECT id, user_id, device_fingerprint, ip_address, user_agent, access_token_jti, refresh_token_jti, expires_at, created_at, last_used_at, revoked_at
            FROM user_sessions
            WHERE refresh_token_jti = $1 AND revoked_at IS NULL AND expires_at > NOW()
            "#,
            refresh_token_jti
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(session)
    }

    /// Get session by access token JTI
    pub async fn get_by_access_jti(&self, access_token_jti: &str) -> Result<Option<UserSession>> {
        let session = sqlx::query_as!(
            UserSession,
            r#"
            SELECT id, user_id, device_fingerprint, ip_address, user_agent, access_token_jti, refresh_token_jti, expires_at, created_at, last_used_at, revoked_at
            FROM user_sessions
            WHERE access_token_jti = $1 AND revoked_at IS NULL AND expires_at > NOW()
            "#,
            access_token_jti
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(session)
    }

    /// Update last used timestamp
    pub async fn update_last_used(&self, id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE user_sessions
            SET last_used_at = NOW()
            WHERE id = $1
            "#,
            id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Revoke session (logout)
    pub async fn revoke(&self, id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE user_sessions
            SET revoked_at = NOW()
            WHERE id = $1
            "#,
            id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Revoke all sessions for user
    pub async fn revoke_all_for_user(&self, user_id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE user_sessions
            SET revoked_at = NOW()
            WHERE user_id = $1 AND revoked_at IS NULL
            "#,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// List active sessions for user
    pub async fn list_for_user(&self, user_id: Uuid) -> Result<Vec<UserSession>> {
        let sessions = sqlx::query_as!(
            UserSession,
            r#"
            SELECT id, user_id, device_fingerprint, ip_address, user_agent, access_token_jti, refresh_token_jti, expires_at, created_at, last_used_at, revoked_at
            FROM user_sessions
            WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > NOW()
            ORDER BY last_used_at DESC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(sessions)
    }

    /// Clean expired sessions
    pub async fn clean_expired(&self) -> Result<u64> {
        let result = sqlx::query!(
            r#"
            DELETE FROM user_sessions
            WHERE expires_at < NOW()
            "#
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}