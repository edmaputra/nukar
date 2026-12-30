-- Owners create Cashier Users (platform-wide identity rows) and Memberships
-- with Store scopes. nukar_app may INSERT users for that provisioning path;
-- it still cannot UPDATE or DELETE users.
GRANT INSERT ON users TO nukar_app;
