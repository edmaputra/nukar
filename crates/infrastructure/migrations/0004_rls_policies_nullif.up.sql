-- Make Organization RLS policies null-safe: after a transaction-local context
-- resets, current_setting(..., true) may be an empty string rather than NULL.
DROP POLICY IF EXISTS organization_isolation ON organizations;
CREATE POLICY organization_isolation ON organizations
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

DROP POLICY IF EXISTS stores_organization_isolation ON stores;
CREATE POLICY stores_organization_isolation ON stores
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

DROP POLICY IF EXISTS memberships_organization_isolation ON memberships;
CREATE POLICY memberships_organization_isolation ON memberships
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

DROP POLICY IF EXISTS membership_store_scopes_organization_isolation ON membership_store_scopes;
CREATE POLICY membership_store_scopes_organization_isolation ON membership_store_scopes
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);
