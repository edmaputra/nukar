// use async_trait::async_trait;
// use anyhow::Result;

// use crate::domain::{
//     entities::{Transaction, PaymentMethod, TransactionStatus, ProductStock, StockMovementType},
//     repositories::{TransactionRepository, ProductRepository, ProductPriceRepository, ProductStockRepository},
//     usecases::*,
// };

// pub struct TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository,
//     P: ProductRepository,
//     PP: ProductPriceRepository,
//     PS: ProductStockRepository,
// {
//     transaction_repository: T,
//     product_repository: P,
//     price_repository: PP,
//     stock_repository: PS,
// }

// impl<T, P, PP, PS> TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository,
//     P: ProductRepository,
//     PP: ProductPriceRepository,
//     PS: ProductStockRepository,
// {
//     pub fn new(
//         transaction_repository: T,
//         product_repository: P,
//         price_repository: PP,
//         stock_repository: PS,
//     ) -> Self {
//         Self {
//             transaction_repository,
//             product_repository,
//             price_repository,
//             stock_repository,
//         }
//     }

//     async fn ensure_product_exists(&self, product_id: &str) -> Result<()> {
//         if self.product_repository.find_by_id(product_id).await?.is_none() {
//             return Err(anyhow::anyhow!("Product not found"));
//         }
//         Ok(())
//     }

//     async fn ensure_sufficient_stock(&self, product_id: &str, quantity: i32) -> Result<()> {
//         let current_stock = self.stock_repository.get_current_stock(product_id).await?;
//         if current_stock < quantity {
//             return Err(anyhow::anyhow!("Insufficient stock"));
//         }
//         Ok(())
//     }

//     async fn get_current_price(&self, product_id: &str) -> Result<f64> {
//         let price = self.price_repository.find_current_price(product_id).await?
//             .ok_or_else(|| anyhow::anyhow!("No price found for product"))?;
//         Ok(price.price)
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> CreateTransaction for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, cashier_id: String) -> Result<Transaction> {
//         // Check if cashier already has an active transaction
//         if let Some(_active) = self.transaction_repository.find_active_by_cashier(&cashier_id).await? {
//             return Err(anyhow::anyhow!("Cashier already has an active transaction"));
//         }

//         let transaction = Transaction::new(cashier_id);
//         self.transaction_repository.create(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> AddTransactionItem for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String, product_id: String, quantity: i32) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         self.ensure_product_exists(&product_id).await?;
//         self.ensure_sufficient_stock(&product_id, quantity).await?;
//         let price = self.get_current_price(&product_id).await?;

//         transaction.add_item(product_id, quantity, price).map_err(|e| anyhow::Error::msg(e))?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> RemoveTransactionItem for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String, item_id: String) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         transaction.remove_item(&item_id).map_err(|e| anyhow::Error::msg(e))?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> UpdateTransactionItemQuantity for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String, item_id: String, quantity: i32) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         if let Some(item) = transaction.items.iter().find(|i| i.id == item_id) {
//             self.ensure_sufficient_stock(&item.product_id, quantity).await?;
//         }

//         transaction.update_item_quantity(&item_id, quantity).map_err(|e| anyhow::Error::msg(e))?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> ApplyTransactionDiscount for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String, amount: f64) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         transaction.apply_discount(amount).map_err(|e| anyhow::Error::msg(e))?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> ProcessTransactionPayment for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String, payment_method: PaymentMethod, amount: f64) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         transaction.process_payment(payment_method, amount).map_err(|e| anyhow::Error::msg(e))?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> CompleteTransaction for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         // Create stock movement for each item
//         for item in &transaction.items {
//             self.stock_repository.create(ProductStock::new_simple(
//                 item.product_id.clone(),
//                 item.quantity,
//                 item.price_at_time,
//                 StockMovementType::StockOut,
//                 Some(format!("Sale: {}", transaction.reference_number)),
//             )).await?;
//         }

//         transaction.complete().map_err(|e| anyhow::Error::msg(e))?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> CancelTransaction for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn execute(&self, transaction_id: String) -> Result<Transaction> {
//         let mut transaction = self.transaction_repository.find_by_id(&transaction_id).await?
//             .ok_or_else(|| anyhow::anyhow!("Transaction not found"))?;

//         transaction.cancel().map_err(|e| anyhow::Error::msg(e))?;
//         self.transaction_repository.update(transaction).await
//     }
// }

// #[async_trait]
// impl<T, P, PP, PS> GetTransaction for TransactionService<T, P, PP, PS>
// where
//     T: TransactionRepository + Send + Sync,
//     P: ProductRepository + Send + Sync,
//     PP: ProductPriceRepository + Send + Sync,
//     PS: ProductStockRepository + Send + Sync,
// {
//     async fn by_id(&self, id: String) -> Result<Option<Transaction>> {
//         self.transaction_repository.find_by_id(&id).await
//     }

//     async fn by_reference(&self, reference: String) -> Result<Option<Transaction>> {
//         self.transaction_repository.find_by_reference(&reference).await
//     }

//     async fn by_cashier(&self, cashier_id: String) -> Result<Vec<Transaction>> {
//         self.transaction_repository.find_by_cashier(&cashier_id).await
//     }

//     async fn by_date_range(&self, start: chrono::DateTime<chrono::Utc>, end: chrono::DateTime<chrono::Utc>) -> Result<Vec<Transaction>> {
//         self.transaction_repository.find_by_date_range(start, end).await
//     }

//     async fn by_status(&self, status: Vec<TransactionStatus>) -> Result<Vec<Transaction>> {
//         self.transaction_repository.find_by_status(&status).await
//     }
// }
