// use async_trait::async_trait;
// use anyhow::Result;

// use crate::domain::{
//     entities::{ProductPrice},
//     repositories::{ProductRepository, ProductPriceRepository},
//     usecases::{UpdateProductPrice, GetProductPrice},
// };

// /// ✅ BETTER: Separate service for pricing concerns
// pub struct ProductPricingService<P: ProductRepository, PP: ProductPriceRepository> {
//     product_repository: P,
//     price_repository: PP,
// }

// impl<P, PP> ProductPricingService<P, PP>
// where
//     P: ProductRepository,
//     PP: ProductPriceRepository,
// {
//     pub fn new(product_repository: P, price_repository: PP) -> Self {
//         Self {
//             product_repository,
//             price_repository,
//         }
//     }
// }

// #[async_trait]
// impl<P, PP> UpdateProductPrice for ProductPricingService<P, PP>
// where
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
// {
//     async fn execute(&self, product_id: String, new_price: f64) -> Result<ProductPrice> {
//         // Validate product exists
//         if self.product_repository.find_by_id(&product_id).await?.is_none() {
//             return Err(anyhow::anyhow!("Product not found"));
//         }
        
//         // Validate price
//         if new_price < 0.0 {
//             return Err(anyhow::anyhow!("Price cannot be negative"));
//         }
        
//         // End the validity of the current price
//         self.price_repository.end_current_price(&product_id).await?;
        
//         // Create new price
//         let price = ProductPrice::new(product_id, new_price);
//         self.price_repository.create(price).await
//     }
// }

// #[async_trait]
// impl<P, PP> GetProductPrice for ProductPricingService<P, PP>
// where
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
// {
//     async fn current_price(&self, product_id: String) -> Result<Option<ProductPrice>> {
//         self.price_repository.find_current_price(&product_id).await
//     }

//     async fn price_history(&self, product_id: String) -> Result<Vec<ProductPrice>> {
//         self.price_repository.find_price_history(&product_id).await
//     }
// }
