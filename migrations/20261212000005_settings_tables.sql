-- Settings Tables Migration
-- Creates platform_settings, env_config tables

-- Platform Settings table
CREATE TABLE platform_settings (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    key                 VARCHAR(100) NOT NULL UNIQUE,
    value               JSONB NOT NULL,
    value_type          VARCHAR(30) NOT NULL,
    description         TEXT,
    is_public           BOOLEAN NOT NULL DEFAULT FALSE,
    is_sensitive        BOOLEAN NOT NULL DEFAULT FALSE,
    category            VARCHAR(50) NOT NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by          UUID REFERENCES users(id)
);

CREATE INDEX idx_platform_settings_category ON platform_settings(category);
CREATE INDEX idx_platform_settings_public ON platform_settings(is_public) WHERE is_public;

COMMENT ON TABLE platform_settings IS 'Platform configuration. is_public=true values sent to client. Secrets PQC-encrypted.';
COMMENT ON COLUMN platform_settings.value_type IS 'string, number, boolean, json, secret (PQC-encrypted)';
COMMENT ON COLUMN platform_settings.is_sensitive IS 'If true, value encrypted with ML-KEM-768 at rest.';

-- Environment Config table
CREATE TABLE env_config (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    environment         VARCHAR(30) NOT NULL,
    key                 VARCHAR(100) NOT NULL,
    value               TEXT NOT NULL,
    is_secret           BOOLEAN NOT NULL DEFAULT FALSE,
    description         TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(environment, key)
);

CREATE INDEX idx_env_config_env ON env_config(environment);

COMMENT ON TABLE env_config IS 'Environment-specific config. Secrets encrypted with PQC. Not exposed to client.';

-- Insert default platform settings
INSERT INTO platform_settings (key, value, value_type, description, is_public, is_sensitive, category) VALUES
('site_name', '"SL-Store-OWN"', 'string', 'Platform display name', TRUE, FALSE, 'general'),
('site_description', '"Store platform allowing only the platform owner to publish their own goods"', 'string', 'Platform description', TRUE, FALSE, 'general'),
('currency', '"USD"', 'string', 'Default currency (ISO 4217)', TRUE, FALSE, 'payments'),
('maintenance_mode', 'false', 'boolean', 'Enable maintenance mode', TRUE, FALSE, 'general'),
('max_items_per_page', '20', 'number', 'Maximum items per page in explore', TRUE, FALSE, 'general'),
('default_page_size', '10', 'number', 'Default page size for pagination', TRUE, FALSE, 'general'),
('enable_agents_chat', 'true', 'boolean', 'Enable AGENTS chat feature', TRUE, FALSE, 'ai'),
('default_ai_provider', '"openrouter"', 'string', 'Default AI provider', FALSE, FALSE, 'ai'),
('default_ai_model', '"openrouter/anthropic/claude-3.5-sonnet"', 'string', 'Default AI model (platform/model format)', FALSE, FALSE, 'ai'),
('ai_temperature', '0.7', 'number', 'Default AI temperature', FALSE, FALSE, 'ai'),
('ai_max_tokens', '4096', 'number', 'Default AI max tokens', FALSE, FALSE, 'ai'),
('rate_limit_login_rpm', '10', 'number', 'Login rate limit (requests per minute)', FALSE, FALSE, 'security'),
('rate_limit_api_rpm', '60', 'number', 'API rate limit (requests per minute)', FALSE, FALSE, 'security'),
('rate_limit_chat_rpm', '30', 'number', 'Chat rate limit (requests per minute)', FALSE, FALSE, 'security'),
('rate_limit_tool_rpm', '10', 'number', 'Tool call rate limit (requests per minute)', FALSE, FALSE, 'security'),
('session_max_concurrent', '5', 'number', 'Max concurrent sessions per user', FALSE, FALSE, 'security'),
('jwt_access_ttl', '900', 'number', 'JWT access token TTL (seconds)', FALSE, FALSE, 'security'),
('jwt_refresh_ttl', '604800', 'number', 'JWT refresh token TTL (seconds)', FALSE, FALSE, 'security'),
('argon2_memory', '65536', 'number', 'Argon2 memory cost (KB)', FALSE, FALSE, 'security'),
('argon2_iterations', '3', 'number', 'Argon2 iterations', FALSE, FALSE, 'security'),
('argon2_parallelism', '4', 'number', 'Argon2 parallelism', FALSE, FALSE, 'security'),
('pqc_kem_algorithm', '"ML-KEM-768"', 'string', 'PQC KEM algorithm', FALSE, FALSE, 'security'),
('pqc_sig_algorithm', '"ML-DSA-65"', 'string', 'PQC signature algorithm', FALSE, FALSE, 'security'),
('audit_log_retention_days', '2555', 'number', 'Audit log retention (days)', FALSE, FALSE, 'security');

-- Trigger for updated_at
CREATE TRIGGER update_platform_settings_updated_at BEFORE UPDATE ON platform_settings FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_env_config_updated_at BEFORE UPDATE ON env_config FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();