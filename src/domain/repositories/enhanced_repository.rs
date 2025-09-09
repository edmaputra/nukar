use async_trait::async_trait;
use anyhow::Result;
use chrono::{DateTime, Utc};

use crate::domain::entities::enhanced_transaction::{Transaction, TransactionType, ProductBatch, ProductPriceRule};

#[async_trait]
pub trait EnhancedTransactionRepository: Send + Sync {
    async fn create(&self, transaction: Transaction) -> Result<Transaction>;
    async fn update(&self, transaction: Transaction) -> Result<Transaction>;
    async fn find_by_id(&self, id: &str) -> Result<Option<Transaction>>;
    async fn find_by_reference(&self, reference: &str) -> Result<Option<Transaction>>;
    async fn find_by_type(&self, transaction_type: TransactionType) -> Result<Vec<Transaction>>;
    async fn find_by_date_range(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Vec<Transaction>>;
    async fn find_by_supplier(&self, supplier_id: &str) -> Result<Vec<Transaction>>;
    async fn find_by_customer(&self, customer_id: &str) -> Result<Vec<Transaction>>;
    async fn delete(&self, id: &str) -> Result<()>;
}

#[async_trait]
pub trait ProductBatchRepository: Send + Sync {
    async fn create(&self, batch: ProductBatch) -> Result<ProductBatch>;
    async fn update(&self, batch: ProductBatch) -> Result<ProductBatch>;
    async fn find_by_id(&self, id: &str) -> Result<Option<ProductBatch>>;
    async fn find_by_product(&self, product_id: &str) -> Result<Vec<ProductBatch>>;
    async fn find_active_by_product(&self, product_id: &str) -> Result<Vec<ProductBatch>>;
    async fn find_by_batch_number(&self, batch_number: &str) -> Result<Option<ProductBatch>>;
    async fn find_expiring_soon(&self, days: i32) -> Result<Vec<ProductBatch>>;
    async fn find_expired(&self) -> Result<Vec<ProductBatch>>;
    async fn get_available_stock(&self, product_id: &str) -> Result<i32>;
    async fn get_fifo_batches(&self, product_id: &str, quantity: i32) -> Result<Vec<(ProductBatch, i32)>>;
    async fn delete(&self, id: &str) -> Result<()>;
}

#[async_trait]
pub trait ProductPriceRuleRepository: Send + Sync {
    async fn create(&self, rule: ProductPriceRule) -> Result<ProductPriceRule>;
    async fn update(&self, rule: ProductPriceRule) -> Result<ProductPriceRule>;
    async fn find_by_id(&self, id: &str) -> Result<Option<ProductPriceRule>>;
    async fn find_current_rule(&self, product_id: &str) -> Result<Option<ProductPriceRule>>;
    async fn find_active_rules(&self, product_id: &str) -> Result<Vec<ProductPriceRule>>;
    async fn end_current_rule(&self, product_id: &str) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
}
