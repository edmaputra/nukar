use async_trait::async_trait;
use anyhow::Result;
use chrono::{DateTime, Utc};

use crate::domain::entities::{
    Product,
    enhanced_transaction::{Transaction, TransactionType, ProductBatch, ProductPriceRule, PriceType}
};

// Purchase Transaction Use Cases (IN)
#[async_trait]
pub trait CreatePurchaseTransaction: Send + Sync {
    async fn execute(
        &self,
        user_id: String,
        supplier_id: Option<String>,
        items: Vec<PurchaseItem>,
    ) -> Result<Transaction>;
}

#[async_trait]
pub trait CompletePurchaseTransaction: Send + Sync {
    async fn execute(&self, transaction_id: String) -> Result<Transaction>;
}

// Sale Transaction Use Cases (OUT)
#[async_trait]
pub trait CreateSaleTransaction: Send + Sync {
    async fn execute(
        &self,
        cashier_id: String,
        customer_id: Option<String>,
    ) -> Result<Transaction>;
}

#[async_trait]
pub trait AddSaleItem: Send + Sync {
    async fn execute(
        &self,
        transaction_id: String,
        product_id: String,
        quantity: i32,
    ) -> Result<Transaction>;
}

#[async_trait]
pub trait CompleteSaleTransaction: Send + Sync {
    async fn execute(
        &self,
        transaction_id: String,
        payment_method: crate::domain::entities::enhanced_transaction::PaymentMethod,
        payment_amount: f64,
    ) -> Result<Transaction>;
}

// Batch Management Use Cases
#[async_trait]
pub trait GetProductBatches: Send + Sync {
    async fn by_product(&self, product_id: String) -> Result<Vec<ProductBatch>>;
    async fn active_batches(&self, product_id: String) -> Result<Vec<ProductBatch>>;
    async fn expiring_soon(&self, days: i32) -> Result<Vec<ProductBatch>>;
    async fn expired_batches(&self) -> Result<Vec<ProductBatch>>;
}

#[async_trait]
pub trait GetAvailableStock: Send + Sync {
    async fn execute(&self, product_id: String) -> Result<i32>;
}

// Price Management Use Cases
#[async_trait]
pub trait CreatePriceRule: Send + Sync {
    async fn execute(
        &self,
        product_id: String,
        price_type: PriceType,
        markup_percentage: Option<f64>,
        fixed_price: Option<f64>,
    ) -> Result<ProductPriceRule>;
}

#[async_trait]
pub trait GetProductPrice: Send + Sync {
    async fn current_price(&self, product_id: String) -> Result<f64>;
    async fn calculate_price_from_batch(&self, product_id: String, batch_id: Option<String>) -> Result<f64>;
}

// Analytics Use Cases
#[async_trait]
pub trait GetTransactionAnalytics: Send + Sync {
    async fn profit_by_product(&self, product_id: String, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<f64>;
    async fn inventory_value(&self) -> Result<f64>;
    async fn sales_summary(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<SalesSummary>;
}

// DTOs
#[derive(Debug, Clone)]
pub struct PurchaseItem {
    pub product_id: String,
    pub quantity: i32,
    pub unit_cost: f64,
    pub suggested_selling_price: Option<f64>,
    pub batch_number: Option<String>,
    pub expiry_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct SalesSummary {
    pub total_sales: f64,
    pub total_cost: f64,
    pub total_profit: f64,
    pub transaction_count: i32,
    pub items_sold: i32,
}
