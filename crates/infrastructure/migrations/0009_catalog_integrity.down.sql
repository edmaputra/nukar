ALTER TABLE modifiers DROP CONSTRAINT IF EXISTS modifiers_modifier_group_same_org_fk;
ALTER TABLE modifiers ADD CONSTRAINT modifiers_modifier_group_id_fkey
    FOREIGN KEY (modifier_group_id) REFERENCES modifier_groups(id) ON DELETE CASCADE;

ALTER TABLE modifier_groups DROP CONSTRAINT IF EXISTS modifier_groups_product_same_org_fk;
ALTER TABLE modifier_groups ADD CONSTRAINT modifier_groups_product_id_fkey
    FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE CASCADE;

ALTER TABLE variants DROP CONSTRAINT IF EXISTS variants_product_same_org_fk;
ALTER TABLE variants ADD CONSTRAINT variants_product_id_fkey
    FOREIGN KEY (product_id) REFERENCES products(id);

ALTER TABLE products DROP CONSTRAINT IF EXISTS products_category_same_org_fk;
ALTER TABLE products ADD CONSTRAINT products_category_id_fkey
    FOREIGN KEY (category_id) REFERENCES categories(id);

ALTER TABLE modifier_groups DROP CONSTRAINT IF EXISTS modifier_groups_org_id_unique;
ALTER TABLE products DROP CONSTRAINT IF EXISTS products_org_id_unique;
ALTER TABLE categories DROP CONSTRAINT IF EXISTS categories_org_id_unique;

CREATE UNIQUE INDEX IF NOT EXISTS categories_org_name_unique ON categories (organization_id, lower(name));

ALTER TABLE variants DROP COLUMN IF EXISTS has_been_sold;
ALTER TABLE products DROP COLUMN IF EXISTS has_been_sold;
