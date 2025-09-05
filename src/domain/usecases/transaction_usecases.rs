use async_trait::async_trait;
use anyhow::Result;
use crate::domain::entities::{Transaction, PaymentMethod, TransactionStatus};

#[async_trait]
pub trait CreateTransaction {
    async fn execute(&self, cashier_id: String) -> Result<Transaction>;
}

#[async_trait]
pub trait AddTransactionItem {
    async fn execute(&self, transaction_id: String, product_id: String, quantity: i32) -> Result<Transaction>;
}

#[async_trait]
pub trait RemoveTransactionItem {
    async fn execute(&self, transaction_id: String, item_id: String) -> Result<Transaction>;
}

#[async_trait]
pub trait UpdateTransactionItemQuantity {
    async fn execute(&self, transaction_id: String, item_id: String, quantity: i32) -> Result<Transaction>;
}

#[async_trait]
pub trait ApplyTransactionDiscount {
    async fn execute(&self, transaction_id: String, amount: f64) -> Result<Transaction>;
}

#[async_trait]
pub trait ProcessTransactionPayment {
    async fn execute(&self, transaction_id: String, payment_method: PaymentMethod, amount: f64) -> Result<Transaction>;
}

#[async_trait]
pub trait CompleteTransaction {
    async fn execute(&self, transaction_id: String) -> Result<Transaction>;
}

#[async_trait]
pub trait CancelTransaction {
    async fn execute(&self, transaction_id: String) -> Result<Transaction>;
}

#[async_trait]
pub trait GetTransaction {
    async fn by_id(&self, id: String) -> Result<Option<Transaction>>;
    async fn by_reference(&self, reference: String) -> Result<Option<Transaction>>;
    async fn by_cashier(&self, cashier_id: String) -> Result<Vec<Transaction>>;
    async fn by_date_range(&self, start: chrono::DateTime<chrono::Utc>, end: chrono::DateTime<chrono::Utc>) -> Result<Vec<Transaction>>;
    async fn by_status(&self, status: Vec<TransactionStatus>) -> Result<Vec<Transaction>>;
}
