use actix_web::{web, HttpResponse, Result};
use crate::presentation::api::{dto::*, ApiResult, ApiError};
use crate::domain::entities::{Product, User, UserRole};
use crate::domain::usecases::GetProduct;
use crate::database::*;
use crate::application::services::ProductService;
use crate::infrastructure::persistence::{
    SqliteProductRepository, SqliteProductPriceRepository, SqliteProductStockRepository
};
use chrono::Utc;
use uuid::Uuid;
use sqlx::SqlitePool;
use std::sync::Arc;

// Product handlers
pub async fn get_products(
    product_service: web::Data<Arc<ProductService<SqliteProductRepository, SqliteProductPriceRepository, SqliteProductStockRepository>>>
) -> Result<HttpResponse> {
    match product_service.all().await {
        Ok(products) => {
            let api_products: Vec<ApiProduct> = products.into_iter()
                .map(|p| ApiProduct {
                    id: p.id,
                    code: p.code,
                    name: p.name,
                    description: p.description,
                    created_at: p.created_at,
                    updated_at: p.updated_at,
                })
                .collect();
            Ok(HttpResponse::Ok().json(ApiResponse::success(api_products)))
        }
        Err(e) => {
            Ok(HttpResponse::InternalServerError().json(
                ApiResponse::<Vec<ApiProduct>>::error(format!("Service error: {}", e))
            ))
        }
    }
}

pub async fn get_product(
    path: web::Path<String>, 
    product_service: web::Data<Arc<ProductService<SqliteProductRepository, SqliteProductPriceRepository, SqliteProductStockRepository>>>
) -> Result<HttpResponse> {
    let product_id = path.into_inner();
    
    match product_service.by_id(product_id).await {
        Ok(Some(product)) => {
            let api_product = ApiProduct {
                id: product.id,
                code: product.code,
                name: product.name,
                description: product.description,
                created_at: product.created_at,
                updated_at: product.updated_at,
            };
            Ok(HttpResponse::Ok().json(ApiResponse::success(api_product)))
        }
        Ok(None) => {
            Ok(HttpResponse::NotFound().json(
                ApiResponse::<ApiProduct>::error("Product not found".to_string())
            ))
        }
        Err(e) => Ok(HttpResponse::InternalServerError().json(
            ApiResponse::<ApiProduct>::error(format!("Service error: {}", e))
        )),
    }
}

pub async fn create_product(
    product_data: web::Json<CreateProductRequest>, 
    pool: web::Data<SqlitePool>
) -> Result<HttpResponse> {
    // TODO: This should use ProductService::CreateProduct, but we need to modify the DTO
    // to include initial_price or create a separate use case for product creation without price
    let new_product = Product {
        id: Uuid::new_v4().to_string(),
        code: product_data.code.clone(),
        name: product_data.name.clone(),
        description: product_data.description.clone(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    // Validate required fields
    if new_product.name.trim().is_empty() {
        return Ok(HttpResponse::BadRequest().json(
            ApiResponse::<ApiProduct>::error("Product name cannot be empty".to_string())
        ));
    }

    if new_product.code.trim().is_empty() {
        return Ok(HttpResponse::BadRequest().json(
            ApiResponse::<ApiProduct>::error("Product code cannot be empty".to_string())
        ));
    }

    match create_product_db(&pool, &new_product).await {
        Ok(_) => {
            let api_product = ApiProduct {
                id: new_product.id,
                code: new_product.code,
                name: new_product.name,
                description: new_product.description,
                created_at: new_product.created_at,
                updated_at: new_product.updated_at,
            };
            Ok(HttpResponse::Created().json(ApiResponse::success(api_product)))
        }
        Err(e) => {
            Ok(HttpResponse::InternalServerError().json(
                ApiResponse::<ApiProduct>::error(format!("Database error: {}", e))
            ))
        }
    }
}

pub async fn update_product(
    path: web::Path<String>,
    product_data: web::Json<UpdateProductRequest>,
    pool: web::Data<SqlitePool>,
) -> Result<HttpResponse> {
    let product_id = path.into_inner();
    
    // For now, we'll simulate an update
    // In a real implementation, you'd update the database
    let updated_product = ApiProduct {
        id: product_id,
        code: product_data.code.clone(),
        name: product_data.name.clone(),
        description: product_data.description.clone(),
        created_at: Utc::now() - chrono::Duration::days(1), // Simulate existing creation time
        updated_at: Utc::now(),
    };

    Ok(HttpResponse::Ok().json(ApiResponse::success(updated_product)))
}

pub async fn delete_product(path: web::Path<String>, pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    let product_id = path.into_inner();
    
    // For now, we'll just simulate deletion
    // In a real implementation, you'd delete from the database
    Ok(HttpResponse::Ok().json(ApiResponse::<()>::success(())))
}

// Transaction handlers
pub async fn get_transactions() -> Result<HttpResponse> {
    // For now, return empty list
    // In a real implementation, you'd fetch from the database
    let transactions: Vec<ApiTransaction> = vec![];
    Ok(HttpResponse::Ok().json(ApiResponse::success(transactions)))
}

pub async fn create_transaction(transaction_data: web::Json<CreateTransactionRequest>) -> Result<HttpResponse> {
    // For now, simulate transaction creation
    let transaction = ApiTransaction {
        id: Uuid::new_v4().to_string(),
        reference_number: format!("TXN-{}", Uuid::new_v4().to_string()[..8].to_uppercase()),
        subtotal: 100.0, // Calculate from items
        tax: 10.0,
        discount: transaction_data.discount.unwrap_or(0.0),
        total_amount: 110.0 - transaction_data.discount.unwrap_or(0.0),
        payment_method: transaction_data.payment_method.clone(),
        payment_amount: transaction_data.payment_amount,
        change_amount: transaction_data.payment_amount - (110.0 - transaction_data.discount.unwrap_or(0.0)),
        status: "Completed".to_string(),
        notes: transaction_data.notes.clone(),
        cashier_id: "system".to_string(), // Since we disabled auth
        customer_id: None,
        items: transaction_data.items.iter().map(|item| ApiTransactionItem {
            id: Uuid::new_v4().to_string(),
            product_id: item.product_id.clone(),
            product_name: "Sample Product".to_string(), // Would fetch from DB
            quantity: item.quantity,
            unit_price: 50.0, // Would fetch from DB
            subtotal: 50.0 * item.quantity as f64,
        }).collect(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    Ok(HttpResponse::Created().json(ApiResponse::success(transaction)))
}

// Health check
pub async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "timestamp": Utc::now(),
        "service": "Nukar POS API"
    })))
}

// Stock handlers
pub async fn create_stock(data: web::Json<CreateStockRequest>) -> Result<HttpResponse> {
    // For now, return a placeholder response
    // TODO: Implement with proper service layer integration
    Ok(HttpResponse::Created().json(ApiResponse::success(
        "Stock movement created (placeholder implementation)"
    )))
}

pub async fn get_stock_movements(path: web::Path<String>) -> Result<HttpResponse> {
    let _product_id = path.into_inner();
    
    // Placeholder implementation
    let movements: Vec<ApiProductStock> = vec![];
    Ok(HttpResponse::Ok().json(ApiResponse::success(movements)))
}

pub async fn get_expiring_stock(query: web::Query<std::collections::HashMap<String, String>>) -> Result<HttpResponse> {
    let days_ahead = query.get("days").and_then(|d| d.parse::<i32>().ok()).unwrap_or(30);
    
    // Placeholder implementation - in real implementation, this would query the database
    let expiring_stock: Vec<ExpiringStockResponse> = vec![];
    Ok(HttpResponse::Ok().json(ApiResponse::success(expiring_stock)))
}

pub async fn get_expired_stock() -> Result<HttpResponse> {
    // Placeholder implementation
    let expired_stock: Vec<ApiProductStock> = vec![];
    Ok(HttpResponse::Ok().json(ApiResponse::success(expired_stock)))
}

pub async fn get_batch_stock(path: web::Path<String>) -> Result<HttpResponse> {
    let _batch_number = path.into_inner();
    
    // Placeholder implementation
    let batch_stock: Vec<ApiProductStock> = vec![];
    Ok(HttpResponse::Ok().json(ApiResponse::success(batch_stock)))
}
