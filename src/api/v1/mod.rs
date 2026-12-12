//! API v1 routes

pub mod auth;
pub mod users;
pub mod items;
pub mod orders;
pub mod admin;
pub mod owner;
pub mod agents;
pub mod health;
pub mod settings;

use axum::Router;
use crate::AppState;

/// Create the v1 router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        .nest("/auth", auth::create_router(state.clone()))
        .nest("/users", users::create_router(state.clone()))
        .nest("/items", items::create_router(state.clone()))
        .nest("/orders", orders::create_router(state.clone()))
        .nest("/admin", admin::create_router(state.clone()))
        .nest("/owner", owner::create_router(state.clone()))
        .nest("/agents", agents::create_router(state.clone()))
        .nest("/settings", settings::create_router(state.clone()))
        .nest("/health", health::create_router(state))
}