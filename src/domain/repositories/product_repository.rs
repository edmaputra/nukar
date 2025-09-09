use async_trait::async_trait;
use crate::domain::entities::{Product, ProductPrice, ProductStock};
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

#[async_trait]
pub trait ProductPriceRepository: Send + Sync {
    async fn create(&self, price: ProductPrice) -> Result<ProductPrice>;
    async fn end_current_price(&self, product_id: &str) -> Result<()>;
    async fn find_current_price(&self, product_id: &str) -> Result<Option<ProductPrice>>;
    async fn find_price_history(&self, product_id: &str) -> Result<Vec<ProductPrice>>;
}

#[async_trait]
pub trait ProductStockRepository: Send + Sync {
    async fn create(&self, stock: ProductStock) -> Result<ProductStock>;
    async fn find_movements(&self, product_id: &str) -> Result<Vec<ProductStock>>;
    async fn get_current_stock(&self, product_id: &str) -> Result<i32>;
    async fn find_low_stock(&self, threshold: i32) -> Result<Vec<(Product, i32)>>;
    async fn find_expiring_stock(&self, days_ahead: i32) -> Result<Vec<ProductStock>>;
    async fn find_expired_stock(&self) -> Result<Vec<ProductStock>>;
    async fn find_by_batch(&self, batch_number: &str) -> Result<Vec<ProductStock>>;
}
