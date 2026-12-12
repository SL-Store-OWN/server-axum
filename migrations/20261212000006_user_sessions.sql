-- User Sessions Migration
-- Creates user_sessions table for device tracking and session management

CREATE TABLE user_sessions (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id                 UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    device_fingerprint      VARCHAR(64) NOT NULL,
    ip_address              INET,
    user_agent              TEXT,
    access_token_jti        VARCHAR(64) NOT NULL UNIQUE,
    refresh_token_jti       VARCHAR(64) NOT NULL UNIQUE,
    expires_at              TIMESTAMPTZ NOT NULL,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_used_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_at              TIMESTAMPTZ
);

CREATE INDEX idx_user_sessions_user_id ON user_sessions(user_id) WHERE revoked_at IS NULL;
CREATE INDEX idx_user_sessions_refresh_jti ON user_sessions(refresh_token_jti) WHERE revoked_at IS NULL;
CREATE INDEX idx_user_sessions_access_jti ON user_sessions(access_token_jti) WHERE revoked_at IS NULL;
CREATE INDEX idx_user_sessions_expires_at ON user_sessions(expires_at);

COMMENT ON TABLE user_sessions IS 'Active user sessions for device tracking and concurrent session limits.';

-- Trigger for updated_at (not needed for sessions as we only update last_used_at)