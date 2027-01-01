ALTER TABLE stores ADD CONSTRAINT stores_org_id_unique UNIQUE (organization_id, id);

CREATE TABLE shifts (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    store_id UUID NOT NULL,
    cashier_user_id UUID NOT NULL REFERENCES users(id),
    status TEXT NOT NULL CHECK (status IN ('open', 'closed')),
    opening_float_minor_units BIGINT NOT NULL CHECK (opening_float_minor_units >= 0),
    counted_cash_minor_units BIGINT CHECK (counted_cash_minor_units IS NULL OR counted_cash_minor_units >= 0),
    expected_cash_minor_units BIGINT,
    variance_minor_units BIGINT,
    opened_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    closed_at TIMESTAMPTZ,
    CONSTRAINT shifts_store_same_org_fk
        FOREIGN KEY (organization_id, store_id) REFERENCES stores (organization_id, id)
);

CREATE UNIQUE INDEX shifts_one_open_per_cashier_store
    ON shifts (organization_id, store_id, cashier_user_id)
    WHERE status = 'open';

ALTER TABLE shifts ENABLE ROW LEVEL SECURITY;
ALTER TABLE shifts FORCE ROW LEVEL SECURITY;
CREATE POLICY shifts_organization_isolation ON shifts
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

GRANT SELECT, INSERT, UPDATE, DELETE ON shifts TO nukar_app;
