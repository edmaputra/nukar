GRANT UPDATE ON organizations TO nukar_platform;
GRANT SELECT ON stores TO nukar_platform;

DROP POLICY IF EXISTS memberships_platform_insert ON memberships;
CREATE POLICY memberships_platform_insert ON memberships
    FOR INSERT TO nukar_platform WITH CHECK (TRUE);

DROP POLICY IF EXISTS stores_platform_insert ON stores;
CREATE POLICY stores_platform_insert ON stores
    FOR INSERT TO nukar_platform WITH CHECK (TRUE);

DROP POLICY IF EXISTS stores_platform_select ON stores;
CREATE POLICY stores_platform_select ON stores
    FOR SELECT TO nukar_platform USING (TRUE);

DROP POLICY IF EXISTS organizations_platform_update ON organizations;
CREATE POLICY organizations_platform_update ON organizations
    FOR UPDATE TO nukar_platform USING (TRUE) WITH CHECK (TRUE);

DROP POLICY IF EXISTS organizations_platform_insert ON organizations;
CREATE POLICY organizations_platform_insert ON organizations
    FOR INSERT TO nukar_platform WITH CHECK (TRUE);

DROP POLICY IF EXISTS organizations_platform_select ON organizations;
CREATE POLICY organizations_platform_select ON organizations
    FOR SELECT TO nukar_platform USING (TRUE);
