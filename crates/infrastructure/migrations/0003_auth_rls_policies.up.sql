-- RLS-safe auth resolution: a User may read their own Memberships and Store
-- scopes across Organizations to resolve EffectiveAccess before an active
-- Organization is chosen. The active-Organization context is set by the request
-- middleware from the verified JWT claim (never a client-sent id).
CREATE POLICY memberships_self_read ON memberships FOR SELECT
    USING (user_id = NULLIF(current_setting('app.current_user_id', true), '')::UUID);

CREATE POLICY membership_store_scopes_self_read ON membership_store_scopes FOR SELECT
    USING (
        organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID
        OR membership_id IN (
            SELECT id FROM memberships
            WHERE user_id = NULLIF(current_setting('app.current_user_id', true), '')::UUID
        )
    );

-- Users is a platform-wide identity table (ADR 0006); the application role only
-- needs to read credentials during authentication.
REVOKE INSERT, UPDATE, DELETE ON users FROM nukar_app;
