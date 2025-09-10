use async_trait::async_trait;
use crate::domain::entities::Product;
use anyhow::Result;

#[async_trait]
pub trait ProductRepository: Send + Sync {
    async fn create(&self, product: Product) -> Result<Product>;
    async fn update(&self, product: Product) -> Result<Product>;
    async fn delete(&self, id: &str) -> Result<()>;
    async fn find_by_id(&self, id: &str) -> Result<Option<Product>>;
    async fn find_by_code(&self, code: &str) -> Result<Option<Product>>;
    async fn find_all(&self) -> Result<Vec<Product>>;
}
