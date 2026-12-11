//! Health check endpoints

use axum::{Router, response::Json, routing::get};
use serde_json::{json, Value};
use crate::AppState;

/// Create health router
pub fn create_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(health_check))
        .route("/db", get(db_health))
        .route("/ready", get(readiness_check))
        .route("/live", get(liveness_check))
}

/// Basic health check
async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "server-axum",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

/// Database health check
async fn db_health(state: crate::AppState) -> Json<Value> {
    match state.db.health_check().await {
        Ok(_) => Json(json!({
            "status": "ok",
            "database": "connected"
        })),
        Err(e) => Json(json!({
            "status": "error",
            "database": "disconnected",
            "error": e.to_string()
        })),
    }
}

/// Readiness check (for Kubernetes)
async fn readiness_check(state: crate::AppState) -> Json<Value> {
    let db_ok = state.db.health_check().await.is_ok();

    if db_ok {
        Json(json!({
            "status": "ready",
            "checks": {
                "database": "ok"
            }
        }))
    } else {
        Json(json!({
            "status": "not_ready",
            "checks": {
                "database": "failed"
            }
        }))
    }
}

/// Liveness check (for Kubernetes)
async fn liveness_check() -> Json<Value> {
    Json(json!({
        "status": "alive"
    }))
}