//! SL-Store-OWN Backend Server
//!
//! Axum-based REST API and WebSocket server for the SL-Store-OWN platform.
//! Provides authentication, item management, order processing, and AGENTS AI chat.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    body::Body,
    extract::{MatchedPath, Request},
    http::{HeaderValue, Method},
    middleware,
    response::Response,
    routing::{get, post},
    Router,
};
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
    LatencyUnit,
};
use tracing::{info, Level};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod db;
mod auth;
mod api;
mod agents;
mod security;
mod websocket;
mod utils;

use config::Settings;
use db::Database;
use auth::AuthState;
use api::create_router;
use agents::AgentsState;
use security::SecurityState;

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub db: Database,
    pub auth: AuthState,
    pub agents: AgentsState,
    pub security: SecurityState,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    init_tracing()?;

    // Load configuration
    let settings = Arc::new(Settings::new()?);
    info!("Configuration loaded");

    // Initialize database
    let db = Database::new(&settings.database_url).await?;
    info!("Database connected");

    // Run migrations
    db.migrate().await?;
    info!("Migrations applied");

    // Initialize application state
    let auth = AuthState::new(settings.clone());
    let agents = AgentsState::new(settings.clone(), db.pool().clone()).await?;
    let security = SecurityState::new(settings.clone());

    let state = AppState {
        settings: settings.clone(),
        db,
        auth,
        agents,
        security,
    };

    // Build router
    let app = create_app(state);

    // Start server
    let addr: SocketAddr = format!("{}:{}", settings.app_host, settings.app_port).parse()?;
    info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

/// Initialize tracing subscriber
fn init_tracing() -> anyhow::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,axum=debug,tower_http=debug".into());

    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_thread_ids(true)
                .with_thread_names(true)
                .with_file(true)
                .with_line_number(true)
                .json(),
        )
        .init();

    Ok(())
}

/// Create the main application router
fn create_app(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(state.settings.cors_origins.clone())
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE, Method::OPTIONS])
        .allow_headers([axum::http::header::AUTHORIZATION, axum::http::header::CONTENT_TYPE])
        .allow_credentials(true);

    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().include_headers(true))
        .on_response(DefaultOnResponse::new().level(Level::INFO).latency_unit(LatencyUnit::Millis));

    Router::new()
        .route("/health", get(health_check))
        .nest("/api/v1", create_router(state.clone()))
        // WebSocket endpoints
        .route("/api/v1/agents/ws", get(websocket::router::ws_handler))
        .layer(middleware::from_fn_with_state(state.clone(), security::rate_limit_middleware))
        .layer(middleware::from_fn_with_state(state.clone(), security::audit_middleware))
        .layer(ServiceBuilder::new().layer(trace_layer).layer(cors))
        .with_state(state)
}

/// Health check endpoint
async fn health_check() -> &'static str {
    "OK"
}

/// Graceful shutdown signal handler
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, shutting down gracefully");
        }
        _ = terminate => {
            info!("Received SIGTERM, shutting down gracefully");
        }
    }
}