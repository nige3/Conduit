-- Initial migration for Conduit (mirrors init-db.sql)
CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE tenants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    domain TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID REFERENCES tenants(id) ON DELETE CASCADE,
    email TEXT NOT NULL,
    display_name TEXT,
    oidc_sub TEXT NOT NULL,
    oidc_issuer TEXT NOT NULL,
    mfa_enabled BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    last_login TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    UNIQUE (tenant_id, email),
    UNIQUE (tenant_id, oidc_sub, oidc_issuer)
);

CREATE TABLE devices (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID REFERENCES tenants(id) ON DELETE CASCADE,
    device_name TEXT NOT NULL,
    device_id TEXT NOT NULL,
    os_type TEXT NOT NULL DEFAULT 'linux',
    os_version TEXT,
    wireguard_public_key TEXT NOT NULL,
    enrolled_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    last_health_check TIMESTAMPTZ,
    health_status TEXT NOT NULL DEFAULT 'unknown',
    revoked_at TIMESTAMPTZ,
    UNIQUE (tenant_id, device_id),
    UNIQUE (tenant_id, wireguard_public_key)
);

CREATE TABLE resources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID REFERENCES tenants(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    address TEXT NOT NULL,
    port INTEGER NOT NULL,
    protocol TEXT NOT NULL DEFAULT 'tcp',
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (tenant_id, name)
);

CREATE TABLE policies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID REFERENCES tenants(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    version INTEGER NOT NULL DEFAULT 1,
    language TEXT NOT NULL DEFAULT 'custom_dsl',
    policy_text TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    is_active BOOLEAN DEFAULT TRUE
);

CREATE TABLE connectors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID REFERENCES tenants(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    connector_id TEXT NOT NULL,
    network_name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'healthy',
    last_seen TIMESTAMPTZ,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (tenant_id, connector_id)
);

CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID REFERENCES tenants(id) ON DELETE CASCADE,
    event_type TEXT NOT NULL,
    actor_id UUID,
    target_id UUID,
    resource_id UUID,
    decision TEXT NOT NULL,
    details JSONB,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    previous_hash TEXT,
    entry_hash TEXT NOT NULL
);

CREATE FUNCTION audit_log_hash_trigger() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    NEW.previous_hash := (SELECT entry_hash FROM audit_logs WHERE id = NEW.id ORDER BY created_at DESC LIMIT 1);
    NEW.entry_hash := encode(digest(concat_ws('|', NEW.tenant_id, NEW.event_type, NEW.actor_id, NEW.target_id, NEW.resource_id, NEW.decision, NEW.details::text, NEW.created_at, NEW.previous_hash), 'sha256'), 'hex');
    RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS audit_log_hash_chain ON audit_logs;
CREATE TRIGGER audit_log_hash_chain
BEFORE INSERT ON audit_logs
FOR EACH ROW EXECUTE FUNCTION audit_log_hash_trigger();
