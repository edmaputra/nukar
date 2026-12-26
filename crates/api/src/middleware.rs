// Auth, Organization Context, Rate Limiting.
// Organization-context middleware extracts organization_id from validated JWT claims
// and sets SET LOCAL app.current_organization_id (never a client-sent id).
