-- Add expiry and batch tracking fields to product_stocks table
ALTER TABLE product_stocks ADD COLUMN batch_number TEXT;
ALTER TABLE product_stocks ADD COLUMN manufacture_date DATETIME;
ALTER TABLE product_stocks ADD COLUMN expiry_date DATETIME;
ALTER TABLE product_stocks ADD COLUMN supplier_id TEXT;
