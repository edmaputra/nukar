-- Organizations table: every business table carries organization_id (ADR 0003).
-- RLS enforces isolation fail-closed at the DB engine level.
CREATE TABLE organizations (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    name TEXT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'IDR',
    timezone TEXT NOT NULL DEFAULT 'Asia/Jakarta',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Enable Row-Level Security and force it even for the table owner, so the
-- application connection cannot bypass isolation (ADR 0003).
ALTER TABLE organizations ENABLE ROW LEVEL SECURITY;
ALTER TABLE organizations FORCE ROW LEVEL SECURITY;

-- Fail-closed policy: rows are visible only when the session's organization context
-- matches the row's organization_id. No context → no rows.
CREATE POLICY organization_isolation ON organizations
    USING (organization_id = current_setting('app.current_organization_id', true)::UUID);

-- Dedicated non-owner application role; the app connects as this role, not as the
-- table owner, so RLS is enforced on application traffic.
CREATE ROLE nukar_app NOLOGIN;
GRANT CONNECT ON DATABASE nukar TO nukar_app;
GRANT USAGE ON SCHEMA public TO nukar_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON organizations TO nukar_app;

