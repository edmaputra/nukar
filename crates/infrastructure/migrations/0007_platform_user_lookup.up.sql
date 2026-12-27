-- nukar_platform must not read password hashes or full User rows; it only needs
-- to look up an existing User by email (id, email) to attach a first-Owner
-- Membership for an already existing platform-wide User (ADR 0006/0007).
REVOKE SELECT ON users FROM nukar_platform;
GRANT SELECT (id, email) ON users TO nukar_platform;
