use async_trait::async_trait;
use crate::domain::entities::{Transaction, TransactionStatus};
use anyhow::Result;

#[async_trait]
pub trait TransactionRepository {
    async fn create(&self, transaction: Transaction) -> Result<Transaction>;
    async fn update(&self, transaction: Transaction) -> Result<Transaction>;
    async fn delete(&self, id: &str) -> Result<()>;
    async fn find_by_id(&self, id: &str) -> Result<Option<Transaction>>;
    async fn find_by_reference(&self, reference: &str) -> Result<Option<Transaction>>;
    async fn find_by_cashier(&self, cashier_id: &str) -> Result<Vec<Transaction>>;
    async fn find_by_date_range(
        &self,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>
    ) -> Result<Vec<Transaction>>;
    async fn find_by_status(&self, status: &[TransactionStatus]) -> Result<Vec<Transaction>>;
    async fn find_active_by_cashier(&self, cashier_id: &str) -> Result<Option<Transaction>>;
}
