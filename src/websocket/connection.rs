//! WebSocket connection handling

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::agents::provider_manager::{ChatRequest, ChatMessage, StreamingChunk, ToolCall, ToolChoice};
use crate::db::models::UserRole;
use anyhow::Result;
use tracing::{debug, info, warn, error};
use std::sync::Arc;
use tokio::sync::mpsc;

/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    // Client -> Server
    Chat {
        session_id: Uuid,
        content: String,
    },
    ChatStream {
        session_id: Uuid,
        content: String,
    },
    ToolResult {
        session_id: Uuid,
        tool_call_id: String,
        result: serde_json::Value,
        error: Option<String>,
    },
    Ping,
    Auth {
        token: String,
    },
    Subscribe {
        session_id: Uuid,
    },
    Unsubscribe {
        session_id: Uuid,
    },

    // Server -> Client
    ChatResponse {
        session_id: Uuid,
        message_id: Uuid,
        content: String,
        tool_calls: Option<Vec<ToolCall>>,
        finish_reason: Option<String>,
    },
    StreamChunk {
        session_id: Uuid,
        message_id: Uuid,
        delta: Option<String>,
        tool_calls: Option<Vec<ToolCall>>,
        finish_reason: Option<String>,
    },
    ToolCall {
        session_id: Uuid,
        message_id: Uuid,
        tool_calls: Vec<ToolCall>,
    },
    ToolResultAck {
        tool_call_id: String,
        success: bool,
    },
    SessionCreated {
        session_id: Uuid,
    },
    SessionList {
        sessions: Vec<SessionInfo>,
    },
    SessionArchived {
        session_id: Uuid,
    },
    SessionDeleted {
        session_id: Uuid,
    },
    Error {
        code: String,
        message: String,
    },
    Pong,
    Subscribed {
        session_id: Uuid,
    },
    Unsubscribed {
        session_id: Uuid,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: Uuid,
    pub title: Option<String>,
    pub status: String,
    pub message_count: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl WsMessage {
    pub fn to_axum_message(&self) -> Result<Message> {
        let json = serde_json::to_string(self)?;
        Ok(Message::Text(json))
    }

    pub fn from_axum_message(msg: Message) -> Result<Self> {
        match msg {
            Message::Text(text) => {
                let msg: WsMessage = serde_json::from_str(&text)?;
                Ok(msg)
            }
            Message::Binary(_) => Err(anyhow::anyhow!("Binary messages not supported")),
            Message::Ping(_) => Ok(WsMessage::Ping),
            Message::Pong(_) => Ok(WsMessage::Ping), // Treat pong as ping for keepalive
            Message::Close(_) => Err(anyhow::anyhow!("Close message")),
        }
    }
}

/// WebSocket connection handler
pub struct WsConnection {
    session_id: Option<Uuid>,
    user_id: Option<Uuid>,
    user_role: Option<UserRole>,
    sender: mpsc::UnboundedSender<WsMessage>,
    receiver: mpsc::UnboundedReceiver<WsMessage>,
}

impl WsConnection {
    pub fn new() -> (Self, mpsc::UnboundedSender<WsMessage>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let conn = Self {
            session_id: None,
            user_id: None,
            user_role: None,
            sender: tx.clone(),
            receiver: rx,
        };
        (conn, tx)
    }

    pub fn sender(&self) -> mpsc::UnboundedSender<WsMessage> {
        self.sender.clone()
    }

    pub async fn handle_websocket(
        &mut self,
        ws: WebSocket,
        agents_state: Arc<crate::agents::state::AgentsState>,
    ) {
        let (mut ws_sender, mut ws_receiver) = ws.split();

        // Spawn task to send messages to WebSocket
        let send_task = {
            let mut sender = ws_sender;
            let mut receiver = self.receiver;
            tokio::spawn(async move {
                while let Some(msg) = receiver.recv().await {
                    if let Ok(ws_msg) = msg.to_axum_message() {
                        if sender.send(ws_msg).await.is_err() {
                            break;
                        }
                    }
                }
            })
        };

        // Handle incoming WebSocket messages
        let agents_state_clone = agents_state.clone();
        let sender = self.sender.clone();
        let recv_task = tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                match msg {
                    Ok(ws_msg) => {
                        if let Ok(client_msg) = WsMessage::from_axum_message(ws_msg) {
                            if let Err(e) = handle_client_message(
                                client_msg,
                                &mut None, // session_id will be updated
                                &mut None, // user_id
                                &mut None, // user_role
                                &sender,
                                &agents_state_clone,
                            ).await {
                                error!("Error handling message: {}", e);
                                let _ = sender.send(WsMessage::Error {
                                    code: "INTERNAL_ERROR".to_string(),
                                    message: e.to_string(),
                                });
                            }
                        }
                    }
                    Err(e) => {
                        warn!("WebSocket error: {}", e);
                        break;
                    }
                }
            })
        };

        // Wait for either task to complete
        tokio::select! {
            _ = send_task => {},
            _ = recv_task => {},
        }
    }
}

/// Handle incoming client message
async fn handle_client_message(
    msg: WsMessage,
    session_id: &mut Option<Uuid>,
    user_id: &mut Option<Uuid>,
    user_role: &mut Option<UserRole>,
    sender: &mpsc::UnboundedSender<WsMessage>,
    agents_state: &Arc<crate::agents::state::AgentsState>,
) -> Result<()> {
    match msg {
        WsMessage::Auth { token } => {
            // Validate JWT token and extract user info
            let jwt_manager = crate::auth::jwt::JwtManager::new(
                std::path::Path::new(&agents_state.settings.jwt_private_key_path),
                std::path::Path::new(&agents_state.settings.jwt_public_key_path),
                agents_state.settings.jwt_access_ttl_duration(),
                agents_state.settings.jwt_refresh_ttl_duration(),
                "sl-store-own".to_string(),
            )?;

            let claims = jwt_manager.validate_access_token(&token)?;
            let uid = Uuid::parse_str(&claims.sub)?;
            let role: UserRole = claims.role.parse()?;

            *user_id = Some(uid);
            *user_role = Some(role);

            let _ = sender.send(WsMessage::Pong);
        }

        WsMessage::Chat { session_id: sid, content } => {
            if *user_id is None {
                let _ = sender.send(WsMessage::Error {
                    code: "UNAUTHENTICATED".to_string(),
                    message: "Please authenticate first".to_string(),
                });
                return Ok(());
            }

            let uid = user_id.unwrap();
            let role = user_role.unwrap_or(UserRole::Member);

            let response = agents_state.message_processor
                .process_message(sid, uid, content, role)
                .await?;

            let message_id = Uuid::new_v4();
            let _ = sender.send(WsMessage::ChatResponse {
                session_id: sid,
                message_id,
                content: response.choices.first()
                    .and_then(|c| c.message.content.clone())
                    .unwrap_or_default(),
                tool_calls: response.choices.first().and_then(|c| c.message.tool_calls.clone()),
                finish_reason: response.choices.first().and_then(|c| c.finish_reason.clone()),
            });

            // Handle tool calls if any
            if let Some(tool_calls) = response.choices.first().and_then(|c| c.message.tool_calls.clone()) {
                if !tool_calls.is_empty() {
                    let _ = sender.send(WsMessage::ToolCall {
                        session_id: sid,
                        message_id,
                        tool_calls,
                    });
                }
            }
        }

        WsMessage::ChatStream { session_id: sid, content } => {
            if *user_id is None {
                let _ = sender.send(WsMessage::Error {
                    code: "UNAUTHENTICATED".to_string(),
                    message: "Please authenticate first".to_string(),
                });
                return Ok(());
            }

            let uid = user_id.unwrap();
            let role = user_role.unwrap_or(UserRole::Member);
            let message_id = Uuid::new_v4();

            let stream = agents_state.message_processor
                .process_streaming_message(sid, uid, content, role)
                .await?;

            use futures::StreamExt;
            let mut stream = stream;
            while let Some(chunk_result) = stream.next().await {
                match chunk_result {
                    Ok(chunk) => {
                        let _ = sender.send(WsMessage::StreamChunk {
                            session_id: sid,
                            message_id,
                            delta: chunk.choices.first().and_then(|c| c.delta.content.clone()),
                            tool_calls: chunk.choices.first().and_then(|c| c.delta.tool_calls.clone()),
                            finish_reason: chunk.choices.first().and_then(|c| c.finish_reason.clone()),
                        });
                    }
                    Err(e) => {
                        error!("Stream error: {}", e);
                        break;
                    }
                }
            }

            let _ = sender.send(WsMessage::StreamChunk {
                session_id: sid,
                message_id,
                delta: None,
                tool_calls: None,
                finish_reason: Some("stop".to_string()),
            });
        }

        WsMessage::ToolResult { session_id: sid, tool_call_id, result, error } => {
            // Tool result handling would be implemented here
            // For now, acknowledge receipt
            let _ = sender.send(WsMessage::ToolResultAck {
                tool_call_id,
                success: error.is_none(),
            });
        }

        WsMessage::Ping => {
            let _ = sender.send(WsMessage::Pong);
        }

        WsMessage::Subscribe { session_id: sid } => {
            *session_id = Some(sid);
            let _ = sender.send(WsMessage::Subscribed { session_id: sid });
        }

        WsMessage::Unsubscribe { session_id: _ } => {
            *session_id = None;
            let _ = sender.send(WsMessage::Unsubscribed { session_id: Uuid::nil() });
        }

        _ => {
            let _ = sender.send(WsMessage::Error {
                code: "UNKNOWN_MESSAGE".to_string(),
                message: "Unknown message type".to_string(),
            });
        }
    }

    Ok(())
}