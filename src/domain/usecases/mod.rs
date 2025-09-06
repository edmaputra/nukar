mod product_usecases;
mod user_usecases;
mod transaction_usecases;

pub use product_usecases::{
    CreateProduct, UpdateProduct, DeleteProduct, GetProduct,
    UpdateProductPrice, GetProductPrice,
    AddStock, RemoveStock, AdjustStock, GetProductStock
};
pub use user_usecases::{CreateUser, UpdateUser, DeleteUser, GetUser, AuthenticateUser};
pub use transaction_usecases::{
    CreateTransaction, AddTransactionItem, RemoveTransactionItem, UpdateTransactionItemQuantity,
    ApplyTransactionDiscount, ProcessTransactionPayment, CompleteTransaction, CancelTransaction, GetTransaction
};
