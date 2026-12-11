//! Login Attempt repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::LoginAttempt;

pub struct LoginAttemptRepository {
    pool: PgPool,
}

impl LoginAttemptRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn record(&self, attempt: &LoginAttempt) -> Result<LoginAttempt> {
        let attempt = sqlx::query_as!(
            LoginAttempt,
            r#"
            INSERT INTO login_attempts (id, identifier, identifier_type, success, ip_address, user_agent, failure_reason, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id, identifier, identifier_type, success, ip_address, user_agent, failure_reason, created_at
            "#,
            attempt.id,
            attempt.identifier,
            attempt.identifier_type,
            attempt.success,
            attempt.ip_address,
            attempt.user_agent,
            attempt.failure_reason,
            attempt.created_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(attempt)
    }

    pub async fn count_recent_failures(&self, identifier: &str, since: DateTime) -> Result<i64> {
        let count = sqlx::query_scalar!(
            r#"
            SELECT count(*) FROM login_attempts
            WHERE identifier = $1 AND success = FALSE AND created_at > $2
            "#,
            identifier,
            since
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.unwrap_or(0))
    }
}