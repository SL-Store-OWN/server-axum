-- Security Tables Migration
-- Creates audit_logs, rate_limit_buckets, login_attempts tables

-- Audit Logs table
CREATE TABLE audit_logs (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id             UUID REFERENCES users(id),
    session_id          UUID,
    event_type          VARCHAR(50) NOT NULL,
    event_category      VARCHAR(30) NOT NULL,
    severity            VARCHAR(20) NOT NULL DEFAULT 'info',
    ip_address          INET,
    user_agent          TEXT,
    resource_type       VARCHAR(50),
    resource_id         UUID,
    old_values          JSONB,
    new_values          JSONB,
    metadata            JSONB NOT NULL DEFAULT '{}',
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_logs_user_time ON audit_logs(user_id, created_at DESC);
CREATE INDEX idx_audit_logs_type_time ON audit_logs(event_type, created_at DESC);
CREATE INDEX idx_audit_logs_severity ON audit_logs(severity) WHERE severity IN ('error', 'critical');
CREATE INDEX idx_audit_logs_category_time ON audit_logs(event_category, created_at DESC);

COMMENT ON TABLE audit_logs IS 'Immutable audit trail for security events. Never deleted. PQC-encrypted sensitive fields.';

-- Rate Limit Buckets table
CREATE TABLE rate_limit_buckets (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    identifier          VARCHAR(200) NOT NULL,
    bucket_type         VARCHAR(30) NOT NULL,
    requests_count      INTEGER NOT NULL DEFAULT 0,
    window_start        TIMESTAMPTZ NOT NULL,
    window_duration     INTERVAL NOT NULL,
    blocked_until       TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(identifier, bucket_type)
);

CREATE INDEX idx_rate_limit_buckets_type_time ON rate_limit_buckets(bucket_type, window_start);
CREATE INDEX idx_rate_limit_buckets_blocked ON rate_limit_buckets(blocked_until) WHERE blocked_until IS NOT NULL;

COMMENT ON TABLE rate_limit_buckets IS 'Rate limiting state. Primary store is Redis; this table persists for analytics/recovery.';

-- Login Attempts table
CREATE TABLE login_attempts (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    identifier          VARCHAR(200) NOT NULL,
    identifier_type     VARCHAR(20) NOT NULL,
    success             BOOLEAN NOT NULL,
    ip_address          INET,
    user_agent          TEXT,
    failure_reason      VARCHAR(100),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_login_attempts_identifier_time ON login_attempts(identifier, created_at DESC);
CREATE INDEX idx_login_attempts_ip_time ON login_attempts(ip_address, created_at DESC);
CREATE INDEX idx_login_attempts_success_time ON login_attempts(success, created_at DESC);

COMMENT ON TABLE login_attempts IS 'Tracks all login attempts for brute-force detection and alerting.';

-- Trigger for updated_at
CREATE TRIGGER update_rate_limit_buckets_updated_at BEFORE UPDATE ON rate_limit_buckets FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();