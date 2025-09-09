// use async_trait::async_trait;
// use anyhow::Result;
// use sqlx::{SqlitePool, Row};

// use crate::domain::{
//     entities::enhanced_transaction::{ProductBatch, TransactionType},
//     repositories::ProductBatchRepository,
// };

// pub struct SqliteProductBatchRepository {
//     pool: SqlitePool,
// }

// impl SqliteProductBatchRepository {
//     pub fn new(pool: SqlitePool) -> Self {
//         Self { pool }
//     }
// }

// #[async_trait]
// impl ProductBatchRepository for SqliteProductBatchRepository {
//     async fn create(&self, batch: ProductBatch) -> Result<ProductBatch> {
//         let query = r#"
//             INSERT INTO product_batches (
//                 id, product_id, batch_number, purchase_transaction_id,
//                 quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                 manufacture_date, expiry_date, supplier_id, is_active, created_at
//             ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
//         "#;

//         sqlx::query(query)
//             .bind(&batch.id)
//             .bind(&batch.product_id)
//             .bind(&batch.batch_number)
//             .bind(&batch.purchase_transaction_id)
//             .bind(batch.quantity_received)
//             .bind(batch.quantity_remaining)
//             .bind(batch.unit_cost)
//             .bind(batch.suggested_selling_price)
//             .bind(batch.manufacture_date)
//             .bind(batch.expiry_date)
//             .bind(&batch.supplier_id)
//             .bind(batch.is_active)
//             .bind(batch.created_at)
//             .execute(&self.pool)
//             .await?;

//         Ok(batch)
//     }

//     async fn update(&self, batch: ProductBatch) -> Result<ProductBatch> {
//         let query = r#"
//             UPDATE product_batches SET 
//                 quantity_remaining = $1, suggested_selling_price = $2, 
//                 is_active = $3
//             WHERE id = $4
//         "#;

//         let rows_affected = sqlx::query(query)
//             .bind(batch.quantity_remaining)
//             .bind(batch.suggested_selling_price)
//             .bind(batch.is_active)
//             .bind(&batch.id)
//             .execute(&self.pool)
//             .await?
//             .rows_affected();

//         if rows_affected == 0 {
//             return Err(anyhow::anyhow!("Batch not found"));
//         }

//         Ok(batch)
//     }

//     async fn find_by_id(&self, id: &str) -> Result<Option<ProductBatch>> {
//         let query = r#"
//             SELECT id, product_id, batch_number, purchase_transaction_id,
//                    quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                    manufacture_date, expiry_date, supplier_id, is_active, created_at
//             FROM product_batches WHERE id = $1
//         "#;

//         let row = sqlx::query(query)
//             .bind(id)
//             .fetch_optional(&self.pool)
//             .await?;

//         if let Some(row) = row {
//             Ok(Some(ProductBatch {
//                 id: row.get("id"),
//                 product_id: row.get("product_id"),
//                 batch_number: row.get("batch_number"),
//                 purchase_transaction_id: row.get("purchase_transaction_id"),
//                 quantity_received: row.get("quantity_received"),
//                 quantity_remaining: row.get("quantity_remaining"),
//                 unit_cost: row.get("unit_cost"),
//                 suggested_selling_price: row.get("suggested_selling_price"),
//                 manufacture_date: row.get("manufacture_date"),
//                 expiry_date: row.get("expiry_date"),
//                 supplier_id: row.get("supplier_id"),
//                 is_active: row.get("is_active"),
//                 created_at: row.get("created_at"),
//             }))
//         } else {
//             Ok(None)
//         }
//     }

//     async fn find_by_product(&self, product_id: &str) -> Result<Vec<ProductBatch>> {
//         let query = r#"
//             SELECT id, product_id, batch_number, purchase_transaction_id,
//                    quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                    manufacture_date, expiry_date, supplier_id, is_active, created_at
//             FROM product_batches 
//             WHERE product_id = $1 
//             ORDER BY created_at ASC
//         "#;

//         let rows = sqlx::query(query)
//             .bind(product_id)
//             .fetch_all(&self.pool)
//             .await?;

//         let batches = rows.into_iter().map(|row| {
//             ProductBatch {
//                 id: row.get("id"),
//                 product_id: row.get("product_id"),
//                 batch_number: row.get("batch_number"),
//                 purchase_transaction_id: row.get("purchase_transaction_id"),
//                 quantity_received: row.get("quantity_received"),
//                 quantity_remaining: row.get("quantity_remaining"),
//                 unit_cost: row.get("unit_cost"),
//                 suggested_selling_price: row.get("suggested_selling_price"),
//                 manufacture_date: row.get("manufacture_date"),
//                 expiry_date: row.get("expiry_date"),
//                 supplier_id: row.get("supplier_id"),
//                 is_active: row.get("is_active"),
//                 created_at: row.get("created_at"),
//             }
//         }).collect();

//         Ok(batches)
//     }

//     async fn find_active_by_product(&self, product_id: &str) -> Result<Vec<ProductBatch>> {
//         let query = r#"
//             SELECT id, product_id, batch_number, purchase_transaction_id,
//                    quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                    manufacture_date, expiry_date, supplier_id, is_active, created_at
//             FROM product_batches 
//             WHERE product_id = $1 AND is_active = true AND quantity_remaining > 0
//             ORDER BY created_at ASC
//         "#;

//         let rows = sqlx::query(query)
//             .bind(product_id)
//             .fetch_all(&self.pool)
//             .await?;

//         let batches = rows.into_iter().map(|row| {
//             ProductBatch {
//                 id: row.get("id"),
//                 product_id: row.get("product_id"),
//                 batch_number: row.get("batch_number"),
//                 purchase_transaction_id: row.get("purchase_transaction_id"),
//                 quantity_received: row.get("quantity_received"),
//                 quantity_remaining: row.get("quantity_remaining"),
//                 unit_cost: row.get("unit_cost"),
//                 suggested_selling_price: row.get("suggested_selling_price"),
//                 manufacture_date: row.get("manufacture_date"),
//                 expiry_date: row.get("expiry_date"),
//                 supplier_id: row.get("supplier_id"),
//                 is_active: row.get("is_active"),
//                 created_at: row.get("created_at"),
//             }
//         }).collect();

//         Ok(batches)
//     }

//     async fn find_by_batch_number(&self, batch_number: &str) -> Result<Option<ProductBatch>> {
//         let query = r#"
//             SELECT id, product_id, batch_number, purchase_transaction_id,
//                    quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                    manufacture_date, expiry_date, supplier_id, is_active, created_at
//             FROM product_batches WHERE batch_number = $1
//         "#;

//         let row = sqlx::query(query)
//             .bind(batch_number)
//             .fetch_optional(&self.pool)
//             .await?;

//         if let Some(row) = row {
//             Ok(Some(ProductBatch {
//                 id: row.get("id"),
//                 product_id: row.get("product_id"),
//                 batch_number: row.get("batch_number"),
//                 purchase_transaction_id: row.get("purchase_transaction_id"),
//                 quantity_received: row.get("quantity_received"),
//                 quantity_remaining: row.get("quantity_remaining"),
//                 unit_cost: row.get("unit_cost"),
//                 suggested_selling_price: row.get("suggested_selling_price"),
//                 manufacture_date: row.get("manufacture_date"),
//                 expiry_date: row.get("expiry_date"),
//                 supplier_id: row.get("supplier_id"),
//                 is_active: row.get("is_active"),
//                 created_at: row.get("created_at"),
//             }))
//         } else {
//             Ok(None)
//         }
//     }

//     async fn find_expiring_soon(&self, days: i32) -> Result<Vec<ProductBatch>> {
//         let query = r#"
//             SELECT id, product_id, batch_number, purchase_transaction_id,
//                    quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                    manufacture_date, expiry_date, supplier_id, is_active, created_at
//             FROM product_batches 
//             WHERE is_active = true 
//               AND quantity_remaining > 0 
//               AND expiry_date IS NOT NULL 
//               AND expiry_date <= datetime('now', '+' || $1 || ' days')
//             ORDER BY expiry_date ASC
//         "#;

//         let rows = sqlx::query(query)
//             .bind(days)
//             .fetch_all(&self.pool)
//             .await?;

//         let batches = rows.into_iter().map(|row| {
//             ProductBatch {
//                 id: row.get("id"),
//                 product_id: row.get("product_id"),
//                 batch_number: row.get("batch_number"),
//                 purchase_transaction_id: row.get("purchase_transaction_id"),
//                 quantity_received: row.get("quantity_received"),
//                 quantity_remaining: row.get("quantity_remaining"),
//                 unit_cost: row.get("unit_cost"),
//                 suggested_selling_price: row.get("suggested_selling_price"),
//                 manufacture_date: row.get("manufacture_date"),
//                 expiry_date: row.get("expiry_date"),
//                 supplier_id: row.get("supplier_id"),
//                 is_active: row.get("is_active"),
//                 created_at: row.get("created_at"),
//             }
//         }).collect();

//         Ok(batches)
//     }

//     async fn find_expired(&self) -> Result<Vec<ProductBatch>> {
//         let query = r#"
//             SELECT id, product_id, batch_number, purchase_transaction_id,
//                    quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                    manufacture_date, expiry_date, supplier_id, is_active, created_at
//             FROM product_batches 
//             WHERE is_active = true 
//               AND quantity_remaining > 0 
//               AND expiry_date IS NOT NULL 
//               AND expiry_date < datetime('now')
//             ORDER BY expiry_date ASC
//         "#;

//         let rows = sqlx::query(query)
//             .fetch_all(&self.pool)
//             .await?;

//         let batches = rows.into_iter().map(|row| {
//             ProductBatch {
//                 id: row.get("id"),
//                 product_id: row.get("product_id"),
//                 batch_number: row.get("batch_number"),
//                 purchase_transaction_id: row.get("purchase_transaction_id"),
//                 quantity_received: row.get("quantity_received"),
//                 quantity_remaining: row.get("quantity_remaining"),
//                 unit_cost: row.get("unit_cost"),
//                 suggested_selling_price: row.get("suggested_selling_price"),
//                 manufacture_date: row.get("manufacture_date"),
//                 expiry_date: row.get("expiry_date"),
//                 supplier_id: row.get("supplier_id"),
//                 is_active: row.get("is_active"),
//                 created_at: row.get("created_at"),
//             }
//         }).collect();

//         Ok(batches)
//     }

//     async fn get_available_stock(&self, product_id: &str) -> Result<i32> {
//         let query = r#"
//             SELECT COALESCE(SUM(quantity_remaining), 0) as total_stock
//             FROM product_batches 
//             WHERE product_id = $1 AND is_active = true
//         "#;

//         let row = sqlx::query(query)
//             .bind(product_id)
//             .fetch_one(&self.pool)
//             .await?;

//         Ok(row.get("total_stock"))
//     }

//     async fn get_fifo_batches(&self, product_id: &str, quantity: i32) -> Result<Vec<(ProductBatch, i32)>> {
//         let query = r#"
//             SELECT id, product_id, batch_number, purchase_transaction_id,
//                    quantity_received, quantity_remaining, unit_cost, suggested_selling_price,
//                    manufacture_date, expiry_date, supplier_id, is_active, created_at
//             FROM product_batches 
//             WHERE product_id = $1 AND is_active = true AND quantity_remaining > 0
//             ORDER BY created_at ASC
//         "#;

//         let rows = sqlx::query(query)
//             .bind(product_id)
//             .fetch_all(&self.pool)
//             .await?;

//         let mut result = Vec::new();
//         let mut remaining_quantity = quantity;

//         for row in rows {
//             if remaining_quantity <= 0 {
//                 break;
//             }

//             let batch = ProductBatch {
//                 id: row.get("id"),
//                 product_id: row.get("product_id"),
//                 batch_number: row.get("batch_number"),
//                 purchase_transaction_id: row.get("purchase_transaction_id"),
//                 quantity_received: row.get("quantity_received"),
//                 quantity_remaining: row.get("quantity_remaining"),
//                 unit_cost: row.get("unit_cost"),
//                 suggested_selling_price: row.get("suggested_selling_price"),
//                 manufacture_date: row.get("manufacture_date"),
//                 expiry_date: row.get("expiry_date"),
//                 supplier_id: row.get("supplier_id"),
//                 is_active: row.get("is_active"),
//                 created_at: row.get("created_at"),
//             };

//             let qty_to_take = std::cmp::min(batch.quantity_remaining, remaining_quantity);
//             result.push((batch, qty_to_take));
//             remaining_quantity -= qty_to_take;
//         }

//         if remaining_quantity > 0 {
//             return Err(anyhow::anyhow!("Insufficient stock available"));
//         }

//         Ok(result)
//     }

//     async fn delete(&self, id: &str) -> Result<()> {
//         let query = "DELETE FROM product_batches WHERE id = $1";
        
//         let rows_affected = sqlx::query(query)
//             .bind(id)
//             .execute(&self.pool)
//             .await?
//             .rows_affected();

//         if rows_affected == 0 {
//             return Err(anyhow::anyhow!("Batch not found"));
//         }

//         Ok(())
//     }
// }
