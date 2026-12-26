-- Platform-wide User identity (not Organization-owned; used only by the auth path
-- before an active Organization is known). Membership links Users to Organizations.
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    is_platform_operator BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Stores: Organization-owned, RLS isolated. Store scopes are assigned through
-- membership_store_scopes; Owner holds the Organization root scope.
CREATE TABLE stores (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    name TEXT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'IDR',
    timezone TEXT NOT NULL DEFAULT 'Asia/Jakarta',
    tax_rate_minor_units BIGINT NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE stores ENABLE ROW LEVEL SECURITY;
ALTER TABLE stores FORCE ROW LEVEL SECURITY;
CREATE POLICY stores_organization_isolation ON stores
    USING (organization_id = current_setting('app.current_organization_id', true)::UUID);

CREATE TABLE memberships (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    user_id UUID NOT NULL REFERENCES users(id),
    role TEXT NOT NULL CHECK (role IN ('owner', 'cashier')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (organization_id, user_id)
);
ALTER TABLE memberships ENABLE ROW LEVEL SECURITY;
ALTER TABLE memberships FORCE ROW LEVEL SECURITY;
CREATE POLICY memberships_organization_isolation ON memberships
    USING (organization_id = current_setting('app.current_organization_id', true)::UUID);

CREATE TABLE membership_store_scopes (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    membership_id UUID NOT NULL REFERENCES memberships(id) ON DELETE CASCADE,
    store_id UUID NOT NULL REFERENCES stores(id),
    UNIQUE (membership_id, store_id)
);
ALTER TABLE membership_store_scopes ENABLE ROW LEVEL SECURITY;
ALTER TABLE membership_store_scopes FORCE ROW LEVEL SECURITY;
CREATE POLICY membership_store_scopes_organization_isolation ON membership_store_scopes
    USING (organization_id = current_setting('app.current_organization_id', true)::UUID);

GRANT SELECT, INSERT, UPDATE, DELETE
    ON users, stores, memberships, membership_store_scopes TO nukar_app;
