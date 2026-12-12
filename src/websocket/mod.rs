//! WebSocket module for AGENTS real-time chat

pub mod connection;
pub mod router;
pub mod auth;

pub use connection::{WsConnection, WsMessage};
pub use router::WsRouter;
pub use auth::ws_auth_middleware;