-- Catalog: Category, Product, Variant, ModifierGroup, Modifier.
-- Every table is Organization-owned with FORCE RLS (ADR 0003); nukar_app only.
CREATE TABLE categories (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX categories_org_name_unique ON categories (organization_id, lower(name));
ALTER TABLE categories ENABLE ROW LEVEL SECURITY;
ALTER TABLE categories FORCE ROW LEVEL SECURITY;
CREATE POLICY categories_organization_isolation ON categories
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

CREATE TABLE products (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    category_id UUID REFERENCES categories(id),
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE products ENABLE ROW LEVEL SECURITY;
ALTER TABLE products FORCE ROW LEVEL SECURITY;
CREATE POLICY products_organization_isolation ON products
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

CREATE TABLE variants (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    product_id UUID NOT NULL REFERENCES products(id),
    name TEXT NOT NULL,
    price_minor_units BIGINT NOT NULL CHECK (price_minor_units >= 0),
    sku TEXT,
    barcode TEXT,
    stockable BOOLEAN NOT NULL DEFAULT FALSE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX variants_org_sku_unique ON variants (organization_id, sku)
    WHERE sku IS NOT NULL;
CREATE UNIQUE INDEX variants_org_barcode_unique ON variants (organization_id, barcode)
    WHERE barcode IS NOT NULL;
ALTER TABLE variants ENABLE ROW LEVEL SECURITY;
ALTER TABLE variants FORCE ROW LEVEL SECURITY;
CREATE POLICY variants_organization_isolation ON variants
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

CREATE TABLE modifier_groups (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    required BOOLEAN NOT NULL DEFAULT FALSE,
    min_selections INTEGER NOT NULL DEFAULT 0 CHECK (min_selections >= 0),
    max_selections INTEGER NOT NULL CHECK (max_selections >= min_selections AND max_selections >= 1),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE modifier_groups ENABLE ROW LEVEL SECURITY;
ALTER TABLE modifier_groups FORCE ROW LEVEL SECURITY;
CREATE POLICY modifier_groups_organization_isolation ON modifier_groups
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

CREATE TABLE modifiers (
    id UUID PRIMARY KEY,
    organization_id UUID NOT NULL,
    modifier_group_id UUID NOT NULL REFERENCES modifier_groups(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    price_delta_minor_units BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE modifiers ENABLE ROW LEVEL SECURITY;
ALTER TABLE modifiers FORCE ROW LEVEL SECURITY;
CREATE POLICY modifiers_organization_isolation ON modifiers
    USING (organization_id = NULLIF(current_setting('app.current_organization_id', true), '')::UUID);

GRANT SELECT, INSERT, UPDATE, DELETE
    ON categories, products, variants, modifier_groups, modifiers TO nukar_app;
