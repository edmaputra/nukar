use async_trait::async_trait;
use anyhow::Result;
use crate::domain::entities::{Product, ProductPrice, ProductStock, StockMovementType};

// Product Management Use Cases
#[async_trait]
pub trait CreateProduct {
    async fn execute(&self, code: String, name: String, description: Option<String>, initial_price: f64) -> Result<(Product, ProductPrice)>;
}

#[async_trait]
pub trait UpdateProduct {
    async fn execute(&self, id: String, code: Option<String>, name: Option<String>, description: Option<String>) -> Result<Product>;
}

#[async_trait]
pub trait DeleteProduct {
    async fn execute(&self, id: String) -> Result<()>;
}

#[async_trait]
pub trait GetProduct {
    async fn by_id(&self, id: String) -> Result<Option<Product>>;
    async fn by_code(&self, code: String) -> Result<Option<Product>>;
    async fn all(&self) -> Result<Vec<Product>>;
}

// Price Management Use Cases
#[async_trait]
pub trait UpdateProductPrice {
    async fn execute(&self, product_id: String, new_price: f64) -> Result<ProductPrice>;
}

#[async_trait]
pub trait GetProductPrice {
    async fn current_price(&self, product_id: String) -> Result<Option<ProductPrice>>;
    async fn price_history(&self, product_id: String) -> Result<Vec<ProductPrice>>;
}

// Stock Management Use Cases
#[async_trait]
pub trait AddStock {
    async fn execute(&self, product_id: String, quantity: i32, unit_price: f64, notes: Option<String>) -> Result<ProductStock>;
}

#[async_trait]
pub trait RemoveStock {
    async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock>;
}

#[async_trait]
pub trait AdjustStock {
    async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock>;
}

#[async_trait]
pub trait GetProductStock {
    async fn current_stock(&self, product_id: String) -> Result<i32>;
    async fn movement_history(&self, product_id: String) -> Result<Vec<ProductStock>>;
    async fn low_stock(&self, threshold: i32) -> Result<Vec<(Product, i32)>>;
}
