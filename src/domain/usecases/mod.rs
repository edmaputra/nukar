mod product_usecases;
mod user_usecases;
mod transaction_usecases;
mod enhanced_usecases;

pub use product_usecases::{
    CreateProduct, UpdateProduct, DeleteProduct, GetProduct,
    UpdateProductPrice, GetProductPrice,
    AddStock, RemoveStock, AdjustStock, GetProductStock
};
pub use user_usecases::{CreateUser, UpdateUser, DeleteUser, GetUser, AuthenticateUser};
pub use enhanced_usecases::{
    CreatePurchaseTransaction, CompletePurchaseTransaction,
    CreateSaleTransaction, AddSaleItem, CompleteSaleTransaction,
    GetProductBatches, GetAvailableStock,
    CreatePriceRule, GetTransactionAnalytics,
    PurchaseItem, SalesSummary
};
pub use transaction_usecases::{
    CreateTransaction, AddTransactionItem, RemoveTransactionItem, UpdateTransactionItemQuantity,
    ApplyTransactionDiscount, ProcessTransactionPayment, CompleteTransaction, CancelTransaction, GetTransaction
};
