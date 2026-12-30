REVOKE SELECT (is_platform_operator) ON users FROM nukar_platform;
REVOKE INSERT (id, email, password_hash) ON users FROM nukar_app;
