//! AGENTS API endpoints

pub mod sessions;
pub mod messages;
pub mod streaming;
pub mod tools;

use axum::Router;
use crate::AppState;

/// Create AGENTS router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        .nest("/sessions", sessions::create_router())
        .nest("/messages", messages::create_router())
        .nest("/tools", tools::create_router())
}