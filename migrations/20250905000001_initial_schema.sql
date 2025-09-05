-- Create products table
CREATE TABLE IF NOT EXISTS products (
    id TEXT PRIMARY KEY,
    code TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    created_at DATETIME NOT NULL,
    updated_at DATETIME NOT NULL
);

-- Create product_prices table
CREATE TABLE IF NOT EXISTS product_prices (
    id TEXT PRIMARY KEY,
    product_id TEXT NOT NULL,
    price REAL NOT NULL,
    effective_from DATETIME NOT NULL,
    effective_to DATETIME,
    created_at DATETIME NOT NULL,
    FOREIGN KEY (product_id) REFERENCES products(id)
);

-- Create product_stocks table
CREATE TABLE IF NOT EXISTS product_stocks (
    id TEXT PRIMARY KEY,
    product_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    unit_price REAL NOT NULL,
    movement_type TEXT NOT NULL CHECK(movement_type IN ('StockIn', 'StockOut', 'Adjustment')),
    notes TEXT,
    created_at DATETIME NOT NULL,
    FOREIGN KEY (product_id) REFERENCES products(id)
);

-- Create users table
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK(role IN ('Admin', 'Cashier')),
    created_at DATETIME NOT NULL,
    updated_at DATETIME NOT NULL
);

-- Create transactions table
CREATE TABLE IF NOT EXISTS transactions (
    id TEXT PRIMARY KEY,
    total_amount REAL NOT NULL,
    payment_method TEXT NOT NULL CHECK(payment_method IN ('Cash', 'Card', 'Digital')),
    status TEXT NOT NULL CHECK(status IN ('Pending', 'Completed', 'Cancelled')),
    cashier_id TEXT NOT NULL,
    created_at DATETIME NOT NULL,
    updated_at DATETIME NOT NULL,
    FOREIGN KEY (cashier_id) REFERENCES users(id)
);

-- Create transaction_items table
CREATE TABLE IF NOT EXISTS transaction_items (
    id TEXT PRIMARY KEY,
    transaction_id TEXT NOT NULL,
    product_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    price_at_time REAL NOT NULL,
    subtotal REAL NOT NULL,
    FOREIGN KEY (transaction_id) REFERENCES transactions(id),
    FOREIGN KEY (product_id) REFERENCES products(id)
);
