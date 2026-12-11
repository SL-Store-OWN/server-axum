//! Authentication state

use std::sync::Arc;
use sqlx::PgPool;
use crate::config::Settings;
use crate::db::repositories::{UserRepository, LoginAttemptRepository};

/// Authentication state containing repositories and settings
#[derive(Clone)]
pub struct AuthState {
    pub settings: Arc<Settings>,
    pub user_repo: UserRepository,
    pub login_attempt_repo: LoginAttemptRepository,
}

impl AuthState {
    pub fn new(settings: Arc<Settings>, pool: PgPool) -> Self {
        Self {
            settings: settings.clone(),
            user_repo: UserRepository::new(pool.clone()),
            login_attempt_repo: LoginAttemptRepository::new(pool),
        }
    }
}