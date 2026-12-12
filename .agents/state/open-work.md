---
name: Open Work
description: In-progress work tracking for server-axum
updated: 2026-12-12
---

# Open Work — server-axum

## In-Flight Items

| ID | Task | Branch | Started | Status | Assignee |
|----|------|--------|---------|--------|----------|
| 1 | Plan Record | plan/foundation | 2026-12-12 | done | agent |
| 2 | Project Setup | feat/project-setup | 2026-12-12 | done | agent |
| 3 | Database Foundation | feat/database-foundation | 2026-12-12 | done | agent |
| 5 | Auth System | feat/auth-system | 2026-12-12 | done | agent |
| 6 | Items API | feat/items-api | 2026-12-12 | done | agent |
| 7 | Orders API | feat/orders-api | 2026-12-12 | done | agent |
| 8 | PQC Integration | feat/pqc-integration | 2026-12-12 | done | agent |
| 9 | Security Hardening | feat/security-hardening | 2026-12-12 | done | agent |
| 10-15 | AGENTS Module | feat/pqc-integration | 2026-12-12 | done | agent |
| 14 | AGENTS Streaming WebSocket | feat/agents-streaming-ws | 2026-12-12 | in_progress | agent |

## Details

### Task 14: AGENTS Streaming WebSocket
- **Branch**: feat/agents-streaming-ws
- **Scope**: WebSocket server, streaming, auth, connection management
- **Started**: 2026-12-12
- **Current Step**: WebSocket connection, router, auth, API endpoints implemented
- **Blockers**: None
- **Next**: Commit and push branch, create PR

## Completed This Session
- WebSocket connection handling with structured message protocol
- WebSocket router with upgrade handling
- WebSocket authentication (JWT from query/header/protocol)
- AGENTS API: sessions, messages, streaming, tools endpoints
- Main router integration for WebSocket endpoint
- Agent docs updated

## Upcoming
- Task 15: AGENTS Work Continuation — Cross-provider serialization/resume
- Task 16: Admin/Owner APIs — Platform settings, user mgmt, AI keys
- Task 17: Settings & Config — Platform settings, env config
- Task 18: Testing & Validation
- Task 19: Release