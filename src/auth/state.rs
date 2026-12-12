//! Authentication state

use std::sync::Arc;
use sqlx::PgPool;
use crate::config::Settings;
use crate::db::repositories::{UserRepository, LoginAttemptRepository, SessionRepository};
use crate::auth::email::EmailService;

/// Authentication state containing repositories and settings
#[derive(Clone)]
pub struct AuthState {
    pub settings: Arc<Settings>,
    pub user_repo: UserRepository,
    pub login_attempt_repo: LoginAttemptRepository,
    pub session_repo: SessionRepository,
    pub email_service: EmailService,
}

impl AuthState {
    pub fn new(settings: Arc<Settings>, pool: PgPool) -> Self {
        Self {
            settings: settings.clone(),
            user_repo: UserRepository::new(pool.clone()),
            login_attempt_repo: LoginAttemptRepository::new(pool.clone()),
            session_repo: SessionRepository::new(pool),
            email_service: EmailService::new(settings),
        }
    }
}