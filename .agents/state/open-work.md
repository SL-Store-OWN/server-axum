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
| 5 | Auth System | feat/auth-system | 2026-12-12 | in_progress | agent |

## Details

### Task 5: Auth System
- **Branch**: feat/auth-system
- **Scope**: JWT, Argon2id, email verification, password reset, session management
- **Started**: 2026-12-12
- **Current Step**: Implemented all auth endpoints, session management, email verification, password reset
- **Blockers**: None
- **Next**: Commit and push branch

## Completed This Session
- Email verification with 24-hour tokens
- Password reset with 1-hour tokens (prevents email enumeration)
- Session management with device tracking, concurrent limits
- Session listing and revocation endpoints
- Refresh token rotation with session creation
- Logout revokes session
- Added user_sessions table migration
- Created SessionRepository

## Upcoming
- Task 6: Items API — CRUD, explore (pagination), search
- Task 7: Orders API
- Task 8: PQC Integration