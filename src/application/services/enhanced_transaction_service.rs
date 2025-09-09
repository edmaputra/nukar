// use async_trait::async_trait;
// use anyhow::Result;
// use chrono::{DateTime, Utc};

// use crate::domain::{
//     entities::{
//         Product,
//         enhanced_transaction::{
//             Transaction, TransactionType, ProductBatch, ProductPriceRule, 
//             PriceType, PaymentMethod
//         }
//     },
//     repositories::{
//         ProductRepository, EnhancedTransactionRepository, ProductBatchRepository, 
//         ProductPriceRuleRepository
//     },
//     usecases::{
//         CreatePurchaseTransaction, CompletePurchaseTransaction,
//         CreateSaleTransaction, AddSaleItem, CompleteSaleTransaction,
//         GetProductBatches, GetAvailableStock, CreatePriceRule,
//         GetTransactionAnalytics, PurchaseItem, SalesSummary
//     },
// };

// pub struct EnhancedTransactionService<
//     P: ProductRepository,
//     T: EnhancedTransactionRepository,
//     B: ProductBatchRepository,
//     PR: ProductPriceRuleRepository,
// > {
//     product_repository: P,
//     transaction_repository: T,
//     batch_repository: B,
//     price_rule_repository: PR,
// }

// impl<P, T, B, PR> EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository,
//     T: EnhancedTransactionRepository,
//     B: ProductBatchRepository,
//     PR: ProductPriceRuleRepository,
// {
//     pub fn new(
//         product_repository: P,
//         transaction_repository: T,
//         batch_repository: B,
//         price_rule_repository: PR,
//     ) -> Self {
//         Self {
//             product_repository,
//             transaction_repository,
//             batch_repository,
//             price_rule_repository,
//         }
//     }
// }

// // Purchase Transaction Implementations
// #[async_trait]
// impl<P, T, B, PR> CreatePurchaseTransaction for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn execute(
//         &self,
//         user_id: String,
//         supplier_id: Option<String>,
//         items: Vec<PurchaseItem>,
//     ) -> Result<Transaction> {
//         let mut transaction = Transaction::new_purchase(user_id, supplier_id.clone());

//         for item in items {
//             // Verify product exists
//             let _product = self.product_repository.find_by_id(&item.product_id).await?
//                 .ok_or_else(|| anyhow::anyhow!("Product not found: {}", item.product_id))?;

//             transaction.add_purchase_item(
//                 item.product_id,
//                 item.quantity,
//                 item.unit_cost,
//                 item.suggested_selling_price,
//                 item.batch_number,
//                 item.expiry_date,
//             )?;
//         }

//         self.transaction_repository.create(transaction).await
//     }
// }

// #[async_trait]
// impl<P, T, B, PR> CompletePurchaseTransaction for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         if transaction.transaction_type != TransactionType::In {
//             return Err(anyhow::anyhow!("Not a purchase transaction"));
//         }

//         // Complete the transaction
//         transaction.complete()?;
//         let completed_transaction = self.transaction_repository.update(transaction).await?;

//         // Create batches for each item
//         for item in &completed_transaction.items {
//             let batch = ProductBatch::from_purchase_item(item, completed_transaction.supplier_id.clone());
//             self.batch_repository.create(batch).await?;
//         }

//         Ok(completed_transaction)
//     }
// }

// // Sale Transaction Implementations
// #[async_trait]
// impl<P, T, B, PR> CreateSaleTransaction for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn execute(
//         &self,
//         cashier_id: String,
//         customer_id: Option<String>,
//     ) -> Result<Transaction> {
//         let transaction = Transaction::new_sale(cashier_id, customer_id);
//         self.transaction_repository.create(transaction).await
//     }
// }

// #[async_trait]
// impl<P, T, B, PR> AddSaleItem for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn execute(
//         &self,
//         transaction_id: String,
//         product_id: String,
//         quantity: i32,
//     ) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         if transaction.transaction_type != TransactionType::Out {
//             return Err(anyhow::anyhow!("Not a sale transaction"));
//         }

//         // Check available stock
//         let available_stock = self.batch_repository.get_available_stock(&product_id).await?;
//         if available_stock < quantity {
//             return Err(anyhow::anyhow!("Insufficient stock. Available: {}, Required: {}", available_stock, quantity));
//         }

//         // Get current selling price
//         let selling_price = self.calculate_selling_price(&product_id).await?;

//         transaction.add_sale_item(product_id, quantity, selling_price)?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<P, T, B, PR> CompleteSaleTransaction for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn execute(
//         &self,
//         transaction_id: String,
//         payment_method: PaymentMethod,
//         payment_amount: f64,
//     ) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         if transaction.transaction_type != TransactionType::Out {
//             return Err(anyhow::anyhow!("Not a sale transaction"));
//         }

//         // Process payment
//         transaction.process_payment(payment_method, payment_amount)?;
//         transaction.complete()?;

//         // Reduce stock using FIFO
//         for item in &transaction.items {
//             let batches_to_reduce = self.batch_repository
//                 .get_fifo_batches(&item.product_id, item.quantity).await?;

//             for (mut batch, qty_to_reduce) in batches_to_reduce {
//                 batch.reduce_quantity(qty_to_reduce)?;
//                 self.batch_repository.update(batch).await?;
//             }
//         }

//         self.transaction_repository.update(transaction).await
//     }
// }

// // Batch Management Implementations
// #[async_trait]
// impl<P, T, B, PR> GetProductBatches for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn by_product(&self, product_id: String) -> Result<Vec<ProductBatch>> {
//         self.batch_repository.find_by_product(&product_id).await
//     }

//     async fn active_batches(&self, product_id: String) -> Result<Vec<ProductBatch>> {
//         self.batch_repository.find_active_by_product(&product_id).await
//     }

//     async fn expiring_soon(&self, days: i32) -> Result<Vec<ProductBatch>> {
//         self.batch_repository.find_expiring_soon(days).await
//     }

//     async fn expired_batches(&self) -> Result<Vec<ProductBatch>> {
//         self.batch_repository.find_expired().await
//     }
// }

// #[async_trait]
// impl<P, T, B, PR> GetAvailableStock for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn execute(&self, product_id: String) -> Result<i32> {
//         self.batch_repository.get_available_stock(&product_id).await
//     }
// }

// // Price Management Implementations
// #[async_trait]
// impl<P, T, B, PR> CreatePriceRule for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn execute(
//         &self,
//         product_id: String,
//         price_type: PriceType,
//         markup_percentage: Option<f64>,
//         fixed_price: Option<f64>,
//     ) -> Result<ProductPriceRule> {
//         // End current rule
//         self.price_rule_repository.end_current_rule(&product_id).await?;

//         // Create new rule
//         let rule = ProductPriceRule {
//             id: uuid::Uuid::new_v4().to_string(),
//             product_id,
//             price_type,
//             markup_percentage,
//             fixed_price,
//             effective_from: Utc::now(),
//             effective_to: None,
//             created_at: Utc::now(),
//         };

//         self.price_rule_repository.create(rule).await
//     }
// }

// // Analytics Implementation
// #[async_trait]
// impl<P, T, B, PR> GetTransactionAnalytics for EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn profit_by_product(&self, product_id: String, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<f64> {
//         // This would require more complex queries to calculate profit
//         // For now, return 0.0 as placeholder
//         Ok(0.0)
//     }

//     async fn inventory_value(&self) -> Result<f64> {
//         // Calculate total inventory value based on cost
//         // This would sum all active batches * their cost
//         Ok(0.0)
//     }

//     async fn sales_summary(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<SalesSummary> {
//         // Calculate sales summary for the period
//         Ok(SalesSummary {
//             total_sales: 0.0,
//             total_cost: 0.0,
//             total_profit: 0.0,
//             transaction_count: 0,
//             items_sold: 0,
//         })
//     }
// }

// // Helper methods
// impl<P, T, B, PR> EnhancedTransactionService<P, T, B, PR>
// where
//     P: ProductRepository + Send + Sync,
//     T: EnhancedTransactionRepository + Send + Sync,
//     B: ProductBatchRepository + Send + Sync,
//     PR: ProductPriceRuleRepository + Send + Sync,
// {
//     async fn calculate_selling_price(&self, product_id: &str) -> Result<f64> {
//         // Get current price rule
//         if let Some(rule) = self.price_rule_repository.find_current_rule(product_id).await? {
//             match rule.price_type {
//                 PriceType::Fixed => {
//                     rule.fixed_price.ok_or_else(|| anyhow::anyhow!("Fixed price not set"))
//                 }
//                 PriceType::MarkupBased => {
//                     // Get average cost from active batches
//                     let batches = self.batch_repository.find_active_by_product(product_id).await?;
//                     if batches.is_empty() {
//                         return Err(anyhow::anyhow!("No active batches found for markup calculation"));
//                     }

//                     let avg_cost: f64 = batches.iter().map(|b| b.unit_cost).sum::<f64>() / batches.len() as f64;
//                     let markup = rule.markup_percentage.unwrap_or(0.3); // 30% default
//                     Ok(avg_cost * (1.0 + markup))
//                 }
//                 PriceType::BatchSpecific => {
//                     // Use the suggested price from the oldest batch
//                     let batches = self.batch_repository.find_active_by_product(product_id).await?;
//                     if let Some(batch) = batches.first() {
//                         Ok(batch.suggested_selling_price)
//                     } else {
//                         Err(anyhow::anyhow!("No active batches found"))
//                     }
//                 }
//             }
//         } else {
//             // No price rule, use average suggested price from batches
//             let batches = self.batch_repository.find_active_by_product(product_id).await?;
//             if batches.is_empty() {
//                 return Err(anyhow::anyhow!("No price rule and no active batches found"));
//             }

//             let avg_price: f64 = batches.iter().map(|b| b.suggested_selling_price).sum::<f64>() / batches.len() as f64;
//             Ok(avg_price)
//         }
//     }
// }
