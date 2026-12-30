-- Owners create Cashier Users (platform-wide identity rows) and Memberships
-- with Store scopes. nukar_app may INSERT only the identity columns needed for
-- provisioning (never is_platform_operator), and still cannot UPDATE or DELETE.
GRANT INSERT (id, email, password_hash) ON users TO nukar_app;

-- Platform onboarding must also refuse to turn a Platform Operator into an Owner.
GRANT SELECT (is_platform_operator) ON users TO nukar_platform;
