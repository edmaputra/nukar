-- Organizations table: every business table carries organization_id (ADR 0003).
-- RLS enforces isolation fail-closed at the DB engine level.
CREATE TABLE organizations (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'IDR',
    timezone TEXT NOT NULL DEFAULT 'Asia/Jakarta',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Enable Row-Level Security.
ALTER TABLE organizations ENABLE ROW LEVEL SECURITY;

-- Fail-closed policy: rows are visible only when the session's organization context
-- matches the row's organization_id. No context → no rows.
CREATE POLICY organization_isolation ON organizations
    USING (id = current_setting('app.current_organization_id', true)::UUID);

-- Grant usage to the application role (created by docker-compose / migrations).
-- The application sets app.current_organization_id per transaction (Axum middleware).
