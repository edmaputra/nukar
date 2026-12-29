-- Track whether a Product/Variant has been sold so true delete is forbidden
-- after first sale (deactivate instead).
ALTER TABLE products ADD COLUMN has_been_sold BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE variants ADD COLUMN has_been_sold BOOLEAN NOT NULL DEFAULT FALSE;

-- Category names are not required to be unique.
DROP INDEX IF EXISTS categories_org_name_unique;

-- Composite same-Organization foreign keys enforce isolation at the DB layer
-- (a row cannot reference a parent in another Organization).
ALTER TABLE categories ADD CONSTRAINT categories_org_id_unique UNIQUE (organization_id, id);
ALTER TABLE products ADD CONSTRAINT products_org_id_unique UNIQUE (organization_id, id);
ALTER TABLE modifier_groups ADD CONSTRAINT modifier_groups_org_id_unique UNIQUE (organization_id, id);

ALTER TABLE products DROP CONSTRAINT IF EXISTS products_category_id_fkey;
ALTER TABLE products ADD CONSTRAINT products_category_same_org_fk
    FOREIGN KEY (organization_id, category_id) REFERENCES categories (organization_id, id);

ALTER TABLE variants DROP CONSTRAINT IF EXISTS variants_product_id_fkey;
ALTER TABLE variants ADD CONSTRAINT variants_product_same_org_fk
    FOREIGN KEY (organization_id, product_id) REFERENCES products (organization_id, id);

ALTER TABLE modifier_groups DROP CONSTRAINT IF EXISTS modifier_groups_product_id_fkey;
ALTER TABLE modifier_groups ADD CONSTRAINT modifier_groups_product_same_org_fk
    FOREIGN KEY (organization_id, product_id) REFERENCES products (organization_id, id) ON DELETE CASCADE;

ALTER TABLE modifiers DROP CONSTRAINT IF EXISTS modifiers_modifier_group_id_fkey;
ALTER TABLE modifiers ADD CONSTRAINT modifiers_modifier_group_same_org_fk
    FOREIGN KEY (organization_id, modifier_group_id) REFERENCES modifier_groups (organization_id, id) ON DELETE CASCADE;
