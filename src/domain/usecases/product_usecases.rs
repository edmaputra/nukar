use async_trait::async_trait;
use anyhow::Result;
use crate::domain::entities::{Product, ProductPrice, ProductStock};

// Product Management Use Cases
#[async_trait]
pub trait CreateProduct: Send + Sync {
    async fn execute(&self, code: String, name: String, description: Option<String>) -> Result<Product>;
}

#[async_trait]
pub trait UpdateProduct: Send + Sync {
    async fn execute(&self, id: String, code: Option<String>, name: Option<String>, description: Option<String>) -> Result<Product>;
}

#[async_trait]
pub trait DeleteProduct: Send + Sync {
    async fn execute(&self, id: String) -> Result<()>;
}

#[async_trait]
pub trait GetProduct: Send + Sync {
    async fn by_id(&self, id: String) -> Result<Option<Product>>;
    async fn by_code(&self, code: String) -> Result<Option<Product>>;
    async fn all(&self) -> Result<Vec<Product>>;
}

// Price Management Use Cases
#[async_trait]
pub trait UpdateProductPrice: Send + Sync {
    async fn execute(&self, product_id: String, new_price: f64) -> Result<ProductPrice>;
}

#[async_trait]
pub trait GetProductPrice: Send + Sync {
    async fn current_price(&self, product_id: String) -> Result<Option<ProductPrice>>;
    async fn price_history(&self, product_id: String) -> Result<Vec<ProductPrice>>;
}

// Stock Management Use Cases
#[async_trait]
pub trait AddStock: Send + Sync {
    async fn execute(&self, product_id: String, quantity: i32, unit_price: f64, notes: Option<String>) -> Result<ProductStock>;
}

#[async_trait]
pub trait RemoveStock: Send + Sync {
    async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock>;
}

#[async_trait]
pub trait AdjustStock: Send + Sync {
    async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock>;
}

#[async_trait]
pub trait GetProductStock: Send + Sync {
    async fn current_stock(&self, product_id: String) -> Result<i32>;
    async fn movement_history(&self, product_id: String) -> Result<Vec<ProductStock>>;
    async fn low_stock(&self, threshold: i32) -> Result<Vec<(Product, i32)>>;
}
