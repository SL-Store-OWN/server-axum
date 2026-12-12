---
name: AGENTS Streaming WebSocket
description: WebSocket server for real-time AGENTS chat streaming
date: 2026-12-12
branch: feat/agents-streaming-ws
---

# 2026-12-12 — AGENTS Streaming WebSocket

## Overview
Implemented WebSocket server for real-time AGENTS chat streaming with token-by-token delivery.

## Components Implemented

### 1. WebSocket Connection Handling (`src/websocket/connection.rs`)
- **Message Protocol**: Structured message types for chat, streaming, tool calls, auth, subscriptions
- **Connection Management**: Per-connection state with session tracking
- **Message Routing**: Handle chat, streaming, tool results, ping/pong, auth
- **Channel-based**: MPSC channels for sending messages from handler tasks

### 2. WebSocket Router (`src/websocket/router.rs`)
- **Endpoint**: `/api/v1/agents/ws` and `/api/v1/ws`
- **Upgrade Handling**: WebSocket upgrade with state injection
- **Handler Delegation**: Passes to connection handler

### 3. WebSocket Authentication (`src/websocket/auth.rs`)
- **Token Extraction**: From query param, Authorization header, or Sec-WebSocket-Protocol
- **JWT Validation**: Validates access token and extracts user ID/role
- **Middleware Pattern**: Can be extended for stricter auth

### 4. AGENTS API Endpoints (`src/api/v1/agents/`)
- **Sessions API**: CRUD for chat sessions with pagination
- **Messages API**: List and send messages (non-streaming)
- **Streaming API**: WebSocket endpoint for real-time streaming
- **Tools API**: List tools, get function schemas, admin CRUD

### 5. Main Router Integration (`src/main.rs`)
- **WebSocket Route**: `/api/v1/agents/ws` added to main router
- **State Injection**: AgentsState injected for WebSocket handlers

## Features
- **Token-by-token Streaming**: Real-time delta delivery via WebSocket
- **Tool Call Support**: Server sends tool calls, client returns results
- **Session Management**: Subscribe/unsubscribe to sessions
- **Authentication**: JWT token validation on first message
- **Error Handling**: Structured error messages
- **Heartbeat**: Ping/pong for connection keepalive

## Next Task
Task 15: AGENTS Work Continuation — Cross-provider serialization/resume