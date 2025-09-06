use async_trait::async_trait;
use anyhow::Result;

use crate::domain::{
    entities::{Product, ProductPrice, ProductStock, StockMovementType},
    repositories::{ProductRepository, ProductPriceRepository, ProductStockRepository},
    usecases::*,
};

pub struct ProductService<P: ProductRepository, PP: ProductPriceRepository, PS: ProductStockRepository> {
    product_repository: P,
    price_repository: PP,
    stock_repository: PS,
}

impl<P, PP, PS> ProductService<P, PP, PS>
where
    P: ProductRepository,
    PP: ProductPriceRepository,
    PS: ProductStockRepository,
{
    pub fn new(product_repository: P, price_repository: PP, stock_repository: PS) -> Self {
        Self {
            product_repository,
            price_repository,
            stock_repository,
        }
    }
}

// Product Management Implementations
#[async_trait]
impl<P, PP, PS> CreateProduct for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn execute(&self, code: String, name: String, description: Option<String>, initial_price: f64) -> Result<(Product, ProductPrice)> {
        let product = Product::new(code, name, description);
        let created_product = self.product_repository.create(product).await?;
        
        let price = ProductPrice::new(created_product.id.clone(), initial_price);
        let created_price = self.price_repository.create(price).await?;
        
        Ok((created_product, created_price))
    }
}

#[async_trait]
impl<P, PP, PS> UpdateProduct for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn execute(&self, id: String, code: Option<String>, name: Option<String>, description: Option<String>) -> Result<Product> {
        let mut product = self.product_repository.find_by_id(&id).await?
            .ok_or_else(|| anyhow::anyhow!("Product not found"))?;
        
        if let Some(code) = code {
            product.code = code;
        }
        if let Some(name) = name {
            product.name = name;
        }
        product.description = description;
        product.updated_at = chrono::Utc::now();

        self.product_repository.update(product).await
    }
}

#[async_trait]
impl<P, PP, PS> DeleteProduct for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn execute(&self, id: String) -> Result<()> {
        self.product_repository.delete(&id).await
    }
}

#[async_trait]
impl<P, PP, PS> GetProduct for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn by_id(&self, id: String) -> Result<Option<Product>> {
        self.product_repository.find_by_id(&id).await
    }

    async fn by_code(&self, code: String) -> Result<Option<Product>> {
        self.product_repository.find_by_code(&code).await
    }

    async fn all(&self) -> Result<Vec<Product>> {
        self.product_repository.find_all().await
    }
}

// Price Management Implementations
#[async_trait]
impl<P, PP, PS> UpdateProductPrice for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn execute(&self, product_id: String, new_price: f64) -> Result<ProductPrice> {
        // End the validity of the current price
        self.price_repository.end_current_price(&product_id).await?;
        
        // Create new price
        let price = ProductPrice::new(product_id, new_price);
        self.price_repository.create(price).await
    }
}

#[async_trait]
impl<P, PP, PS> GetProductPrice for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn current_price(&self, product_id: String) -> Result<Option<ProductPrice>> {
        self.price_repository.find_current_price(&product_id).await
    }

    async fn price_history(&self, product_id: String) -> Result<Vec<ProductPrice>> {
        self.price_repository.find_price_history(&product_id).await
    }
}

// Stock Management Implementations
#[async_trait]
impl<P, PP, PS> AddStock for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn execute(&self, product_id: String, quantity: i32, unit_price: f64, notes: Option<String>) -> Result<ProductStock> {
        let stock = ProductStock::new_simple(
            product_id,
            quantity,
            unit_price,
            StockMovementType::StockIn,
            notes,
        );
        self.stock_repository.create(stock).await
    }
}

#[async_trait]
impl<P, PP, PS> RemoveStock for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock> {
        let current_price = self.price_repository
            .find_current_price(&product_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("No price found for product"))?;

        let stock = ProductStock::new_simple(
            product_id,
            quantity,
            current_price.price,
            StockMovementType::StockOut,
            notes,
        );
        self.stock_repository.create(stock).await
    }
}

#[async_trait]
impl<P, PP, PS> AdjustStock for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock> {
        let current_price = self.price_repository
            .find_current_price(&product_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("No price found for product"))?;

        let stock = ProductStock::new_simple(
            product_id,
            quantity,
            current_price.price,
            StockMovementType::Adjustment,
            notes,
        );
        self.stock_repository.create(stock).await
    }
}

#[async_trait]
impl<P, PP, PS> GetProductStock for ProductService<P, PP, PS>
where
    P: ProductRepository + Send + Sync,
    PP: ProductPriceRepository + Send + Sync,
    PS: ProductStockRepository + Send + Sync,
{
    async fn current_stock(&self, product_id: String) -> Result<i32> {
        self.stock_repository.get_current_stock(&product_id).await
    }

    async fn movement_history(&self, product_id: String) -> Result<Vec<ProductStock>> {
        self.stock_repository.find_movements(&product_id).await
    }

    async fn low_stock(&self, threshold: i32) -> Result<Vec<(Product, i32)>> {
        self.stock_repository.find_low_stock(threshold).await
    }
}
