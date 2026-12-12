---
name: Admin/Owner APIs
description: Admin and owner-only API endpoints for platform management
date: 2026-12-12
branch: feat/admin-owner-apis
---

# 2026-12-12 — Admin/Owner APIs

## Overview
Implemented admin and owner-only API endpoints for platform management.

## Components Implemented

### 1. Admin API (`src/api/v1/admin.rs`)
- **Dashboard**: Platform stats (users, orders, revenue, AI usage)
- **User Management**: List, get, update, suspend, ban users
- **Order Management**: List all, get, update status
- **Item Management**: List all, create, update, archive (admin access)
- **AI Key Management**: List, add, revoke, rotate keys
- **Analytics**: Orders, users, items, AI usage analytics
- **Platform Settings**: Get/update platform settings

### 2. Owner API (`src/api/v1/owner.rs`)
- **Platform Health**: Database, Redis, AI providers health checks
- **Danger Zone**: Delete platform (with confirmation)
- **Admin Management**: List, add, remove admins
- **Owner Settings**: Get/update owner-only settings
- **System Management**: Restart, backup, logs
- **Platform Deletion**: Delete platform with confirmation

## Features
- **Role-based Access**: Admin endpoints require admin role, owner endpoints require owner role
- **Platform Health Monitoring**: Database, Redis, AI providers health
- **AI Key Management**: Full lifecycle management for AI API keys
- **Analytics Dashboard**: Orders, users, items, AI usage metrics
- **Danger Zone Protection**: Confirmation required for destructive actions
- **System Management**: Backup, restart, logs access

## API Endpoints

### Admin Endpoints
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /admin/dashboard | Platform dashboard |
| GET | /admin/users | List users |
| GET | /admin/users/:id | Get user |
| PUT | /admin/users/:id | Update user |
| POST | /admin/users/:id/suspend | Suspend user |
| POST | /admin/users/:id/ban | Ban user |
| GET | /admin/orders | List all orders |
| GET | /admin/orders/:id | Get order |
| PUT | /admin/orders/:id/status | Update order status |
| GET | /admin/items | List all items |
| POST | /admin/items | Create item |
| PUT | /admin/items/:id | Update item |
| POST | /admin/items/:id/archive | Archive item |
| GET | /admin/ai-keys | List AI keys |
| POST | /admin/ai-keys | Add AI key |
| POST | /admin/ai-keys/:id/revoke | Revoke AI key |
| POST | /admin/ai-keys/:id/rotate | Rotate AI key |
| GET | /admin/analytics | Get analytics |
| GET | /admin/settings | Get platform settings |
| PUT | /admin/settings | Update platform settings |

### Owner Endpoints
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /owner/health | Platform health |
| POST | /owner/danger/delete-platform | Delete platform |
| GET | /owner/admins | List admins |
| POST | /owner/admins | Add admin |
| DELETE | /owner/admins/:id | Remove admin |
| GET | /owner/settings | Get owner settings |
| PUT | /owner/settings | Update owner settings |
| POST | /owner/system/restart | Restart system |
| POST | /owner/system/backup | Create backup |
| GET | /owner/system/logs | Get logs |

## Next Task
Task 17: Settings & Config — Platform settings, env config