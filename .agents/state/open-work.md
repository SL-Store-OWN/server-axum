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
| 14 | AGENTS Streaming WebSocket | feat/agents-streaming-ws | 2026-12-12 | done | agent |
| 15 | AGENTS Work Continuation | feat/agents-work-continuation | 2026-12-12 | done | agent |
| 16 | Admin/Owner APIs | feat/admin-owner-apis | 2026-12-12 | done | agent |
| 17 | Settings & Config | feat/settings-config | 2026-12-12 | in_progress | agent |

## Details

### Task 17: Settings & Config
- **Branch**: feat/settings-config
- **Scope**: Platform settings API, environment config, public/secret separation, validation
- **Started**: 2026-12-12
- **Current Step**: Settings API with public/secret separation, PQC encryption for sensitive values
- **Blockers**: None
- **Next**: Commit and push branch, create PR

## Completed This Session
- Settings API with public/secret separation
- PQC encryption for sensitive values (ML-KEM-768 + AES-256-GCM)
- Environment config management
- Settings validation and defaults
- Settings API endpoints (public, admin, owner)

## Upcoming
- Task 18: Testing & Validation — Unit, integration, security tests
- Task 19: Release