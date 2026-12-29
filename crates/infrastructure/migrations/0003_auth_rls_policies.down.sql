DROP POLICY IF EXISTS membership_store_scopes_self_read ON membership_store_scopes;
DROP POLICY IF EXISTS memberships_self_read ON memberships;
GRANT INSERT, UPDATE, DELETE ON users TO nukar_app;
