# Changelog — v1.0.0

## SL-Store-OWN Backend v1.0.0

**Release Date:** 2026-12-12
**Repository:** SL-Store-OWN/server-axum

---

## Overview

First stable release of the SL-Store-OWN backend — a single-owner e-commerce platform with first-class AGENTS AI agent support.

---

## Features

### Core Platform
- **Single-owner store**: Only platform owner can publish goods
- **PostgreSQL database** with 6 migrations and 14 repositories
- **REST API** with Axum 0.7, SQLx, and Tower
- **WebSocket support** for real-time AGENTS chat

### Authentication & Authorization
- **JWT RS256** with 15min access / 7d rotating refresh tokens
- **Argon2id** password hashing (64MB memory, 3 iterations, 4 parallelism)
- **Email verification** with 24-hour tokens
- **Password reset** with 1-hour tokens (email enumeration prevention)
- **Session management** with device tracking, concurrent limits (default 5)
- **Role-based access**: Owner, Admin, Staff, Member (Customer)
- **Rate limiting**: Per-endpoint configurable limits

### Items & Orders
- **Public explore** with cursor pagination (10 items default)
- **Item search** by query, category
- **Item detail** with images, stock, pricing
- **Owner-only CRUD** for items
- **Order management**: Create, list, status flow (pending→confirmed→shipped→delivered)
- **Payment webhooks** for payment processing

### AGENTS AI Chat
- **Multi-provider AI**: OpenRouter (default), Anthropic, OpenAI, Google, etc.
- **Streaming chat** with token-by-token WebSocket delivery
- **Tool calling** with role-based access (Member/Staff/Admin/Owner)
- **Multi-key management** with health checks and automatic failover
- **Work continuation** — Cross-provider/key serialization with PQC encryption
- **Session management** with history, archiving, tool call tracking

### Security
- **PQC Encryption**: ML-KEM-768 (KEM) + ML-DSA-65 (signatures)
- **Hybrid encryption**: X25519 + ML-KEM-768 for data at rest
- **Path traversal protection**
- **Input validation & sanitization** (HTML, SQL, email, URL)
- **Audit logging** (immutable, PQC-encrypted sensitive fields)
- **Security headers** (CSP, HSTS, X-Frame-Options, etc.)

### Admin & Owner Console
- **Admin dashboard**: Users, orders, items, AI keys, analytics
- **Owner console**: Platform health, danger zone, admin management
- **Platform settings**: Public/secret separation with PQC encryption
- **AI key management**: Multi-key per provider with health checks

### Settings & Configuration
- **Public/Secret separation**: Public settings exposed to clients
- **Environment config**: Development, staging, production
- **PQC encryption** for sensitive values (ML-KEM-768 + AES-256-GCM)
- **Hot reload ready**: Runtime settings updates

### Testing & Quality
- **Unit tests**: Auth, items, security modules
- **Integration tests**: API endpoint templates
- **Security tests**: Path traversal, input validation, rate limiting
- **Benchmarks**: Security function performance baselines
- **CI/CD**: GitHub Actions with SHA-256 Git support

---

## Security

### Post-Quantum Cryptography
- **ML-KEM-768** for key encapsulation
- **ML-DSA-65** for digital signatures
- **Hybrid X25519 + ML-KEM-768** for data encryption
- **AES-256-GCM** for symmetric encryption

### Data Protection
- **Argon2id** for password hashing
- **RS256 JWT** with short-lived access tokens
- **PQC encryption** for sensitive settings and audit logs
- **Audit logging** with 7-year retention

---

## Deployment

### Docker
- **Multi-stage build**: Builder + runtime stages
- **Development mode**: Hot reload with cargo-watch
- **Docker Compose**: PostgreSQL, Redis, App services

### CI/CD
- **GitHub Actions**: Check, test, build, docker, security, benchmarks
- **SHA-256 Git support** for repository checkout
- **Automated security scanning** (cargo-audit, cargo-deny)
- **Release automation** on workflow dispatch

---

## Breaking Changes

None — this is the initial v1.0.0 release.

---

## Migration Guide

Not applicable for initial release.

---

## Known Issues

- Email service requires SMTP configuration
- WebSocket connections require sticky sessions in load-balanced deployments
- AI provider failover requires at least 2 configured providers per type

---

## Credits

Built with:
- **Axum** — Web framework
- **SQLx** — Database toolkit
- **pqcrypto** — Post-quantum cryptography
- **Tokio** — Async runtime
- **Tungstenite** — WebSocket implementation
- **Tower** — Service middleware

---

## Links

- **Repository**: https://github.com/SL-Store-OWN/server-axum
- **Documentation**: See `wiki/` directory
- **Issues**: https://github.com/SL-Store-OWN/server-axum/issues