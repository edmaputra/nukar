// use async_trait::async_trait;
// use anyhow::Result;

// use crate::domain::{
//     entities::{Product, ProductStock, StockMovementType},
//     repositories::{ProductRepository, ProductPriceRepository, ProductStockRepository},
//     usecases::{AddStock, RemoveStock, AdjustStock, GetProductStock},
// };

// /// ✅ BETTER: Separate service for inventory/stock concerns
// pub struct ProductInventoryService<P: ProductRepository, PP: ProductPriceRepository, PS: ProductStockRepository> {
//     product_repository: P,
//     price_repository: PP,
//     stock_repository: PS,
// }

// impl<P, PP, PS> ProductInventoryService<P, PP, PS>
// where
//     P: ProductRepository,
//     PP: ProductPriceRepository,
//     PS: ProductStockRepository,
// {
//     pub fn new(product_repository: P, price_repository: PP, stock_repository: PS) -> Self {
//         Self {
//             product_repository,
//             price_repository,
//             stock_repository,
//         }
//     }
// }

// #[async_trait]
// impl<P, PP, PS> AddStock for ProductInventoryService<P, PP, PS>
// where
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, product_id: String, quantity: i32, unit_price: f64, notes: Option<String>) -> Result<ProductStock> {
//         // Validate product exists
//         if self.product_repository.find_by_id(&product_id).await?.is_none() {
//             return Err(anyhow::anyhow!("Product not found"));
//         }
        
//         // Validate inputs
//         if quantity <= 0 {
//             return Err(anyhow::anyhow!("Quantity must be positive"));
//         }
        
//         if unit_price < 0.0 {
//             return Err(anyhow::anyhow!("Unit price cannot be negative"));
//         }
        
//         let stock = ProductStock::new_simple(
//             product_id,
//             quantity,
//             unit_price,
//             StockMovementType::StockIn,
//             notes,
//         );
//         self.stock_repository.create(stock).await
//     }
// }

// #[async_trait]
// impl<P, PP, PS> RemoveStock for ProductInventoryService<P, PP, PS>
// where
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock> {
//         // Validate product exists
//         if self.product_repository.find_by_id(&product_id).await?.is_none() {
//             return Err(anyhow::anyhow!("Product not found"));
//         }
        
//         // Validate quantity
//         if quantity <= 0 {
//             return Err(anyhow::anyhow!("Quantity must be positive"));
//         }
        
//         // Check if sufficient stock available
//         let current_stock = self.stock_repository.get_current_stock(&product_id).await?;
//         if current_stock < quantity {
//             return Err(anyhow::anyhow!("Insufficient stock. Available: {}, Requested: {}", current_stock, quantity));
//         }
        
//         let current_price = self.price_repository
//             .find_current_price(&product_id)
//             .await?
//             .ok_or_else(|| anyhow::anyhow!("No price found for product"))?;

//         let stock = ProductStock::new_simple(
//             product_id,
//             quantity,
//             current_price.price,
//             StockMovementType::StockOut,
//             notes,
//         );
//         self.stock_repository.create(stock).await
//     }
// }

// #[async_trait]
// impl<P, PP, PS> AdjustStock for ProductInventoryService<P, PP, PS>
// where
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, product_id: String, quantity: i32, notes: Option<String>) -> Result<ProductStock> {
//         // Validate product exists
//         if self.product_repository.find_by_id(&product_id).await?.is_none() {
//             return Err(anyhow::anyhow!("Product not found"));
//         }
        
//         if quantity == 0 {
//             return Err(anyhow::anyhow!("Adjustment quantity cannot be zero"));
//         }
        
//         let current_price = self.price_repository
//             .find_current_price(&product_id)
//             .await?
//             .ok_or_else(|| anyhow::anyhow!("No price found for product"))?;

//         let stock = ProductStock::new_simple(
//             product_id,
//             quantity,
//             current_price.price,
//             StockMovementType::Adjustment,
//             notes,
//         );
//         self.stock_repository.create(stock).await
//     }
// }

// #[async_trait]
// impl<P, PP, PS> GetProductStock for ProductInventoryService<P, PP, PS>
// where
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn current_stock(&self, product_id: String) -> Result<i32> {
//         self.stock_repository.get_current_stock(&product_id).await
//     }

//     async fn movement_history(&self, product_id: String) -> Result<Vec<ProductStock>> {
//         self.stock_repository.find_movements(&product_id).await
//     }

//     async fn low_stock(&self, threshold: i32) -> Result<Vec<(Product, i32)>> {
//         if threshold < 0 {
//             return Err(anyhow::anyhow!("Threshold cannot be negative"));
//         }
//         self.stock_repository.find_low_stock(threshold).await
//     }
// }
