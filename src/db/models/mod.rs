//! Database models (SQLx compile-time checked)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// User role enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
pub enum UserRole {
    Owner,
    Admin,
    Staff,
    Member,
}

/// User status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_status", rename_all = "lowercase")]
pub enum UserStatus {
    Active,
    Suspended,
    Banned,
}

/// Item status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "item_status", rename_all = "lowercase")]
pub enum ItemStatus {
    Draft,
    Published,
    Archived,
    OutOfStock,
}

/// Item visibility enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "item_visibility", rename_all = "lowercase")]
pub enum ItemVisibility {
    Public,
    Unlisted,
    Private,
}

/// Order status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "order_status", rename_all = "lowercase")]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Processing,
    Shipped,
    Delivered,
    Cancelled,
    Refunded,
}

/// Session status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "session_status", rename_all = "lowercase")]
pub enum SessionStatus {
    Active,
    Archived,
    Deleted,
}

/// Message role enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "message_role", rename_all = "lowercase")]
pub enum MessageRole {
    User,
    Assistant,
    Tool,
    System,
}

/// Message status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "message_status", rename_all = "lowercase")]
pub enum MessageStatus {
    Streaming,
    Completed,
    Failed,
    Cancelled,
}

/// User model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub email_verified: bool,
    pub password_hash: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub role: UserRole,
    pub status: UserStatus,
    pub last_login_at: Option<DateTime<Utc>>,
    pub login_attempts: i16,
    pub locked_until: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Item model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Item {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub short_description: Option<String>,
    pub price_cents: i64,
    pub currency: String,
    pub stock_quantity: i32,
    pub low_stock_threshold: i32,
    pub status: ItemStatus,
    pub visibility: ItemVisibility,
    pub featured: bool,
    pub sort_order: i32,
    pub metadata: serde_json::Value,
    pub published_at: Option<DateTime<Utc>>,
    pub created_by: Uuid,
    pub updated_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Item image model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ItemImage {
    pub id: Uuid,
    pub item_id: Uuid,
    pub url: String,
    pub alt_text: Option<String>,
    pub sort_order: i32,
    pub is_primary: bool,
    pub created_at: DateTime<Utc>,
}

/// Order model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Order {
    pub id: Uuid,
    pub order_number: String,
    pub user_id: Uuid,
    pub status: OrderStatus,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub shipping_cents: i64,
    pub total_cents: i64,
    pub currency: String,
    pub shipping_address: serde_json::Value,
    pub billing_address: serde_json::Value,
    pub notes: Option<String>,
    pub placed_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub shipped_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub cancel_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Order item model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OrderItem {
    pub id: Uuid,
    pub order_id: Uuid,
    pub item_id: Uuid,
    pub item_sku: String,
    pub item_name: String,
    pub unit_price_cents: i64,
    pub quantity: i32,
    pub total_cents: i64,
    pub created_at: DateTime<Utc>,
}

/// AI Provider model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AiProvider {
    pub id: Uuid,
    pub name: String,
    pub display_name: String,
    pub base_url: String,
    pub api_protocol: String,
    pub auth_header: String,
    pub auth_scheme: String,
    pub required_headers: serde_json::Value,
    pub is_default: bool,
    pub is_enabled: bool,
    pub priority: i32,
    pub rate_limit_rpm: Option<i32>,
    pub rate_limit_tpm: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// AI API Key model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AiApiKey {
    pub id: Uuid,
    pub provider_id: Uuid,
    pub key_hash: String,
    pub key_prefix: String,
    pub key_suffix: String,
    pub label: Option<String>,
    pub is_active: bool,
    pub is_healthy: bool,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub error_count: i16,
    pub total_requests: i64,
    pub total_tokens: i64,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// AI Model model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AiModel {
    pub id: Uuid,
    pub provider_id: Uuid,
    pub model_id: String,
    pub display_name: String,
    pub context_window: i32,
    pub max_output: i32,
    pub supports_tools: bool,
    pub supports_vision: bool,
    pub supports_streaming: bool,
    pub input_price_per_1k: Option<rust_decimal::Decimal>,
    pub output_price_per_1k: Option<rust_decimal::Decimal>,
    pub is_enabled: bool,
    pub is_default: bool,
    pub capabilities: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Agent Session model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AgentSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub title: Option<String>,
    pub model_id: Option<Uuid>,
    pub provider_id: Option<Uuid>,
    pub system_prompt: Option<String>,
    pub temperature: rust_decimal::Decimal,
    pub max_tokens: Option<i32>,
    pub tool_choice: String,
    pub metadata: serde_json::Value,
    pub status: SessionStatus,
    pub message_count: i32,
    pub total_tokens: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

/// Agent Message model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AgentMessage {
    pub id: Uuid,
    pub session_id: Uuid,
    pub role: MessageRole,
    pub content: Option<String>,
    pub tool_calls: Option<serde_json::Value>,
    pub tool_call_id: Option<String>,
    pub tool_name: Option<String>,
    pub token_count: i32,
    pub model_id: Option<Uuid>,
    pub provider_id: Option<Uuid>,
    pub latency_ms: Option<i32>,
    pub status: MessageStatus,
    pub error: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// Agent Tool model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AgentTool {
    pub id: Uuid,
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub parameters: serde_json::Value,
    pub required_roles: Vec<UserRole>,
    pub is_enabled: bool,
    pub category: Option<String>,
    pub rate_limit_rpm: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Audit Log model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub event_type: String,
    pub event_category: String,
    pub severity: String,
    pub ip_address: Option<std::net::IpAddr>,
    pub user_agent: Option<String>,
    pub resource_type: Option<String>,
    pub resource_id: Option<Uuid>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// Rate Limit Bucket model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RateLimitBucket {
    pub id: Uuid,
    pub identifier: String,
    pub bucket_type: String,
    pub requests_count: i32,
    pub window_start: DateTime<Utc>,
    pub window_duration: sqlx::postgres::PgInterval,
    pub blocked_until: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Login Attempt model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LoginAttempt {
    pub id: Uuid,
    pub identifier: String,
    pub identifier_type: String,
    pub success: bool,
    pub ip_address: Option<std::net::IpAddr>,
    pub user_agent: Option<String>,
    pub failure_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Platform Setting model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PlatformSetting {
    pub id: Uuid,
    pub key: String,
    pub value: serde_json::Value,
    pub value_type: String,
    pub description: Option<String>,
    pub is_public: bool,
    pub is_sensitive: bool,
    pub category: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub updated_by: Option<Uuid>,
}

/// Environment Config model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct EnvConfig {
    pub id: Uuid,
    pub environment: String,
    pub key: String,
    pub value: String,
    pub is_secret: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Pagination params
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationParams {
    pub limit: Option<u32>,
    pub cursor: Option<String>,
    pub direction: Option<String>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            limit: Some(20),
            cursor: None,
            direction: Some("forward".to_string()),
        }
    }
}

/// Paginated response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
    pub prev_cursor: Option<String>,
    pub has_more: bool,
    pub total_count: Option<u64>,
}