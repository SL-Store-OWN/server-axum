---
name: server-axum Repository
description: Axum (Rust) backend for SL-Store-OWN platform
tags:
  - agents/entry
  - repo/server-axum
  - org/sl-store-own
updated: 2026-12-12
---

# server-axum — SL-Store-OWN Backend

> [!info] Audience
> This file and everything under `.agents/` are written for AI agents working in this repository. Human-facing documentation lives in `README.md` and `wiki/`.

## Repository Overview

- **Name**: server-axum
- **Description**: Axum (Rust) backend server for the SL-Store-OWN store platform
- **Language**: Rust 2021 Edition
- **Framework**: Axum 0.7 + Tower + Tokio
- **Database**: PostgreSQL 16 + SQLx
- **Real-time**: WebSocket (Tungstenite)
- **AI Integration**: Multi-provider (OpenRouter default + Anthropic, OpenAI, Google, etc.)

## Architecture Highlights

- **Single-owner platform**: Only platform owner can publish goods
- **AGENTS-first**: Native AI agent chat with tool calling, streaming, provider failover
- **PQC encryption**: ML-KEM-768 (KEM) + ML-DSA-65 (signatures) for sensitive data
- **Role-based access**: owner, admin, staff, member (customer)
- **Security by default**: Rate limiting, path traversal protection, audit logging

## Agent Documentation Structure

```
server-axum/
├── AGENTS.md                    # This file
├── .agents/
│   ├── skills/                  # Repo-specific skills (to be created)
│   ├── state/
│   │   ├── project-status.md   # Repo health snapshot
│   │   ├── open-work.md        # In-progress work tracking
│   │   └── known-issues.md     # Known issues
│   ├── history/
│   │   ├── history-index.md    # Change log index
│   │   └── 2026/12/            # Monthly history entries
│   ├── decisions/
│   │   ├── decisions-index.md  # Decisions index
│   │   └── {NNNN}-{slug}.md    # Individual decisions
│   └── plans/                  # Working plans (gitignored)
│       └── tasks.md            # Current plan center
└── src/                        # Source code
```

## Quick Links

- [Project Status](.agents/state/project-status.md)
- [Open Work](.agents/state/open-work.md)
- [Known Issues](.agents/state/known-issues.md)
- [History Index](.agents/history/history-index.md)
- [Decisions Index](.agents/decisions/decisions-index.md)
- [Current Plan](.agents/plans/tasks.md)
- [Org Entry](../AGENTS.md)
- [Workspace Root](../../AGENTS.md)

## Working Rules (Enforced)

1. **Strict repo isolation**: Once in server-axum, stay in this repo
2. **Plan before work**: Every multi-step task gets a plan in `.agents/plans/`
3. **History for every change**: Each task appends to history entry in same commit
4. **Decisions recorded**: Significant technical decisions in `.agents/decisions/`
5. **Agent docs maintained**: Update AGENTS.md and .agents/** in same commit as changes
6. **Model naming**: All stored model IDs use `{platform}/{model}` format (lowercased)
7. **Security first**: Rate limiting, input validation, PQC encryption, audit logging
8. **Data minimization**: Never send server-only data to client (API responses filtered by role)

## Current Autonomous Run

- **Goal**: Implement complete backend per comprehensive plan (19 tasks)
- **Status**: Task 1 (Plan Record) in progress on branch `plan/foundation`
- **Agentic workspace**: `~/.agents/agentic/SL-Store-OWN/server-axum/`
- **Handover**: `handover.md` updated at each step
- **Decision log**: `decision-log.md` for autonomous decisions

## Key Conventions

- **Branches**: `{type}/{noun}` (feat, fix, docs, plan, release, test)
- **Commits**: `type(scope): description` (imperative, no period)
- **Model IDs**: `{platform}/{model}` lowercased (e.g., `anthropic/claude-3-5-sonnet-20241022`)
- **API versions**: `/api/v1/` prefix
- **WebSocket**: `/api/v1/agents/ws` for AGENTS chat