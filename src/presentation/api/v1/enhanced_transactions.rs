use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use crate::{
    application::services::EnhancedTransactionService,
    domain::{
        repositories::{ProductRepository, EnhancedTransactionRepository, ProductBatchRepository, ProductPriceRuleRepository},
        usecases::{CreatePurchaseTransaction, CompletePurchaseTransaction, CreateSaleTransaction, AddSaleItem, CompleteSaleTransaction, PurchaseItem},
        entities::enhanced_transaction::{Transaction, ProductBatch, PaymentMethod}
    },
    presentation::api::{dto::ApiResponse, error::ApiError},
};

// DTOs
#[derive(Debug, Serialize, Deserialize)]
pub struct CreatePurchaseTransactionRequest {
    pub user_id: String,
    pub supplier_id: Option<String>,
    pub items: Vec<CreatePurchaseItemRequest>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreatePurchaseItemRequest {
    pub product_id: String,
    pub quantity: i32,
    pub unit_cost: f64,
    pub suggested_selling_price: Option<f64>,
    pub batch_number: Option<String>,
    pub expiry_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSaleTransactionRequest {
    pub cashier_id: String,
    pub customer_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddSaleItemRequest {
    pub product_id: String,
    pub quantity: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompleteSaleTransactionRequest {
    pub payment_method: String,
    pub payment_amount: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiTransaction {
    pub id: String,
    pub reference_number: String,
    pub transaction_type: String,
    pub subtotal: f64,
    pub tax: f64,
    pub discount: f64,
    pub total_amount: f64,
    pub payment_method: Option<String>,
    pub payment_amount: f64,
    pub change_amount: f64,
    pub status: String,
    pub notes: Option<String>,
    pub user_id: String,
    pub customer_id: Option<String>,
    pub supplier_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiBatch {
    pub id: String,
    pub product_id: String,
    pub batch_number: String,
    pub quantity_received: i32,
    pub quantity_remaining: i32,
    pub unit_cost: f64,
    pub suggested_selling_price: f64,
    pub expiry_date: Option<DateTime<Utc>>,
    pub supplier_id: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl From<Transaction> for ApiTransaction {
    fn from(transaction: Transaction) -> Self {
        Self {
            id: transaction.id,
            reference_number: transaction.reference_number,
            transaction_type: format!("{:?}", transaction.transaction_type),
            subtotal: transaction.subtotal,
            tax: transaction.tax,
            discount: transaction.discount,
            total_amount: transaction.total_amount,
            payment_method: transaction.payment_method.map(|pm| format!("{:?}", pm)),
            payment_amount: transaction.payment_amount,
            change_amount: transaction.change_amount,
            status: format!("{:?}", transaction.status),
            notes: transaction.notes,
            user_id: transaction.user_id,
            customer_id: transaction.customer_id,
            supplier_id: transaction.supplier_id,
            created_at: transaction.created_at,
            updated_at: transaction.updated_at,
        }
    }
}

impl From<ProductBatch> for ApiBatch {
    fn from(batch: ProductBatch) -> Self {
        Self {
            id: batch.id,
            product_id: batch.product_id,
            batch_number: batch.batch_number,
            quantity_received: batch.quantity_received,
            quantity_remaining: batch.quantity_remaining,
            unit_cost: batch.unit_cost,
            suggested_selling_price: batch.suggested_selling_price,
            expiry_date: batch.expiry_date,
            supplier_id: batch.supplier_id,
            is_active: batch.is_active,
            created_at: batch.created_at,
        }
    }
}

// Handlers
pub async fn create_purchase_transaction<P, T, B, PR>(
    service: web::Data<EnhancedTransactionService<P, T, B, PR>>,
    request: web::Json<CreatePurchaseTransactionRequest>,
) -> Result<HttpResponse, ApiError>
where
    P: ProductRepository + 'static,
    T: EnhancedTransactionRepository + 'static,
    B: ProductBatchRepository + 'static,
    PR: ProductPriceRuleRepository + 'static,
{
    let items: Vec<PurchaseItem> = request.items.iter().map(|item| PurchaseItem {
        product_id: item.product_id.clone(),
        quantity: item.quantity,
        unit_cost: item.unit_cost,
        suggested_selling_price: item.suggested_selling_price,
        batch_number: item.batch_number.clone(),
        expiry_date: item.expiry_date,
    }).collect();

    match service.execute(request.user_id.clone(), request.supplier_id.clone(), items).await {
        Ok(transaction) => {
            let api_transaction = ApiTransaction::from(transaction);
            Ok(HttpResponse::Created().json(ApiResponse::success(api_transaction)))
        }
        Err(e) => Err(ApiError::BadRequest(e.to_string())),
    }
}

pub async fn complete_purchase_transaction<P, T, B, PR>(
    service: web::Data<EnhancedTransactionService<P, T, B, PR>>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError>
where
    P: ProductRepository + 'static,
    T: EnhancedTransactionRepository + 'static,
    B: ProductBatchRepository + 'static,
    PR: ProductPriceRuleRepository + 'static,
{
    let transaction_id = path.into_inner();
    
    match service.execute(transaction_id).await {
        Ok(transaction) => {
            let api_transaction = ApiTransaction::from(transaction);
            Ok(HttpResponse::Ok().json(ApiResponse::success(api_transaction)))
        }
        Err(e) => Err(ApiError::BadRequest(e.to_string())),
    }
}

pub async fn create_sale_transaction<P, T, B, PR>(
    service: web::Data<EnhancedTransactionService<P, T, B, PR>>,
    request: web::Json<CreateSaleTransactionRequest>,
) -> Result<HttpResponse, ApiError>
where
    P: ProductRepository + 'static,
    T: EnhancedTransactionRepository + 'static,
    B: ProductBatchRepository + 'static,
    PR: ProductPriceRuleRepository + 'static,
{
    match service.execute(request.cashier_id.clone(), request.customer_id.clone()).await {
        Ok(transaction) => {
            let api_transaction = ApiTransaction::from(transaction);
            Ok(HttpResponse::Created().json(ApiResponse::success(api_transaction)))
        }
        Err(e) => Err(ApiError::BadRequest(e.to_string())),
    }
}

pub async fn add_sale_item<P, T, B, PR>(
    service: web::Data<EnhancedTransactionService<P, T, B, PR>>,
    path: web::Path<String>,
    request: web::Json<AddSaleItemRequest>,
) -> Result<HttpResponse, ApiError>
where
    P: ProductRepository + 'static,
    T: EnhancedTransactionRepository + 'static,
    B: ProductBatchRepository + 'static,
    PR: ProductPriceRuleRepository + 'static,
{
    let transaction_id = path.into_inner();
    
    match service.execute(transaction_id, request.product_id.clone(), request.quantity).await {
        Ok(transaction) => {
            let api_transaction = ApiTransaction::from(transaction);
            Ok(HttpResponse::Ok().json(ApiResponse::success(api_transaction)))
        }
        Err(e) => Err(ApiError::BadRequest(e.to_string())),
    }
}

pub async fn get_product_batches<P, T, B, PR>(
    service: web::Data<EnhancedTransactionService<P, T, B, PR>>,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError>
where
    P: ProductRepository + 'static,
    T: EnhancedTransactionRepository + 'static,
    B: ProductBatchRepository + 'static,
    PR: ProductPriceRuleRepository + 'static,
{
    let product_id = path.into_inner();
    
    match service.by_product(product_id).await {
        Ok(batches) => {
            let api_batches: Vec<ApiBatch> = batches.into_iter().map(ApiBatch::from).collect();
            Ok(HttpResponse::Ok().json(ApiResponse::success(api_batches)))
        }
        Err(e) => Err(ApiError::BadRequest(e.to_string())),
    }
}

fn parse_payment_method(method: &str) -> Result<PaymentMethod, ApiError> {
    match method {
        "Cash" => Ok(PaymentMethod::Cash),
        "CreditCard" => Ok(PaymentMethod::CreditCard),
        "DebitCard" => Ok(PaymentMethod::DebitCard),
        "DigitalWallet" => Ok(PaymentMethod::DigitalWallet),
        "BankTransfer" => Ok(PaymentMethod::BankTransfer),
        "Credit" => Ok(PaymentMethod::Credit),
        _ => Err(ApiError::BadRequest("Invalid payment method".to_string())),
    }
}
