-- Harden the Platform Operator role: policies require the per-transaction
-- platform flag (set by begin_platform_tx) and grants are narrowed to metadata
-- columns needed by the platform endpoints (ADR 0007).
DROP POLICY IF EXISTS organizations_platform_select ON organizations;
CREATE POLICY organizations_platform_select ON organizations
    FOR SELECT TO nukar_platform
    USING (current_setting('app.platform_operator', true) = 'true');

DROP POLICY IF EXISTS organizations_platform_insert ON organizations;
CREATE POLICY organizations_platform_insert ON organizations
    FOR INSERT TO nukar_platform
    WITH CHECK (current_setting('app.platform_operator', true) = 'true');

DROP POLICY IF EXISTS organizations_platform_update ON organizations;
CREATE POLICY organizations_platform_update ON organizations
    FOR UPDATE TO nukar_platform
    USING (current_setting('app.platform_operator', true) = 'true')
    WITH CHECK (current_setting('app.platform_operator', true) = 'true');

DROP POLICY IF EXISTS stores_platform_select ON stores;
CREATE POLICY stores_platform_select ON stores
    FOR SELECT TO nukar_platform
    USING (current_setting('app.platform_operator', true) = 'true');

DROP POLICY IF EXISTS stores_platform_insert ON stores;
CREATE POLICY stores_platform_insert ON stores
    FOR INSERT TO nukar_platform
    WITH CHECK (current_setting('app.platform_operator', true) = 'true');

DROP POLICY IF EXISTS memberships_platform_insert ON memberships;
CREATE POLICY memberships_platform_insert ON memberships
    FOR INSERT TO nukar_platform
    WITH CHECK (current_setting('app.platform_operator', true) = 'true');

-- Suspend only: the platform role may update only is_active on organizations.
REVOKE UPDATE ON organizations FROM nukar_platform;
GRANT UPDATE (is_active) ON organizations TO nukar_platform;

-- Store metadata only needs the organization_id column for COUNT(*) queries.
REVOKE SELECT ON stores FROM nukar_platform;
GRANT SELECT (organization_id) ON stores TO nukar_platform;
