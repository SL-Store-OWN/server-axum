---
name: Settings & Config
description: Platform settings and environment configuration management
date: 2026-12-12
branch: feat/settings-config
---

# 2026-12-12 — Settings & Config

## Overview
Implemented platform settings and environment configuration management with public/secret separation.

## Components Implemented

### 1. Settings API (`src/api/v1/settings.rs`)
- **Public Settings**: Accessible without authentication
- **Admin Settings**: Full CRUD for all settings
- **Owner Settings**: Sensitive settings access
- **Validation**: Value type checking (string, number, boolean, json, secret)

### 2. Settings Repository (`src/db/repositories/platform_settings.rs`)
- **PQC Encryption**: Sensitive values encrypted with ML-KEM-768
- **Type Safety**: Value type validation (string, number, boolean, json, secret)
- **Public/Private Separation**: is_public flag controls client exposure
- **Sensitive Flag**: PQC encryption for secrets

### 3. Environment Config (`src/db/repositories/env_config.rs`)
- **Per-Environment Config**: development, staging, production
- **Secret Management**: is_secret flag for PQC encryption
- **Environment Isolation**: Config scoped to environment

### 4. Default Settings (Migration 000005)
- **General**: site_name, site_description, currency, maintenance_mode
- **Pagination**: max_items_per_page, default_page_size
- **AI**: enable_agents_chat, default_ai_provider, default_ai_model, ai_temperature, ai_max_tokens
- **Security**: rate limits, session limits, JWT TTL, Argon2 params, PQC algorithms
- **Audit**: audit_log_retention_days

## Features
- **Public/Secret Separation**: is_public controls client exposure
- **PQC Encryption**: Sensitive values encrypted with ML-KEM-768 + AES-256-GCM
- **Type Validation**: string, number, boolean, json, secret
- **Environment Isolation**: Config per environment
- **Hot Reload Ready**: Settings can be updated at runtime

## API Endpoints
| Method | Endpoint | Access | Description |
|--------|----------|--------|-------------|
| GET | /settings/public | Public | Public settings |
| GET | /settings | Admin | All settings |
| PUT | /settings | Admin | Bulk update |
| GET | /settings/:key | Admin | Get setting |
| PUT | /settings/:key | Admin | Update setting |
| DELETE | /settings/:key | Admin | Delete setting |
| GET | /settings/owner | Owner | Owner settings |
| PUT | /settings/owner | Owner | Update owner settings |

## Next Task
Task 18: Testing & Validation — Unit, integration, security tests