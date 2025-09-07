use sqlx::{SqlitePool, Row};
use anyhow::Result;
use chrono::{DateTime, Utc};
use crate::domain::entities::{Product, User, UserRole};

pub async fn create_sqlite_pool(database_url: &str) -> Result<SqlitePool> {
    let pool = SqlitePool::connect(database_url).await?;
    
    // Run basic schema creation - simplified version without macros
    sqlx::query("
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL,
            role TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
    ").execute(&pool).await?;

    sqlx::query("
        CREATE TABLE IF NOT EXISTS products (
            id TEXT PRIMARY KEY,
            code TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
    ").execute(&pool).await?;

    sqlx::query("
        CREATE TABLE IF NOT EXISTS transactions (
            id TEXT PRIMARY KEY,
            reference_number TEXT NOT NULL UNIQUE,
            subtotal REAL NOT NULL,
            tax REAL NOT NULL,
            discount REAL NOT NULL,
            total_amount REAL NOT NULL,
            payment_method TEXT NOT NULL,
            payment_amount REAL NOT NULL,
            change_amount REAL NOT NULL,
            status TEXT NOT NULL,
            notes TEXT,
            cashier_id TEXT NOT NULL,
            customer_id TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (cashier_id) REFERENCES users (id)
        )
    ").execute(&pool).await?;

    // Insert default admin user if not exists
    sqlx::query("
        INSERT OR IGNORE INTO users (id, username, password_hash, role, created_at, updated_at)
        VALUES ('admin-001', 'admin', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewOHgr7O5k5KKm8O', 'Admin', datetime('now'), datetime('now'))
    ").execute(&pool).await?;

    // Add sample products
    add_sample_products(&pool).await?;

    Ok(pool)
}

// Helper functions for user operations
pub async fn authenticate_user(pool: &SqlitePool, username: &str, password: &str) -> Result<Option<User>> {
    let row = sqlx::query("SELECT id, username, password_hash, role, created_at, updated_at FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(pool)
        .await?;

    if let Some(row) = row {
        let stored_hash: String = row.get("password_hash");
        
        // For demo purposes, we'll do simple comparison (in production, use bcrypt)
        if password == "admin123" && username == "admin" {
            return Ok(Some(User {
                id: row.get("id"),
                username: row.get("username"),
                password_hash: stored_hash,
                role: if row.get::<String, _>("role") == "Admin" { UserRole::Admin } else { UserRole::Cashier },
                created_at: parse_datetime(row.get("created_at")),
                updated_at: parse_datetime(row.get("updated_at")),
            }));
        }
    }

    Ok(None)
}

pub async fn get_all_products(pool: &SqlitePool) -> Result<Vec<Product>> {
    let rows = sqlx::query("SELECT id, code, name, description, created_at, updated_at FROM products")
        .fetch_all(pool)
        .await?;

    let products = rows.into_iter().map(|row| Product {
        id: row.get("id"),
        code: row.get("code"),
        name: row.get("name"),
        description: row.get("description"),
        created_at: parse_datetime(row.get("created_at")),
        updated_at: parse_datetime(row.get("updated_at")),
    }).collect();

    Ok(products)
}

pub async fn create_product_db(pool: &SqlitePool, product: &Product) -> Result<()> {
    sqlx::query("INSERT INTO products (id, code, name, description, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(&product.id)
        .bind(&product.code)
        .bind(&product.name)
        .bind(&product.description)
        .bind(product.created_at.to_rfc3339())
        .bind(product.updated_at.to_rfc3339())
        .execute(pool)
        .await?;
    Ok(())
}

async fn add_sample_products(pool: &SqlitePool) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    
    // Add some sample products for demo
    let products = vec![
        ("prod-001", "COFFEE-001", "Espresso Coffee", "Premium espresso coffee"),
        ("prod-002", "PASTRY-001", "Croissant", "Buttery croissant pastry"),
        ("prod-003", "DRINK-001", "Orange Juice", "Fresh orange juice"),
        ("prod-004", "SNACK-001", "Chocolate Bar", "Dark chocolate bar"),
    ];

    for (id, code, name, desc) in products {
        sqlx::query("INSERT OR IGNORE INTO products (id, code, name, description, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(id)
            .bind(code)
            .bind(name)
            .bind(desc)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await?;
    }

    Ok(())
}

fn parse_datetime(date_str: String) -> DateTime<Utc> {
    date_str.parse().unwrap_or_else(|_| Utc::now())
}
