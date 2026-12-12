-- AI Tables Migration
-- Creates ai_providers, ai_api_keys, ai_models tables

-- AI Providers table
CREATE TABLE ai_providers (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name                VARCHAR(50) NOT NULL UNIQUE,
    display_name        VARCHAR(100) NOT NULL,
    base_url            VARCHAR(500) NOT NULL,
    api_protocol        VARCHAR(30) NOT NULL,
    auth_header         VARCHAR(50) NOT NULL DEFAULT 'Authorization',
    auth_scheme         VARCHAR(20) NOT NULL DEFAULT 'Bearer',
    required_headers    JSONB NOT NULL DEFAULT '{}',
    is_default          BOOLEAN NOT NULL DEFAULT FALSE,
    is_enabled          BOOLEAN NOT NULL DEFAULT TRUE,
    priority            INTEGER NOT NULL DEFAULT 100,
    rate_limit_rpm      INTEGER,
    rate_limit_tpm      INTEGER,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ai_providers_enabled ON ai_providers(is_enabled) WHERE is_enabled;

COMMENT ON TABLE ai_providers IS 'AI provider configurations. One default, multiple enabled for failover.';
COMMENT ON COLUMN ai_providers.priority IS 'Failover priority (lower = tried first)';
COMMENT ON COLUMN ai_providers.required_headers IS 'Provider-specific required headers (e.g., anthropic-version)';

-- AI API Keys table
CREATE TABLE ai_api_keys (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider_id         UUID NOT NULL REFERENCES ai_providers(id) ON DELETE CASCADE,
    key_hash            VARCHAR(255) NOT NULL,
    key_prefix          VARCHAR(20) NOT NULL,
    key_suffix          VARCHAR(10) NOT NULL,
    label               VARCHAR(100),
    is_active           BOOLEAN NOT NULL DEFAULT TRUE,
    is_healthy          BOOLEAN NOT NULL DEFAULT TRUE,
    last_checked_at     TIMESTAMPTZ,
    last_used_at        TIMESTAMPTZ,
    error_count         SMALLINT NOT NULL DEFAULT 0,
    total_requests      BIGINT NOT NULL DEFAULT 0,
    total_tokens        BIGINT NOT NULL DEFAULT 0,
    expires_at          TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ai_keys_provider_active ON ai_api_keys(provider_id, is_active) WHERE is_active;
CREATE INDEX idx_ai_keys_healthy ON ai_api_keys(is_healthy) WHERE is_healthy;

COMMENT ON TABLE ai_api_keys IS 'API keys per provider. Multiple keys per provider for rotation/failover. Keys hashed at rest.';
COMMENT ON COLUMN ai_api_keys.key_hash IS 'Argon2id hash of full API key. Never stored in plaintext.';
COMMENT ON COLUMN ai_api_keys.is_healthy IS 'Set FALSE after consecutive failures; auto-recovery on success';
COMMENT ON COLUMN ai_api_keys.error_count IS 'Consecutive error count. Resets on success. Threshold triggers unhealthy.';

-- AI Models table
CREATE TABLE ai_models (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider_id             UUID NOT NULL REFERENCES ai_providers(id) ON DELETE CASCADE,
    model_id                VARCHAR(200) NOT NULL,
    display_name            VARCHAR(200) NOT NULL,
    context_window          INTEGER NOT NULL,
    max_output              INTEGER NOT NULL,
    supports_tools          BOOLEAN NOT NULL DEFAULT FALSE,
    supports_vision         BOOLEAN NOT NULL DEFAULT FALSE,
    supports_streaming      BOOLEAN NOT NULL DEFAULT TRUE,
    input_price_per_1k      NUMERIC(10,6),
    output_price_per_1k     NUMERIC(10,6),
    is_enabled              BOOLEAN NOT NULL DEFAULT TRUE,
    is_default              BOOLEAN NOT NULL DEFAULT FALSE,
    capabilities            JSONB NOT NULL DEFAULT '{}',
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(provider_id, model_id)
);

CREATE INDEX idx_ai_models_provider_enabled ON ai_models(provider_id, is_enabled) WHERE is_enabled;
CREATE INDEX idx_ai_models_default ON ai_models(is_default) WHERE is_default;

COMMENT ON TABLE ai_models IS 'Model catalog synced from providers. Enables model selection and cost estimation.';
COMMENT ON COLUMN ai_models.capabilities IS 'Feature flags: json_mode, parallel_tools, system_prompt, etc.';

-- Model naming convention constraint
-- All model_id values must follow {platform}/{model} format (lowercase)
ALTER TABLE ai_models
ADD CONSTRAINT chk_model_id_format
CHECK (model_id ~ '^[a-z0-9.-]+/[a-z0-9.:_-]+$');

-- Trigger for updated_at
CREATE TRIGGER update_ai_providers_updated_at BEFORE UPDATE ON ai_providers FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_ai_api_keys_updated_at BEFORE UPDATE ON ai_api_keys FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_ai_models_updated_at BEFORE UPDATE ON ai_models FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();