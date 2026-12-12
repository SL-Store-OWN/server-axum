//! Audit logging

use crate::config::PqcManager;
use crate::db::models::{AuditLog, AuditLogRepository};
use crate::security::encryption::encrypt_audit_fields;
use anyhow::Result;
use chrono::Utc;
use std::net::IpAddr;
use std::sync::Arc;
use uuid::Uuid;

/// Audit logger for security events
pub struct AuditLogger {
    repo: AuditLogRepository,
    pqc: Option<Arc<PqcManager>>,
}

impl AuditLogger {
    pub fn new(repo: AuditLogRepository, pqc: Option<Arc<PqcManager>>) -> Self {
        Self { repo, pqc }
    }

    /// Log an authentication event
    pub async fn log_auth(
        &self,
        user_id: Option<Uuid>,
        event_type: &str,
        success: bool,
        ip: Option<IpAddr>,
        user_agent: Option<&str>,
        failure_reason: Option<&str>,
    ) -> Result<()> {
        let severity = if success { "info" } else { "warning" };

        let log = AuditLog {
            id: Uuid::new_v4(),
            user_id,
            session_id: None,
            event_type: event_type.to_string(),
            event_category: "auth".to_string(),
            severity: severity.to_string(),
            ip_address: ip,
            user_agent: user_agent.map(|s| s.to_string()),
            resource_type: Some("user".to_string()),
            resource_id: user_id,
            old_values: None,
            new_values: None,
            metadata: serde_json::json!({
                "success": success,
                "failure_reason": failure_reason,
            }),
            created_at: Utc::now(),
        };

        self.write_log(log).await
    }

    /// Log an authorization event
    pub async fn log_authorization(
        &self,
        user_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
        action: &str,
        allowed: bool,
        ip: Option<IpAddr>,
    ) -> Result<()> {
        let severity = if allowed { "info" } else { "warning" };

        let log = AuditLog {
            id: Uuid::new_v4(),
            user_id: Some(user_id),
            session_id: None,
            event_type: format!("authorization_{}", action),
            event_category: "authorization".to_string(),
            severity: severity.to_string(),
            ip_address: ip,
            user_agent: None,
            resource_type: Some(resource_type.to_string()),
            resource_id: Some(resource_id),
            old_values: None,
            new_values: None,
            metadata: serde_json::json!({
                "action": action,
                "allowed": allowed,
            }),
            created_at: Utc::now(),
        };

        self.write_log(log).await
    }

    /// Log a data access event
    pub async fn log_data_access(
        &self,
        user_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
        operation: &str,
        ip: Option<IpAddr>,
    ) -> Result<()> {
        let log = AuditLog {
            id: Uuid::new_v4(),
            user_id: Some(user_id),
            session_id: None,
            event_type: format!("data_{}", operation),
            event_category: "data_access".to_string(),
            severity: "info".to_string(),
            ip_address: ip,
            user_agent: None,
            resource_type: Some(resource_type.to_string()),
            resource_id: Some(resource_id),
            old_values: None,
            new_values: None,
            metadata: serde_json::json!({
                "operation": operation,
            }),
            created_at: Utc::now(),
        };

        self.write_log(log).await
    }

    /// Log an admin action
    pub async fn log_admin_action(
        &self,
        admin_id: Uuid,
        action: &str,
        resource_type: &str,
        resource_id: Option<Uuid>,
        old_values: Option<serde_json::Value>,
        new_values: Option<serde_json::Value>,
        ip: Option<IpAddr>,
    ) -> Result<()> {
        let log = AuditLog {
            id: Uuid::new_v4(),
            user_id: Some(admin_id),
            session_id: None,
            event_type: format!("admin_{}", action),
            event_category: "admin".to_string(),
            severity: "info".to_string(),
            ip_address: ip,
            user_agent: None,
            resource_type: Some(resource_type.to_string()),
            resource_id,
            old_values,
            new_values,
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
        };

        self.write_log(log).await
    }

    /// Log an AI-related event
    pub async fn log_ai_event(
        &self,
        user_id: Uuid,
        event_type: &str,
        provider: &str,
        model: &str,
        tokens: u64,
        cost_usd: Option<f64>,
        success: bool,
        error: Option<&str>,
        ip: Option<IpAddr>,
    ) -> Result<()> {
        let severity = if success { "info" } else { "error" };

        let log = AuditLog {
            id: Uuid::new_v4(),
            user_id: Some(user_id),
            session_id: None,
            event_type: event_type.to_string(),
            event_category: "ai".to_string(),
            severity: severity.to_string(),
            ip_address: ip,
            user_agent: None,
            resource_type: Some("ai_request".to_string()),
            resource_id: None,
            old_values: None,
            new_values: None,
            metadata: serde_json::json!({
                "provider": provider,
                "model": model,
                "tokens": tokens,
                "cost_usd": cost_usd,
                "success": success,
                "error": error,
            }),
            created_at: Utc::now(),
        };

        self.write_log(log).await
    }

    /// Log a security event
    pub async fn log_security_event(
        &self,
        event_type: &str,
        severity: &str,
        ip: Option<IpAddr>,
        user_agent: Option<&str>,
        details: serde_json::Value,
    ) -> Result<()> {
        let log = AuditLog {
            id: Uuid::new_v4(),
            user_id: None,
            session_id: None,
            event_type: event_type.to_string(),
            event_category: "security".to_string(),
            severity: severity.to_string(),
            ip_address: ip,
            user_agent: user_agent.map(|s| s.to_string()),
            resource_type: None,
            resource_id: None,
            old_values: None,
            new_values: None,
            metadata: details,
            created_at: Utc::now(),
        };

        self.write_log(log).await
    }

    /// Write log entry with optional PQC encryption for sensitive fields
    async fn write_log(&self, mut log: AuditLog) -> Result<()> {
        // Encrypt sensitive fields if PQC is available
        if let Some(pqc) = &self.pqc {
            if let Some(old) = log.old_values.take() {
                log.old_values = Some(encrypt_audit_fields(pqc, &old)?);
            }
            if let Some(new) = log.new_values.take() {
                log.new_values = Some(encrypt_audit_fields(pqc, &new)?);
            }
        }

        self.repo.create(&log).await
    }
}

/// Audit log query helper
pub struct AuditQueryHelper {
    repo: AuditLogRepository,
}

impl AuditQueryHelper {
    pub fn new(repo: AuditLogRepository) -> Self {
        Self { repo }
    }

    pub async fn get_user_activity(&self, user_id: Uuid, limit: u32) -> Result<Vec<AuditLog>> {
        self.repo.list_by_user(user_id, limit).await
    }

    pub async fn get_failed_logins(&self, since: chrono::DateTime<Utc>) -> Result<Vec<AuditLog>> {
        self.repo.list_failed_logins(since).await
    }

    pub async fn get_admin_actions(&self, admin_id: Uuid, limit: u32) -> Result<Vec<AuditLog>> {
        self.repo.list_admin_actions(admin_id, limit).await
    }

    pub async fn get_security_events(&self, severity: &str, since: chrono::DateTime<Utc>) -> Result<Vec<AuditLog>> {
        self.repo.list_security_events(severity, since).await
    }
}