use async_trait::async_trait;
use sqlx::SqlitePool;
use anyhow::Result;
use chrono::{DateTime, Utc};

use crate::domain::{
    entities::{Product, ProductPrice, ProductStock, StockMovementType},
    repositories::{ProductRepository},
};

pub struct SqliteProductRepository {
    pool: SqlitePool,
}

impl SqliteProductRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ProductRepository for SqliteProductRepository {
    async fn create(&self, product: Product) -> Result<Product> {
        sqlx::query!(
            r#"
            INSERT INTO products (id, code, name, description, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
            product.id,
            product.code,
            product.name,
            product.description,
            product.created_at,
            product.updated_at,
        )
        .execute(&self.pool)
        .await?;

        Ok(product)
    }

    async fn update(&self, product: Product) -> Result<Product> {
        sqlx::query!(
            r#"
            UPDATE products
            SET code = ?, name = ?, description = ?, updated_at = ?
            WHERE id = ?
            "#,
            product.code,
            product.name,
            product.description,
            product.updated_at,
            product.id,
        )
        .execute(&self.pool)
        .await?;

        Ok(product)
    }

    async fn delete(&self, id: &str) -> Result<()> {
        sqlx::query!("DELETE FROM products WHERE id = ?", id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<Product>> {
        let record = sqlx::query!(
            r#"
            SELECT id, code, name, description, created_at, updated_at
            FROM products
            WHERE id = ?
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.map(|r| Product {
            id: r.id.unwrap_or_default(),
            code: r.code,
            name: r.name,
            description: r.description,
            created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
            updated_at: r.updated_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
        }))
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<Product>> {
        let record = sqlx::query!(
            r#"
            SELECT id, code, name, description, created_at, updated_at
            FROM products
            WHERE code = ?
            "#,
            code
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.map(|r| Product {
            id: r.id.unwrap_or_default(),
            code: r.code,
            name: r.name,
            description: r.description,
            created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
            updated_at: r.updated_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
        }))
    }

    async fn find_all(&self) -> Result<Vec<Product>> {
        let records = sqlx::query!(
            r#"
            SELECT id, code, name, description, created_at, updated_at
            FROM products
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|r| Product {
                id: r.id.unwrap_or_default(),
                code: r.code,
                name: r.name,
                description: r.description,
                created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
                updated_at: r.updated_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
            })
            .collect())
    }
}

// pub struct SqliteProductPriceRepository {
//     pool: SqlitePool,
// }

// impl SqliteProductPriceRepository {
//     pub fn new(pool: SqlitePool) -> Self {
//         Self { pool }
//     }
// }

// #[async_trait]
// impl ProductPriceRepository for SqliteProductPriceRepository {
//     async fn create(&self, price: ProductPrice) -> Result<ProductPrice> {
//         sqlx::query!(
//             r#"
//             INSERT INTO product_prices (id, product_id, price, effective_from, effective_to, created_at)
//             VALUES (?, ?, ?, ?, ?, ?)
//             "#,
//             price.id,
//             price.product_id,
//             price.price,
//             price.effective_from,
//             price.effective_to,
//             price.created_at,
//         )
//         .execute(&self.pool)
//         .await?;

//         Ok(price)
//     }

//     async fn end_current_price(&self, product_id: &str) -> Result<()> {
//         let now = chrono::Utc::now();
//         sqlx::query!(
//             r#"
//             UPDATE product_prices
//             SET effective_to = ?
//             WHERE product_id = ? AND effective_to IS NULL
//             "#,
//             now,
//             product_id,
//         )
//         .execute(&self.pool)
//         .await?;

//         Ok(())
//     }

//     async fn find_current_price(&self, product_id: &str) -> Result<Option<ProductPrice>> {
//         let record = sqlx::query!(
//             r#"
//             SELECT id, product_id, price, effective_from, effective_to, created_at
//             FROM product_prices
//             WHERE product_id = ? AND effective_to IS NULL
//             "#,
//             product_id
//         )
//         .fetch_optional(&self.pool)
//         .await?;

//         Ok(record.map(|r| ProductPrice {
//             id: r.id.unwrap_or_default(),
//             product_id: r.product_id,
//             price: r.price,
//             effective_from: r.effective_from.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//             effective_to: r.effective_to.map(|s| s.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now())),
//             created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//         }))
//     }

//     async fn find_price_history(&self, product_id: &str) -> Result<Vec<ProductPrice>> {
//         let records = sqlx::query!(
//             r#"
//             SELECT id, product_id, price, effective_from, effective_to, created_at
//             FROM product_prices
//             WHERE product_id = ?
//             ORDER BY effective_from DESC
//             "#,
//             product_id
//         )
//         .fetch_all(&self.pool)
//         .await?;

//         Ok(records
//             .into_iter()
//             .map(|r| ProductPrice {
//                 id: r.id.unwrap_or_default(),
//                 product_id: r.product_id,
//                 price: r.price,
//                 effective_from: r.effective_from.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//                 effective_to: r.effective_to.map(|s| s.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now())),
//                 created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//             })
//             .collect())
//     }
// }

// pub struct SqliteProductStockRepository {
//     pool: SqlitePool,
// }

// impl SqliteProductStockRepository {
//     pub fn new(pool: SqlitePool) -> Self {
//         Self { pool }
//     }
// }

// #[async_trait]
// impl ProductStockRepository for SqliteProductStockRepository {
//     async fn create(&self, stock: ProductStock) -> Result<ProductStock> {
//         let movement_type_str = match stock.movement_type {
//             StockMovementType::StockIn => "StockIn",
//             StockMovementType::StockOut => "StockOut",
//             StockMovementType::Adjustment => "Adjustment",
//         };
        
//         sqlx::query!(
//             r#"
//             INSERT INTO product_stocks (
//                 id, product_id, quantity, unit_price, movement_type, 
//                 batch_number, manufacture_date, expiry_date, supplier_id, 
//                 notes, created_at
//             )
//             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
//             "#,
//             stock.id,
//             stock.product_id,
//             stock.quantity,
//             stock.unit_price,
//             movement_type_str,
//             stock.batch_number,
//             stock.manufacture_date,
//             stock.expiry_date,
//             stock.supplier_id,
//             stock.notes,
//             stock.created_at,
//         )
//         .execute(&self.pool)
//         .await?;

//         Ok(stock)
//     }

//     async fn find_movements(&self, product_id: &str) -> Result<Vec<ProductStock>> {
//         let records = sqlx::query!(
//             r#"
//             SELECT 
//                 id, product_id, quantity, unit_price, movement_type, 
//                 batch_number, manufacture_date, expiry_date, supplier_id,
//                 notes, created_at
//             FROM product_stocks
//             WHERE product_id = ?
//             ORDER BY created_at DESC
//             "#,
//             product_id
//         )
//         .fetch_all(&self.pool)
//         .await?;

//         Ok(records
//             .into_iter()
//             .map(|r| ProductStock {
//                 id: r.id.unwrap_or_default(),
//                 product_id: r.product_id,
//                 quantity: r.quantity as i32,
//                 unit_price: r.unit_price,
//                 movement_type: match r.movement_type.as_str() {
//                     "StockIn" => StockMovementType::StockIn,
//                     "StockOut" => StockMovementType::StockOut,
//                     _ => StockMovementType::Adjustment,
//                 },
//                 batch_number: r.batch_number,
//                 manufacture_date: r.manufacture_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 expiry_date: r.expiry_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 supplier_id: r.supplier_id,
//                 notes: r.notes,
//                 created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//             })
//             .collect())
//     }

//     async fn get_current_stock(&self, product_id: &str) -> Result<i32> {
//         let result = sqlx::query!(
//             r#"
//             SELECT COALESCE(SUM(
//                 CASE 
//                     WHEN movement_type = 'StockIn' THEN quantity
//                     WHEN movement_type = 'StockOut' THEN -quantity
//                     ELSE quantity
//                 END
//             ), 0) as current_stock
//             FROM product_stocks
//             WHERE product_id = ?
//             "#,
//             product_id
//         )
//         .fetch_one(&self.pool)
//         .await?;

//         Ok(result.current_stock)
//     }

//     async fn find_low_stock(&self, threshold: i32) -> Result<Vec<(Product, i32)>> {
//         let records = sqlx::query!(
//             r#"
//             WITH current_stock AS (
//                 SELECT 
//                     product_id,
//                     COALESCE(SUM(
//                         CASE 
//                             WHEN movement_type = 'StockIn' THEN quantity
//                             WHEN movement_type = 'StockOut' THEN -quantity
//                             ELSE quantity
//                         END
//                     ), 0) as stock_level
//                 FROM product_stocks
//                 GROUP BY product_id
//                 HAVING stock_level <= ?
//             )
//             SELECT 
//                 p.id, p.code, p.name, p.description, p.created_at, p.updated_at,
//                 cs.stock_level
//             FROM products p
//             JOIN current_stock cs ON p.id = cs.product_id
//             "#,
//             threshold
//         )
//         .fetch_all(&self.pool)
//         .await?;

//         Ok(records
//             .into_iter()
//             .map(|r| {
//                 (
//                     Product {
//                         id: r.id.unwrap_or_default(),
//                         code: r.code,
//                         name: r.name,
//                         description: r.description,
//                         created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//                         updated_at: r.updated_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//                     },
//                     r.stock_level as i32,
//                 )
//             })
//             .collect())
//     }
    
//     async fn find_expiring_stock(&self, days_ahead: i32) -> Result<Vec<ProductStock>> {
//         let cutoff_date = chrono::Utc::now() + chrono::Duration::days(days_ahead as i64);
//         let now = chrono::Utc::now();
        
//         let records = sqlx::query!(
//             r#"
//             SELECT 
//                 id, product_id, quantity, unit_price, movement_type, 
//                 batch_number, manufacture_date, expiry_date, supplier_id,
//                 notes, created_at
//             FROM product_stocks
//             WHERE expiry_date IS NOT NULL 
//             AND expiry_date <= ?
//             AND expiry_date > ?
//             ORDER BY expiry_date ASC
//             "#,
//             cutoff_date,
//             now
//         )
//         .fetch_all(&self.pool)
//         .await?;

//         Ok(records
//             .into_iter()
//             .map(|r| ProductStock {
//                 id: r.id.unwrap_or_default(),
//                 product_id: r.product_id,
//                 quantity: r.quantity as i32,
//                 unit_price: r.unit_price,
//                 movement_type: match r.movement_type.as_str() {
//                     "StockIn" => StockMovementType::StockIn,
//                     "StockOut" => StockMovementType::StockOut,
//                     _ => StockMovementType::Adjustment,
//                 },
//                 batch_number: r.batch_number,
//                 manufacture_date: r.manufacture_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 expiry_date: r.expiry_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 supplier_id: r.supplier_id,
//                 notes: r.notes,
//                 created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//             })
//             .collect())
//     }

//     async fn find_expired_stock(&self) -> Result<Vec<ProductStock>> {
//         let now = chrono::Utc::now();
//         let records = sqlx::query!(
//             r#"
//             SELECT 
//                 id, product_id, quantity, unit_price, movement_type, 
//                 batch_number, manufacture_date, expiry_date, supplier_id,
//                 notes, created_at
//             FROM product_stocks
//             WHERE expiry_date IS NOT NULL 
//             AND expiry_date <= ?
//             ORDER BY expiry_date ASC
//             "#,
//             now
//         )
//         .fetch_all(&self.pool)
//         .await?;

//         Ok(records
//             .into_iter()
//             .map(|r| ProductStock {
//                 id: r.id.unwrap_or_default(),
//                 product_id: r.product_id,
//                 quantity: r.quantity as i32,
//                 unit_price: r.unit_price,
//                 movement_type: match r.movement_type.as_str() {
//                     "StockIn" => StockMovementType::StockIn,
//                     "StockOut" => StockMovementType::StockOut,
//                     _ => StockMovementType::Adjustment,
//                 },
//                 batch_number: r.batch_number,
//                 manufacture_date: r.manufacture_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 expiry_date: r.expiry_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 supplier_id: r.supplier_id,
//                 notes: r.notes,
//                 created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//             })
//             .collect())
//     }

//     async fn find_by_batch(&self, batch_number: &str) -> Result<Vec<ProductStock>> {
//         let records = sqlx::query!(
//             r#"
//             SELECT 
//                 id, product_id, quantity, unit_price, movement_type, 
//                 batch_number, manufacture_date, expiry_date, supplier_id,
//                 notes, created_at
//             FROM product_stocks
//             WHERE batch_number = ?
//             ORDER BY created_at DESC
//             "#,
//             batch_number
//         )
//         .fetch_all(&self.pool)
//         .await?;

//         Ok(records
//             .into_iter()
//             .map(|r| ProductStock {
//                 id: r.id.unwrap_or_default(),
//                 product_id: r.product_id,
//                 quantity: r.quantity as i32,
//                 unit_price: r.unit_price,
//                 movement_type: match r.movement_type.as_str() {
//                     "StockIn" => StockMovementType::StockIn,
//                     "StockOut" => StockMovementType::StockOut,
//                     _ => StockMovementType::Adjustment,
//                 },
//                 batch_number: r.batch_number,
//                 manufacture_date: r.manufacture_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 expiry_date: r.expiry_date.map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc)),
//                 supplier_id: r.supplier_id,
//                 notes: r.notes,
//                 created_at: r.created_at.parse::<DateTime<Utc>>().unwrap_or_else(|_| Utc::now()),
//             })
//             .collect())
//     }
// }
