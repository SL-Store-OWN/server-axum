//! Security state container

use std::sync::Arc;
use crate::config::PqcManager;
use crate::db::repositories::AuditLogRepository;
use crate::security::audit::AuditLogger;
use crate::security::rate_limiter::RateLimiterState;
use anyhow::Result;

/// Security state containing all security-related components
#[derive(Clone)]
pub struct SecurityState {
    pub pqc: Arc<PqcManager>,
    pub rate_limiter: RateLimiterState,
    pub audit_logger: AuditLogger,
}

impl SecurityState {
    pub fn new(
        settings: &crate::config::Settings,
        pool: &sqlx::PgPool,
    ) -> Result<Self> {
        // Initialize PQC manager
        let pqc_key_dir = std::path::Path::new(&settings.pqc_key_dir);
        let pqc = Arc::new(PqcManager::new(pqc_key_dir)?);

        // Initialize rate limiter
        let rate_limiter = RateLimiterState::new(&settings.redis_url)?;

        // Initialize audit logger
        let audit_repo = AuditLogRepository::new(pool.clone());
        let audit_logger = AuditLogger::new(audit_repo, Some(pqc.clone()));

        Ok(Self {
            pqc,
            rate_limiter,
            audit_logger,
        })
    }
}