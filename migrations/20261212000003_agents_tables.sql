-- Agents Tables Migration
-- Creates agent_sessions, agent_messages, agent_tools tables

-- Agent Sessions table
CREATE TABLE agent_sessions (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id             UUID NOT NULL REFERENCES users(id),
    title               VARCHAR(300),
    model_id            UUID REFERENCES ai_models(id),
    provider_id         UUID REFERENCES ai_providers(id),
    system_prompt       TEXT,
    temperature         NUMERIC(3,2) DEFAULT 0.7,
    max_tokens          INTEGER,
    tool_choice         VARCHAR(20) DEFAULT 'auto',
    metadata            JSONB NOT NULL DEFAULT '{}',
    status              session_status NOT NULL DEFAULT 'active',
    message_count       INTEGER NOT NULL DEFAULT 0,
    total_tokens        BIGINT NOT NULL DEFAULT 0,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ended_at            TIMESTAMPTZ
);

CREATE TYPE session_status AS ENUM ('active', 'archived', 'deleted');

CREATE INDEX idx_agent_sessions_user_status ON agent_sessions(user_id, status) WHERE status != 'deleted';
CREATE INDEX idx_agent_sessions_updated_at ON agent_sessions(updated_at DESC);

COMMENT ON TABLE agent_sessions IS 'AGENTS chat sessions. One per conversation thread. User cannot access owner/admin tools.';

-- Agent Messages table
CREATE TABLE agent_messages (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id          UUID NOT NULL REFERENCES agent_sessions(id) ON DELETE CASCADE,
    role                message_role NOT NULL,
    content             TEXT,
    tool_calls          JSONB,
    tool_call_id        VARCHAR(100),
    tool_name           VARCHAR(100),
    token_count         INTEGER NOT NULL DEFAULT 0,
    model_id            UUID REFERENCES ai_models(id),
    provider_id         UUID REFERENCES ai_providers(id),
    latency_ms          INTEGER,
    status              message_status NOT NULL DEFAULT 'completed',
    error               TEXT,
    metadata            JSONB NOT NULL DEFAULT '{}',
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TYPE message_role AS ENUM ('user', 'assistant', 'tool', 'system');
CREATE TYPE message_status AS ENUM ('streaming', 'completed', 'failed', 'cancelled');

CREATE INDEX idx_agent_messages_session ON agent_messages(session_id, created_at);
CREATE INDEX idx_agent_messages_role ON agent_messages(role);

COMMENT ON TABLE agent_messages IS 'Chat messages including tool calls. Tool calls ONLY sent to owner/admin sessions, never to members.';
COMMENT ON COLUMN agent_messages.tool_calls IS 'Array: [{id, type:function, function:{name, arguments}}]. Only for assistant role.';
COMMENT ON COLUMN agent_messages.tool_call_id IS 'Matches tool_calls.id for tool response messages.';

-- Agent Tools table
CREATE TABLE agent_tools (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name                VARCHAR(100) NOT NULL UNIQUE,
    display_name        VARCHAR(100) NOT NULL,
    description         TEXT NOT NULL,
    parameters          JSONB NOT NULL,
    required_roles      user_role[] NOT NULL DEFAULT '{}',
    is_enabled          BOOLEAN NOT NULL DEFAULT TRUE,
    category            VARCHAR(50),
    rate_limit_rpm      INTEGER,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_agent_tools_category ON agent_tools(category);

COMMENT ON TABLE agent_tools IS 'Tool definitions for AGENTS. required_roles controls access (member vs admin/owner).';
COMMENT ON COLUMN agent_tools.required_roles IS 'Array of roles allowed to invoke. Member tools only for customers. Owner tools hidden from members.';

-- Insert default tools
INSERT INTO agent_tools (name, display_name, description, parameters, required_roles, category) VALUES
-- Member tools
('search_items', 'Search Items', 'Search for items in the store catalog',
 '{"type": "object", "properties": {"query": {"type": "string"}, "limit": {"type": "integer", "default": 10}, "category": {"type": "string"}}, "required": ["query"]}',
 '{"member"}', 'catalog'),

('get_item_detail', 'Get Item Detail', 'Get detailed information about a specific item',
 '{"type": "object", "properties": {"item_id": {"type": "string", "format": "uuid"}, "slug": {"type": "string"}}, "oneOf": [{"required": ["item_id"]}, {"required": ["slug"]}]}',
 '{"member"}', 'catalog'),

('create_order', 'Create Order', 'Create a new order for items',
 '{"type": "object", "properties": {"items": {"type": "array", "items": {"type": "object", "properties": {"item_id": {"type": "string", "format": "uuid"}, "quantity": {"type": "integer", "minimum": 1}}, "required": ["item_id", "quantity"]}}, "shipping_address": {"type": "object"}, "billing_address": {"type": "object"}, "notes": {"type": "string"}}, "required": ["items", "shipping_address", "billing_address"]}',
 '{"member"}', 'orders'),

('get_my_orders', 'Get My Orders', 'List orders for the current user',
 '{"type": "object", "properties": {"status": {"type": "string"}, "limit": {"type": "integer", "default": 20}}, "required": []}',
 '{"member"}', 'orders'),

('get_my_profile', 'Get My Profile', 'Get current user profile information',
 '{"type": "object", "properties": {}}',
 '{"member"}', 'user'),

('update_my_profile', 'Update My Profile', 'Update current user profile',
 '{"type": "object", "properties": {"display_name": {"type": "string"}, "avatar_url": {"type": "string"}, "password": {"type": "string"}}, "required": []}',
 '{"member"}', 'user'),

-- Staff tools
('view_orders', 'View Orders', 'View all orders (staff access)',
 '{"type": "object", "properties": {"user_id": {"type": "string", "format": "uuid"}, "status": {"type": "string"}, "limit": {"type": "integer", "default": 50}}, "required": []}',
 '{"staff", "admin", "owner"}', 'orders'),

('update_order_status', 'Update Order Status', 'Update order status (staff access)',
 '{"type": "object", "properties": {"order_id": {"type": "string", "format": "uuid"}, "status": {"type": "string", "enum": ["pending", "confirmed", "processing", "shipped", "delivered", "cancelled", "refunded"]}, "cancel_reason": {"type": "string"}}, "required": ["order_id", "status"]}',
 '{"staff", "admin", "owner"}', 'orders'),

('manage_items', 'Manage Items', 'Create/update items (staff limited access)',
 '{"type": "object", "properties": {"action": {"type": "string", "enum": ["create", "update", "publish", "archive"]}, "item_id": {"type": "string", "format": "uuid"}, "data": {"type": "object"}}, "required": ["action"]}',
 '{"staff", "admin", "owner"}', 'catalog'),

-- Admin tools
('manage_users', 'Manage Users', 'View and manage users (admin access)',
 '{"type": "object", "properties": {"action": {"type": "string", "enum": ["list", "get", "update", "suspend", "ban"]}, "user_id": {"type": "string", "format": "uuid"}, "data": {"type": "object"}}, "required": ["action"]}',
 '{"admin", "owner"}', 'users'),

('view_analytics', 'View Analytics', 'View platform analytics (admin access)',
 '{"type": "object", "properties": {"metric": {"type": "string"}, "period": {"type": "string"}}, "required": ["metric"]}',
 '{"admin", "owner"}', 'analytics'),

('manage_ai_keys', 'Manage AI Keys', 'View and manage AI API keys (admin access)',
 '{"type": "object", "properties": {"action": {"type": "string", "enum": ["list", "add", "revoke", "rotate"]}, "provider_id": {"type": "string", "format": "uuid"}, "key_id": {"type": "string", "format": "uuid"}}, "required": ["action"]}',
 '{"admin", "owner"}', 'ai'),

('platform_settings', 'Platform Settings', 'View and update platform settings (admin access)',
 '{"type": "object", "properties": {"action": {"type": "string", "enum": ["get", "update"]}, "key": {"type": "string"}, "value": {"type": "object"}}, "required": ["action"]}',
 '{"admin", "owner"}', 'settings'),

-- Owner tools
('delete_platform', 'Delete Platform', 'Dangerously delete the entire platform (owner only)',
 '{"type": "object", "properties": {"confirmation": {"type": "string", "const": "DELETE_PLATFORM"}}, "required": ["confirmation"]}',
 '{"owner"}', 'danger'),

('manage_admins', 'Manage Admins', 'Add/remove admin users (owner only)',
 '{"type": "object", "properties": {"action": {"type": "string", "enum": ["add", "remove"]}, "user_id": {"type": "string", "format": "uuid"}}, "required": ["action", "user_id"]}',
 '{"owner"}', 'users');

-- Trigger for updated_at
CREATE TRIGGER update_agent_sessions_updated_at BEFORE UPDATE ON agent_sessions FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_agent_tools_updated_at BEFORE UPDATE ON agent_tools FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();