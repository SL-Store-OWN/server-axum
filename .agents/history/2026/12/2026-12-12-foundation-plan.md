---
name: Foundation Plan
description: Foundation plan for SL-Store-OWN backend implementation
date: 2026-12-12
branch: plan/foundation
---

# 2026-12-12 — Foundation Plan for SL-Store-OWN Backend

## Overview
This history entry records the approved plan for building the SL-Store-OWN backend (server-axum). The plan consists of 19 sequential tasks on stacked branches.

## Plan Summary

| Task | Title | Branch | Scope |
|------|-------|--------|-------|
| 1 | Plan Record | `plan/foundation` | Create history entry, open-work |
| 2 | Project Setup | `feat/project-setup` | Cargo.toml, workspace, CI, .gitignore |
| 3 | Database Foundation | `feat/database-foundation` | Migrations, SQLx models, pool |
| 4 | Core Schema | `feat/core-schema` | Users, items, orders tables + indexes |
| 5 | Auth System | `feat/auth-system` | JWT, Argon2id, middleware, rate limit |
| 6 | Items API | `feat/items-api` | CRUD, explore (pagination), search |
| 7 | Orders API | `feat/orders-api` | Create, list, webhooks, status flow |
| 8 | PQC Integration | `feat/pqc-integration` | ML-KEM-768, ML-DSA-65, key management |
| 9 | Security Hardening | `feat/security-hardening` | Rate limiter, path traversal, audit logs, headers |
| 10 | AGENTS: Provider Manager | `feat/agents-provider-manager` | Multi-provider abstraction, failover |
| 11 | AGENTS: Key Manager | `feat/agents-key-manager` | Multi-key, health checks, rotation |
| 12 | AGENTS: Tool Registry | `feat/agents-tool-registry` | Tool definitions, role-based access |
| 13 | AGENTS: Session & Message | `feat/agents-session-message` | Session lifecycle, message persistence |
| 14 | AGENTS: Streaming WS | `feat/agents-streaming-ws` | WebSocket server, streaming, auth |
| 15 | AGENTS: Work Continuation | `feat/agents-work-continuation` | Cross-provider serialization/resume |
| 16 | Admin/Owner APIs | `feat/admin-owner-apis` | Platform settings, user mgmt, AI keys |
| 17 | Settings & Config | `feat/settings-config` | Platform settings, env config, validation |
| 18 | Testing & Validation | `test/comprehensive` | Unit, integration, security tests |
| 19 | Release | `release/1.0.0` | Version, changelog, tag, deploy |

## Task Details

### Task 1: Plan Record (this task)
- **Branch**: `plan/foundation`
- **Files**: This history entry, `.agents/state/open-work.md`
- **Description**: Create the plan record and open-work tracking entry

### Task 2: Project Setup
- **Branch**: `feat/project-setup` (stacked from `plan/foundation`)
- **Files**: Cargo.toml, .github/workflows/, .gitignore, rustfmt.toml, clippy.toml
- **Description**: Initialize Rust workspace with Axum, SQLx, Tokio, Tower, PQC dependencies

### Task 3: Database Foundation
- **Branch**: `feat/database-foundation`
- **Files**: migrations/, src/db/, sqlx-data.json
- **Description**: SQLx migration runner, connection pool, model generation

### Task 4: Core Schema
- **Branch**: `feat/core-schema`
- **Files**: migrations/0001_initial_schema.sql
- **Description**: Users (owner/admin/staff/member), items, orders, order_items tables with indexes and comments

### Task 5: Auth System
- **Branch**: `feat/auth-system`
- **Files**: src/auth/, src/api/v1/auth.rs
- **Description**: RS256 JWT, Argon2id password hashing, auth middleware, role guards, login rate limiting

### Task 6: Items API
- **Branch**: `feat/items-api`
- **Files**: src/api/v1/items.rs, src/db/repositories/items.rs
- **Description**: CRUD for items (owner-only create/update), explore with cursor pagination, search

### Task 7: Orders API
- **Branch**: `feat/orders-api`
- **Files**: src/api/v1/orders.rs, src/db/repositories/orders.rs
- **Description**: Order creation, listing, status transitions, webhook endpoints

### Task 8: PQC Integration
- **Branch**: `feat/pqc-integration`
- **Files**: src/config/pqc.rs, src/security/encryption.rs
- **Description**: ML-KEM-768 key encapsulation, ML-DSA-65 signatures for sensitive data at rest

### Task 9: Security Hardening
- **Branch**: `feat/security-hardening`
- **Files**: src/security/, src/api/v1/health.rs
- **Description**: Redis rate limiting, path traversal protection, audit logging, security headers

### Task 10: AGENTS Provider Manager
- **Branch**: `feat/agents-provider-manager`
- **Files**: src/agents/provider_manager.rs
- **Description**: Unified interface for OpenRouter, Anthropic, OpenAI, Google, etc. with failover

### Task 11: AGENTS Key Manager
- **Branch**: `feat/agents-key-manager`
- **Files**: src/agents/key_manager.rs
- **Description**: Multiple keys per provider, health checks, automatic rotation, error classification

### Task 12: AGENTS Tool Registry
- **Branch**: `feat/agents-tool-registry`
- **Files**: src/agents/tool_registry.rs
- **Description**: Tool definitions with JSON Schema, role-based access (member/staff/admin/owner)

### Task 13: AGENTS Session & Message
- **Branch**: `feat/agents-session-message`
- **Files**: src/agents/session_manager.rs, src/agents/message_processor.rs
- **Description**: Session lifecycle, message persistence, tool call execution

### Task 14: AGENTS Streaming WebSocket
- **Branch**: `feat/agents-streaming-ws`
- **Files**: src/websocket/, src/api/v1/agents/streaming.rs
- **Description**: WebSocket server for real-time streaming, token-by-token delivery

### Task 15: AGENTS Work Continuation
- **Branch**: `feat/agents-work-continuation`
- **Files**: src/agents/work_continuation.rs
- **Description**: Serialize conversation state, encrypt with PQC, resume on different provider/key

### Task 16: Admin/Owner APIs
- **Branch**: `feat/admin-owner-apis`
- **Files**: src/api/v1/admin.rs, src/api/v1/owner.rs
- **Description**: Platform settings, user management, AI key management, analytics

### Task 17: Settings & Config
- **Branch**: `feat/settings-config`
- **Files**: src/config/settings.rs, src/api/v1/settings.rs
- **Description**: Platform settings (public/secret), environment config, validation

### Task 18: Testing & Validation
- **Branch**: `test/comprehensive`
- **Files**: tests/, benches/
- **Description**: Unit tests, integration tests, security tests, performance benchmarks

### Task 19: Release
- **Branch**: `release/1.0.0`
- **Files**: wiki/logs/1/0/0/, Cargo.toml version
- **Description**: Version bump, changelog, release tag, deployment

## Approval
Plan approved per autonomous workflow with pre-approved merges. User is away.

## Next Task
Task 2: Project Setup on branch `feat/project-setup`