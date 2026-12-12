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
| 8 | PQC Integration | feat/pqc-integration | 2026-12-12 | in_progress | agent |
| 9 | Security Hardening | feat/security-hardening | 2026-12-12 | done | agent |

## Details

### Task 8/9: PQC Integration & Security Hardening
- **Branch**: feat/pqc-integration (includes security hardening)
- **Scope**: ML-KEM-768, ML-DSA-65, rate limiter, path traversal, input validation, audit logging, CI fixes
- **Started**: 2026-12-12
- **Current Step**: Security hardening complete, CI fixes applied
- **Blockers**: None
- **Next**: AGENTS Provider Manager

## Completed This Session
- Security hardening: rate limiter (token bucket + fixed window), path traversal protection, input validation/sanitization, audit logging with PQC encryption
- Security middleware: rate limit headers, CSP/security headers, audit logging, CORS
- CI fixes: SHA-256 checkout config, test reporter (cargo2junit + rust reporter)

## Upcoming
- Task 10: AGENTS Provider Manager — Multi-provider abstraction, failover
- Task 11: AGENTS Key Manager — Multi-key health checks
- Task 12: AGENTS Tool Registry — Role-based tool access