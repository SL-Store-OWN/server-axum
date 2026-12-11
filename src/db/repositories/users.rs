//! User repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use anyhow::Result;

use crate::db::models::{
    User, UserRole, UserStatus, PaginationParams, PaginatedResponse,
};

/// User repository for database operations
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new user
    pub async fn create(&self, user: &User) -> Result<User> {
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, email, email_verified, password_hash, display_name, avatar_url, role, status, login_attempts, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            RETURNING id, email, email_verified, password_hash, display_name, avatar_url, role as "role: UserRole", status as "status: UserStatus", last_login_at, login_attempts, locked_until, created_at, updated_at, deleted_at
            "#,
            user.id,
            user.email,
            user.email_verified,
            user.password_hash,
            user.display_name,
            user.avatar_url,
            user.role as UserRole,
            user.status as UserStatus,
            user.login_attempts,
            user.created_at,
            user.updated_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }

    /// Get user by ID
    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, email_verified, password_hash, display_name, avatar_url, role as "role: UserRole", status as "status: UserStatus", last_login_at, login_attempts, locked_until, created_at, updated_at, deleted_at
            FROM users
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    /// Get user by email
    pub async fn get_by_email(&self, email: &str) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, email_verified, password_hash, display_name, avatar_url, role as "role: UserRole", status as "status: UserStatus", last_login_at, login_attempts, locked_until, created_at, updated_at, deleted_at
            FROM users
            WHERE email = $1 AND deleted_at IS NULL
            "#,
            email
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    /// Update user
    pub async fn update(&self, user: &User) -> Result<User> {
        let user = sqlx::query_as!(
            User,
            r#"
            UPDATE users
            SET email = $2, email_verified = $3, password_hash = $4, display_name = $5, avatar_url = $6, role = $7, status = $8, last_login_at = $9, login_attempts = $10, locked_until = $11, updated_at = $12
            WHERE id = $1 AND deleted_at IS NULL
            RETURNING id, email, email_verified, password_hash, display_name, avatar_url, role as "role: UserRole", status as "status: UserStatus", last_login_at, login_attempts, locked_until, created_at, updated_at, deleted_at
            "#,
            user.id,
            user.email,
            user.email_verified,
            user.password_hash,
            user.display_name,
            user.avatar_url,
            user.role as UserRole,
            user.status as UserStatus,
            user.last_login_at,
            user.login_attempts,
            user.locked_until,
            user.updated_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }

    /// Update last login
    pub async fn update_last_login(&self, id: Uuid, login_at: DateTime<Utc>) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE users
            SET last_login_at = $2, login_attempts = 0, locked_until = NULL, updated_at = $3
            WHERE id = $1
            "#,
            id,
            login_at,
            Utc::now()
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Increment login attempts
    pub async fn increment_login_attempts(&self, id: Uuid) -> Result<i16> {
        let row = sqlx::query!(
            r#"
            UPDATE users
            SET login_attempts = login_attempts + 1, updated_at = $2
            WHERE id = $1
            RETURNING login_attempts
            "#,
            id,
            Utc::now()
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(row.login_attempts)
    }

    /// Lock account
    pub async fn lock_account(&self, id: Uuid, locked_until: DateTime<Utc>) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE users
            SET locked_until = $2, updated_at = $3
            WHERE id = $1
            "#,
            id,
            locked_until,
            Utc::now()
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Soft delete user
    pub async fn soft_delete(&self, id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE users
            SET deleted_at = $2, updated_at = $3
            WHERE id = $1
            "#,
            id,
            Utc::now(),
            Utc::now()
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// List users with pagination
    pub async fn list(&self, params: PaginationParams) -> Result<PaginatedResponse<User>> {
        let limit = params.limit.unwrap_or(20).min(100) as i64;
        let cursor = params.cursor.and_then(|c| Uuid::parse_str(&c).ok());

        let users = if let Some(cursor_id) = cursor {
            sqlx::query_as!(
                User,
                r#"
                SELECT id, email, email_verified, password_hash, display_name, avatar_url, role as "role: UserRole", status as "status: UserStatus", last_login_at, login_attempts, locked_until, created_at, updated_at, deleted_at
                FROM users
                WHERE id < $1 AND deleted_at IS NULL
                ORDER BY id DESC
                LIMIT $2
                "#,
                cursor_id,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as!(
                User,
                r#"
                SELECT id, email, email_verified, password_hash, display_name, avatar_url, role as "role: UserRole", status as "status: UserStatus", last_login_at, login_attempts, locked_until, created_at, updated_at, deleted_at
                FROM users
                WHERE deleted_at IS NULL
                ORDER BY id DESC
                LIMIT $1
                "#,
                limit + 1
            )
            .fetch_all(&self.pool)
            .await?
        };

        let has_more = users.len() > limit as usize;
        let items: Vec<User> = users.into_iter().take(limit as usize).collect();

        let next_cursor = items.last().map(|u| u.id.to_string());
        let prev_cursor = None; // Simplified for now

        Ok(PaginatedResponse {
            items,
            next_cursor,
            prev_cursor,
            has_more,
            total_count: None,
        })
    }

    /// Count users
    pub async fn count(&self) -> Result<i64> {
        let count = sqlx::query_scalar!(
            "SELECT count(*) FROM users WHERE deleted_at IS NULL"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.unwrap_or(0))
    }

    /// Get owner user (should be only one)
    pub async fn get_owner(&self) -> Result<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, email_verified, password_hash, display_name, avatar_url, role as "role: UserRole", status as "status: UserStatus", last_login_at, login_attempts, locked_until, created_at, updated_at, deleted_at
            FROM users
            WHERE role = 'owner' AND deleted_at IS NULL
            LIMIT 1
            "#
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }
}