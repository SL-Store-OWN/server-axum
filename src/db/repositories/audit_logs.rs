//! Audit Log repository

use sqlx::PgPool;
use uuid::Uuid;
use chrono::DateTime;
use anyhow::Result;

use crate::db::models::{AuditLog, PaginationParams, PaginatedResponse};

pub struct AuditLogRepository {
    pool: PgPool,
}

impl AuditLogRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, log: &AuditLog) -> Result<AuditLog> {
        let log = sqlx::query_as!(
            AuditLog,
            r#"
            INSERT INTO audit_logs (id, user_id, session_id, event_type, event_category, severity, ip_address, user_agent, resource_type, resource_id, old_values, new_values, metadata, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            RETURNING id, user_id, session_id, event_type, event_category, severity, ip_address, user_agent, resource_type, resource_id, old_values, new_values, metadata, created_at
            "#,
            log.id,
            log.user_id,
            log.session_id,
            log.event_type,
            log.event_category,
            log.severity,
            log.ip_address,
            log.user_agent,
            log.resource_type,
            log.resource_id,
            log.old_values,
            log.new_values,
            log.metadata,
            log.created_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(log)
    }

    pub async fn list(&self, params: PaginationParams) -> Result<PaginatedResponse<AuditLog>> {
        let limit = params.limit.unwrap_or(50).min(200) as i64;
        let logs = sqlx::query_as!(
            AuditLog,
            r#"
            SELECT id, user_id, session_id, event_type, event_category, severity, ip_address, user_agent, resource_type, resource_id, old_values, new_values, metadata, created_at
            FROM audit_logs
            ORDER BY created_at DESC
            LIMIT $1
            "#,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResponse {
            items: logs,
            next_cursor: None,
            prev_cursor: None,
            has_more: false,
            total_count: None,
        })
    }
}