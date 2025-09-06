-- Migration: Insert development user data
INSERT OR IGNORE INTO users (id, username, password_hash, role, created_at, updated_at)
VALUES
    ('admin-001', 'admin', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewOHgr7O5k5KKm8O', 'Admin', datetime('now'), datetime('now')),
    ('cashier-001', 'cashier', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewOHgr7O5k5KKm8O', 'Cashier', datetime('now'), datetime('now')),
    ('dev-001', 'developer', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewOHgr7O5k5KKm8O', 'Admin', datetime('now'), datetime('now'));
-- Password for all users: admin123 (bcrypt hash above)
