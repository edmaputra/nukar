-- Add tables for enhanced transaction system

-- Product Batches table
CREATE TABLE IF NOT EXISTS product_batches (
    id TEXT PRIMARY KEY,
    product_id TEXT NOT NULL,
    batch_number TEXT NOT NULL,
    purchase_transaction_id TEXT NOT NULL,
    quantity_received INTEGER NOT NULL,
    quantity_remaining INTEGER NOT NULL,
    unit_cost REAL NOT NULL,
    suggested_selling_price REAL NOT NULL,
    manufacture_date DATETIME,
    expiry_date DATETIME,
    supplier_id TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (product_id) REFERENCES products (id),
    FOREIGN KEY (purchase_transaction_id) REFERENCES enhanced_transactions (id),
    UNIQUE (batch_number)
);

-- Enhanced Transactions table
CREATE TABLE IF NOT EXISTS enhanced_transactions (
    id TEXT PRIMARY KEY,
    reference_number TEXT UNIQUE NOT NULL,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('In', 'Out')),
    subtotal REAL NOT NULL DEFAULT 0.0,
    tax REAL NOT NULL DEFAULT 0.0,
    discount REAL NOT NULL DEFAULT 0.0,
    total_amount REAL NOT NULL DEFAULT 0.0,
    payment_method TEXT CHECK (payment_method IN ('Cash', 'CreditCard', 'DebitCard', 'DigitalWallet', 'BankTransfer', 'Credit')),
    payment_amount REAL NOT NULL DEFAULT 0.0,
    change_amount REAL NOT NULL DEFAULT 0.0,
    status TEXT NOT NULL DEFAULT 'Draft' CHECK (status IN ('Draft', 'Pending', 'Completed', 'Cancelled', 'Refunded')),
    notes TEXT,
    user_id TEXT NOT NULL,
    customer_id TEXT,
    supplier_id TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users (id),
    FOREIGN KEY (customer_id) REFERENCES customers (id),
    FOREIGN KEY (supplier_id) REFERENCES suppliers (id)
);

-- Enhanced Transaction Items table
CREATE TABLE IF NOT EXISTS enhanced_transaction_items (
    id TEXT PRIMARY KEY,
    transaction_id TEXT NOT NULL,
    product_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    unit_cost REAL NOT NULL,
    unit_selling_price REAL,
    subtotal REAL NOT NULL,
    batch_number TEXT,
    manufacture_date DATETIME,
    expiry_date DATETIME,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (transaction_id) REFERENCES enhanced_transactions (id) ON DELETE CASCADE,
    FOREIGN KEY (product_id) REFERENCES products (id)
);

-- Product Price Rules table
CREATE TABLE IF NOT EXISTS product_price_rules (
    id TEXT PRIMARY KEY,
    product_id TEXT NOT NULL,
    price_type TEXT NOT NULL CHECK (price_type IN ('MarkupBased', 'Fixed', 'BatchSpecific')),
    markup_percentage REAL,
    fixed_price REAL,
    effective_from DATETIME NOT NULL,
    effective_to DATETIME,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (product_id) REFERENCES products (id)
);

-- Suppliers table (if not exists)
CREATE TABLE IF NOT EXISTS suppliers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    contact_person TEXT,
    phone TEXT,
    email TEXT,
    address TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Customers table (if not exists)
CREATE TABLE IF NOT EXISTS customers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    phone TEXT,
    email TEXT,
    address TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for better performance
CREATE INDEX IF NOT EXISTS idx_product_batches_product_id ON product_batches (product_id);
CREATE INDEX IF NOT EXISTS idx_product_batches_active ON product_batches (product_id, is_active, quantity_remaining);
CREATE INDEX IF NOT EXISTS idx_product_batches_expiry ON product_batches (expiry_date) WHERE expiry_date IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_enhanced_transactions_type ON enhanced_transactions (transaction_type);
CREATE INDEX IF NOT EXISTS idx_enhanced_transactions_date ON enhanced_transactions (created_at);
CREATE INDEX IF NOT EXISTS idx_enhanced_transaction_items_transaction ON enhanced_transaction_items (transaction_id);
CREATE INDEX IF NOT EXISTS idx_product_price_rules_product ON product_price_rules (product_id, effective_from, effective_to);

-- Insert some sample suppliers for testing
INSERT OR IGNORE INTO suppliers (id, name, contact_person, phone, email) VALUES 
('supplier-001', 'ABC Wholesale', 'John Doe', '+1234567890', 'john@abcwholesale.com'),
('supplier-002', 'Global Imports', 'Jane Smith', '+1234567891', 'jane@globalimports.com');

-- Insert some sample customers for testing
INSERT OR IGNORE INTO customers (id, name, phone, email) VALUES 
('customer-001', 'Walk-in Customer', NULL, NULL),
('customer-002', 'John Customer', '+1234567892', 'john@customer.com');
