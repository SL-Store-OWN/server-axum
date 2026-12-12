//! AGENTS Tool Registry
//!
//! Tool definitions with role-based access control and JSON Schema validation

use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::db::repositories::AgentToolRepository;
use crate::db::models::{AgentTool, UserRole};
use anyhow::Result;
use tracing::{info, warn, debug};

/// Tool definition with schema and handler
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub parameters: Value, // JSON Schema
    pub required_roles: Vec<UserRole>,
    pub is_enabled: bool,
    pub category: Option<String>,
    pub rate_limit_rpm: Option<u32>,
}

/// Tool call from model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

/// Tool call result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub tool_call_id: String,
    pub name: String,
    pub result: Value,
    pub error: Option<String>,
}

/// Tool handler trait
#[async_trait::async_trait]
pub trait ToolHandler: Send + Sync {
    async fn execute(&self, arguments: Value, context: &ToolContext) -> Result<Value>;
}

/// Tool execution context
#[derive(Debug, Clone)]
pub struct ToolContext {
    pub user_id: Uuid,
    pub session_id: Uuid,
    pub user_role: crate::db::models::UserRole,
    pub session_data: std::collections::HashMap<String, serde_json::Value>,
}

/// Tool registry with role-based access control
pub struct ToolRegistry {
    tools: HashMap<String, ToolDefinition>,
    handlers: HashMap<String, Arc<dyn ToolHandler>>,
    role_permissions: HashMap<UserRole, Vec<String>>,
    repo: AgentToolRepository,
}

impl ToolRegistry {
    /// Create new tool registry
    pub fn new(repo: AgentToolRepository) -> Self {
        let mut registry = Self {
            tools: HashMap::new(),
            handlers: HashMap::new(),
            role_permissions: HashMap::new(),
            repo,
        };

        // Initialize default role permissions
        registry.init_role_permissions();

        registry
    }

    /// Initialize default role permissions
    fn init_role_permissions(&mut self) {
        // Member (customer) tools
        self.role_permissions.insert(
            crate::db::models::UserRole::Member,
            vec![
                "search_items".to_string(),
                "get_item_detail".to_string(),
                "create_order".to_string(),
                "get_my_orders".to_string(),
                "get_my_profile".to_string(),
                "update_my_profile".to_string(),
            ],
        );

        // Staff tools (includes member tools)
        self.role_permissions.insert(
            crate::db::models::UserRole::Staff,
            vec![
                "search_items".to_string(),
                "get_item_detail".to_string(),
                "create_order".to_string(),
                "get_my_orders".to_string(),
                "get_my_profile".to_string(),
                "update_my_profile".to_string(),
                "view_orders".to_string(),
                "update_order_status".to_string(),
                "manage_items".to_string(),
            ],
        );

        // Admin tools (includes staff tools)
        self.role_permissions.insert(
            crate::db::models::UserRole::Admin,
            vec![
                "search_items".to_string(),
                "get_item_detail".to_string(),
                "create_order".to_string(),
                "get_my_orders".to_string(),
                "get_my_profile".to_string(),
                "update_my_profile".to_string(),
                "view_orders".to_string(),
                "update_order_status".to_string(),
                "manage_items".to_string(),
                "manage_users".to_string(),
                "view_analytics".to_string(),
                "manage_ai_keys".to_string(),
                "platform_settings".to_string(),
            ],
        );

        // Owner tools (includes all)
        self.role_permissions.insert(
            crate::db::models::UserRole::Owner,
            vec![
                "search_items".to_string(),
                "get_item_detail".to_string(),
                "create_order".to_string(),
                "get_my_orders".to_string(),
                "get_my_profile".to_string(),
                "update_my_profile".to_string(),
                "view_orders".to_string(),
                "update_order_status".to_string(),
                "manage_items".to_string(),
                "manage_users".to_string(),
                "view_analytics".to_string(),
                "manage_ai_keys".to_string(),
                "platform_settings".to_string(),
                "delete_platform".to_string(),
                "manage_admins".to_string(),
            ],
        );
    }

    /// Load tools from database
    pub async fn load_tools(&mut self) -> Result<()> {
        let tools = self.repo.get_all().await?;

        for tool in tools {
            self.tools.insert(tool.name.clone(), tool);
        }

        info!("Loaded {} tools from database", self.tools.len());
        Ok(())
    }

    /// Register a tool with handler
    pub fn register_tool(&mut self, definition: ToolDefinition, handler: Arc<dyn ToolHandler>) {
        self.tools.insert(definition.name.clone(), definition);
        self.handlers.insert(definition.name.clone(), handler);
    }

    /// Get tool definition by name
    pub fn get_tool(&self, name: &str) -> Option<&ToolDefinition> {
        self.tools.get(name)
    }

    /// Get all tools available for a role
    pub fn get_tools_for_role(&self, role: crate::db::models::UserRole) -> Vec<&ToolDefinition> {
        let allowed_names = self.role_permissions.get(&role).cloned().unwrap_or_default();

        self.tools
            .values()
            .filter(|tool| tool.is_enabled && allowed_names.contains(&tool.name))
            .collect()
    }

    /// Get tool definitions as OpenAI function calling format for a role
    pub fn get_function_schemas_for_role(&self, role: crate::db::models::UserRole) -> Vec<Value> {
        self.get_tools_for_role(role)
            .iter()
            .map(|tool| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": tool.name,
                        "description": tool.description,
                        "parameters": tool.parameters
                    }
                })
            })
            .collect()
    }

    /// Execute a tool call
    pub async fn execute_tool(
        &self,
        tool_call: &ToolCall,
        context: &ToolContext,
    ) -> Result<ToolResult> {
        let tool_def = self.tools.get(&tool_call.name)
            .ok_or_else(|| anyhow::anyhow!("Tool not found: {}", tool_call.name))?;

        // Check if tool is enabled
        if !tool_def.is_enabled {
            return Ok(ToolResult {
                tool_call_id: tool_call.id.clone(),
                name: tool_call.name.clone(),
                result: Value::Null,
                error: Some("Tool is disabled".to_string()),
            });
        }

        // Check role permission
        if !self.role_permissions
            .get(&context.user_role)
            .map(|names| names.contains(&tool_call.name))
            .unwrap_or(false)
        {
            return Ok(ToolResult {
                tool_call_id: tool_call.id.clone(),
                name: tool_call.name.clone(),
                result: Value::Null,
                error: Some("Insufficient permissions for this tool".to_string()),
            });
        }

        // Validate arguments against schema
        if let Err(e) = self.validate_arguments(&tool_def.parameters, &tool_call.arguments) {
            return Ok(ToolResult {
                tool_call_id: tool_call.id.clone(),
                name: tool_call.name.clone(),
                result: Value::Null,
                error: Some(format!("Invalid arguments: {}", e)),
            });
        }

        // Get handler
        let handler = self.handlers.get(&tool_call.name)
            .ok_or_else(|| anyhow::anyhow!("No handler for tool: {}", tool_call.name))?;

        // Execute tool
        let result = handler.execute(tool_call.arguments.clone(), context).await?;

        Ok(ToolResult {
            tool_call_id: tool_call.id.clone(),
            name: tool_call.name.clone(),
            result,
            error: None,
        })
    }

    /// Validate arguments against JSON Schema
    fn validate_arguments(&self, schema: &Value, arguments: &Value) -> Result<()> {
        // Simplified validation - in production use jsonschema crate
        if let Some(obj) = arguments.as_object() {
            if let Some(required) = schema.get("required").and_then(|r| r.as_array()) {
                for field in required {
                    if let Some(field_name) = field.as_str() {
                        if !obj.contains_key(field_name) {
                            return Err(anyhow::anyhow!("Missing required field: {}", field_name));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Get all tools (admin)
    pub fn get_all_tools(&self) -> Vec<&ToolDefinition> {
        self.tools.values().collect()
    }
}

/// Default tool handlers for built-in tools
pub mod default_handlers {
    use super::*;
    use crate::db::repositories::{ItemRepository, OrderRepository, UserRepository};
    use crate::db::models::{Item, Order, UserRole};
    use anyhow::Result;
    use uuid::Uuid;
    use serde_json::json;

    /// Search items tool handler
    pub struct SearchItemsHandler {
        pub item_repo: ItemRepository,
    }

    #[async_trait::async_trait]
    impl ToolHandler for SearchItemsHandler {
        async fn execute(&self, arguments: Value, _context: &ToolContext) -> Result<Value> {
            let query = arguments.get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("");

            let limit = arguments.get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(10) as u32;

            let params = crate::db::models::PaginationParams {
                limit: Some(limit),
                cursor: None,
                direction: None,
            };

            let response = self.item_repo.search(query, params).await?;

            Ok(json!({
                "items": response.items,
                "has_more": response.has_more,
                "next_cursor": response.next_cursor,
            }))
        }
    }

    /// Get item detail tool handler
    pub struct GetItemDetailHandler {
        pub item_repo: ItemRepository,
    }

    #[async_trait::async_trait]
    impl ToolHandler for GetItemDetailHandler {
        async fn execute(&self, arguments: Value, _context: &ToolContext) -> Result<Value> {
            let item_id = arguments.get("item_id")
                .and_then(|v| v.as_str())
                .and_then(|s| Uuid::parse_str(s).ok());

            let slug = arguments.get("slug")
                .and_then(|v| v.as_str());

            let item = if let Some(id) = item_id {
                self.item_repo.get_by_id(id).await?
            } else if let Some(slug) = slug {
                self.item_repo.get_by_slug(slug).await?
            } else {
                return Err(anyhow::anyhow!("Either item_id or slug required"));
            };

            let item = item.ok_or_else(|| anyhow::anyhow!("Item not found"))?;
            let images = self.item_repo.get_images(item.id).await?;

            Ok(json!({
                "item": item,
                "images": images,
            }))
        }
    }

    /// Create order tool handler
    pub struct CreateOrderHandler {
        pub order_repo: OrderRepository,
        pub item_repo: ItemRepository,
    }

    #[async_trait::async_trait]
    impl ToolHandler for CreateOrderHandler {
        async fn execute(&self, arguments: Value, context: &ToolContext) -> Result<Value> {
            let items = arguments.get("items")
                .and_then(|v| v.as_array())
                .ok_or_else(|| anyhow::anyhow!("Items array required"))?;

            let shipping_address = arguments.get("shipping_address")
                .ok_or_else(|| anyhow::anyhow!("Shipping address required"))?;

            let billing_address = arguments.get("billing_address")
                .ok_or_else(|| anyhow::anyhow!("Billing address required"))?;

            let notes = arguments.get("notes")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            // Validate items and calculate totals
            let mut order_items = Vec::new();
            let mut subtotal_cents = 0i64;

            for item_arg in items {
                let item_id = item_arg.get("item_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .ok_or_else(|| anyhow::anyhow!("Invalid item_id"))?;

                let quantity = item_arg.get("quantity")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(1) as i32;

                if quantity <= 0 {
                    return Err(anyhow::anyhow!("Quantity must be positive"));
                }

                let item = self.item_repo.get_by_id(item_id).await?
                    .ok_or_else(|| anyhow::anyhow!("Item not found"))?;

                if item.status != crate::db::models::ItemStatus::Published {
                    return Err(anyhow::anyhow!("Item not available for purchase"));
                }

                if item.stock_quantity < quantity {
                    return Err(anyhow::anyhow!("Insufficient stock"));
                }

                let total_cents = item.price_cents * quantity as i64;
                subtotal_cents += total_cents;

                order_items.push(crate::db::models::OrderItem {
                    id: Uuid::new_v4(),
                    order_id: Uuid::new_v4(), // Will be set after order creation
                    item_id: item.id,
                    item_sku: item.sku.clone(),
                    item_name: item.name.clone(),
                    unit_price_cents: item.price_cents,
                    quantity,
                    total_cents,
                    created_at: chrono::Utc::now(),
                });
            }

            let tax_cents = (subtotal_cents as f64 * 0.1) as i64;
            let shipping_cents = if subtotal_cents > 10000 { 0 } else { 500 };
            let total_cents = subtotal_cents + tax_cents + shipping_cents;

            let order_number = format!("ORD-{}-{:04X}", chrono::Utc::now().format("%Y%m%d"), rand::random::<u16>());

            let order = crate::db::models::Order {
                id: Uuid::new_v4(),
                order_number: order_number.clone(),
                user_id: context.user_id,
                status: crate::db::models::OrderStatus::Pending,
                subtotal_cents,
                tax_cents,
                shipping_cents,
                total_cents,
                currency: "USD".to_string(),
                shipping_address: shipping_address.clone(),
                billing_address: billing_address.clone(),
                notes,
                placed_at: chrono::Utc::now(),
                confirmed_at: None,
                shipped_at: None,
                delivered_at: None,
                cancelled_at: None,
                cancel_reason: None,
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };

            // Set order_id on items
            for item in &mut order_items {
                item.order_id = order.id;
            }

            let order = self.order_repo.create(&order, &order_items).await?;

            Ok(json!({
                "order": order,
                "items": order_items,
            }))
        }
    }

    /// Get my orders tool handler
    pub struct GetMyOrdersHandler {
        pub order_repo: OrderRepository,
    }

    #[async_trait::async_trait]
    impl ToolHandler for GetMyOrdersHandler {
        async fn execute(&self, arguments: Value, context: &ToolContext) -> Result<Value> {
            let params = crate::db::models::PaginationParams {
                limit: arguments.get("limit").and_then(|v| v.as_u64()).map(|v| v as u32),
                cursor: arguments.get("cursor").and_then(|v| v.as_str()).map(|s| s.to_string()),
                direction: None,
            };

            let response = self.order_repo.list_for_user(context.user_id, params).await?;

            Ok(json!({
                "orders": response.items,
                "has_more": response.has_more,
                "next_cursor": response.next_cursor,
            }))
        }
    }

    /// Get my profile tool handler
    pub struct GetMyProfileHandler {
        pub user_repo: UserRepository,
    }

    #[async_trait::async_trait]
    impl ToolHandler for GetMyProfileHandler {
        async fn execute(&self, _arguments: Value, context: &ToolContext) -> Result<Value> {
            let user = self.user_repo.get_by_id(context.user_id).await?
                .ok_or_else(|| anyhow::anyhow!("User not found"))?;

            Ok(json!({
                "id": user.id,
                "email": user.email,
                "display_name": user.display_name,
                "avatar_url": user.avatar_url,
                "role": user.role.to_string(),
                "email_verified": user.email_verified,
                "created_at": user.created_at,
            }))
        }
    }

    /// Update my profile tool handler
    pub struct UpdateMyProfileHandler {
        pub user_repo: UserRepository,
    }

    #[async_trait::async_trait]
    impl ToolHandler for UpdateMyProfileHandler {
        async fn execute(&self, arguments: Value, context: &ToolContext) -> Result<Value> {
            let mut user = self.user_repo.get_by_id(context.user_id).await?
                .ok_or_else(|| anyhow::anyhow!("User not found"))?;

            if let Some(display_name) = arguments.get("display_name").and_then(|v| v.as_str()) {
                user.display_name = display_name.to_string();
            }
            if let Some(avatar_url) = arguments.get("avatar_url").and_then(|v| v.as_str()) {
                user.avatar_url = Some(avatar_url.to_string());
            }
            if let Some(password) = arguments.get("password").and_then(|v| v.as_str()) {
                user.password_hash = crate::auth::password::hash_password(password, 65536, 3, 4)?;
            }

            user.updated_at = chrono::Utc::now();
            let user = self.user_repo.update(&user).await?;

            Ok(json!({
                "id": user.id,
                "email": user.email,
                "display_name": user.display_name,
                "avatar_url": user.avatar_url,
                "role": user.role.to_string(),
                "email_verified": user.email_verified,
            }))
        }
    }
}