# Server-axum Working Plan

**Repository**: SL-Store-OWN/server-axum
**Goal**: Build Rust/Axum backend with PostgreSQL, WebSocket, PQC encryption, AI provider abstraction, AGENTS chat support
**Created**: 2026-12-12

---

## Task List (Sequential, Stacked Branches)

| # | Title | Scope | Branch | Files/Areas | PR |
|---|-------|-------|--------|-------------|----|
| 1 | Plan Record | Create history entry, open-work | `plan/foundation` | `.agents/history/`, `.agents/state/open-work.md` | — |
| 2 | Project Setup | Cargo.toml, workspace, CI, .gitignore | `feat/project-setup` | Cargo.toml, .github/workflows/, .gitignore, rustfmt.toml |  |
| 3 | Database Foundation | Migrations, SQLx models, pool | `feat/database-foundation` | migrations/, src/db/, sqlx-data.json |  |
| 4 | Core Schema | Users, items, orders tables + indexes | `feat/core-schema` | migrations/0001_initial_schema.sql |  |
| 5 | Auth System | JWT, Argon2id, middleware, rate limit | `feat/auth-system` | src/auth/, src/api/v1/auth.rs |  |
| 6 | Items API | CRUD, explore (pagination), search | `feat/items-api` | src/api/v1/items.rs, src/db/repositories/items.rs |  |
| 7 | Orders API | Create, list, webhooks, status flow | `feat/orders-api` | src/api/v1/orders.rs, src/db/repositories/orders.rs |  |
| 8 | PQC Integration | ML-KEM-768, ML-DSA-65, key management | `feat/pqc-integration` | src/config/pqc.rs, src/security/encryption.rs |  |
| 9 | Security Hardening | Rate limiter, path traversal, audit logs, headers | `feat/security-hardening` | src/security/, src/api/v1/health.rs |  |
| 10 | AGENTS: Provider Manager | Multi-provider abstraction, failover | `feat/agents-provider-manager` | src/agents/provider_manager.rs |  |
| 11 | AGENTS: Key Manager | Multi-key, health checks, rotation | `feat/agents-key-manager` | src/agents/key_manager.rs |  |
| 12 | AGENTS: Tool Registry | Tool definitions, role-based access | `feat/agents-tool-registry` | src/agents/tool_registry.rs |  |
| 13 | AGENTS: Session & Message | Session lifecycle, message persistence | `feat/agents-session-message` | src/agents/session_manager.rs, src/agents/message_processor.rs |  |
| 14 | AGENTS: Streaming WS | WebSocket server, streaming, auth | `feat/agents-streaming-ws` | src/websocket/, src/api/v1/agents/streaming.rs |  |
| 15 | AGENTS: Work Continuation | Cross-provider serialization/resume | `feat/agents-work-continuation` | src/agents/work_continuation.rs |  |
| 16 | Admin/Owner APIs | Platform settings, user mgmt, AI keys | `feat/admin-owner-apis` | src/api/v1/admin.rs, src/api/v1/owner.rs |  |
| 17 | Settings & Config | Platform settings, env config, validation | `feat/settings-config` | src/config/settings.rs, src/api/v1/settings.rs |  |
| 18 | Testing & Validation | Unit, integration, security tests | `test/comprehensive` | tests/, benches/ |  |
| 19 | Release | Version, changelog, tag, deploy | `release/1.0.0` | wiki/logs/1/0/0/, Cargo.toml version |  |

---

## Branching Rules (Per plan-creator skill)

- Task 1 branch: **ALWAYS `plan/foundation`**
- Final release task branch: **ALWAYS `release/1.0.0`**
- Task k branches from task k-1 (stacked)
- No parallel work - sequential execution only

---

## Current Status

- [ ] Plan created
- [ ] Plan gate: awaiting user approval (pre-approved per instructions)
- [ ] Task 1: not started

---

## Next Action

Start Task 1: Create plan record (history entry + open-work) on branch `plan/foundation`