-- Least-privilege Platform Operator DB role: metadata operations only.
-- Deliberately NOT granted any sales/order/catalog/stock tables.
CREATE ROLE nukar_platform NOLOGIN;
GRANT CONNECT ON DATABASE nukar TO nukar_platform;
GRANT USAGE ON SCHEMA public TO nukar_platform;

GRANT SELECT, INSERT, UPDATE ON organizations TO nukar_platform;
GRANT SELECT, INSERT ON stores TO nukar_platform;
GRANT INSERT ON memberships TO nukar_platform;
GRANT SELECT, INSERT ON users TO nukar_platform;

CREATE POLICY organizations_platform_select ON organizations
    FOR SELECT TO nukar_platform USING (TRUE);
CREATE POLICY organizations_platform_insert ON organizations
    FOR INSERT TO nukar_platform WITH CHECK (TRUE);
CREATE POLICY organizations_platform_update ON organizations
    FOR UPDATE TO nukar_platform USING (TRUE) WITH CHECK (TRUE);
CREATE POLICY stores_platform_select ON stores
    FOR SELECT TO nukar_platform USING (TRUE);
CREATE POLICY stores_platform_insert ON stores
    FOR INSERT TO nukar_platform WITH CHECK (TRUE);
CREATE POLICY memberships_platform_insert ON memberships
    FOR INSERT TO nukar_platform WITH CHECK (TRUE);
