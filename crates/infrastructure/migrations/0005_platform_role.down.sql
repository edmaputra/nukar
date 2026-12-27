DROP POLICY IF EXISTS memberships_platform_insert ON memberships;
DROP POLICY IF EXISTS stores_platform_insert ON stores;
DROP POLICY IF EXISTS stores_platform_select ON stores;
DROP POLICY IF EXISTS organizations_platform_update ON organizations;
DROP POLICY IF EXISTS organizations_platform_insert ON organizations;
DROP POLICY IF EXISTS organizations_platform_select ON organizations;
DROP OWNED BY nukar_platform;
DROP ROLE IF EXISTS nukar_platform;
