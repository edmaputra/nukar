use actix_web::{web, HttpResponse, Result};
use std::sync::Arc;

use crate::presentation::api::{dto::*, error::ApiError};
use crate::domain::usecases::CreateProduct;

pub async fn get_all_products(
    get_product_use_case: web::Data<Arc<dyn crate::domain::usecases::GetProduct>>,
) -> Result<HttpResponse, ApiError> {
    match get_product_use_case.all().await {
        Ok(products) => {
            let api_products: Vec<ApiProduct> = products
                .into_iter()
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
        Err(e) => Err(ApiError::InternalError(e.to_string())),
    }
}

pub async fn get_product(
    path: web::Path<String>,
    get_product_use_case: web::Data<Arc<dyn crate::domain::usecases::GetProduct>>,
) -> Result<HttpResponse, ApiError> {
    let product_id = path.into_inner();
    
    match get_product_use_case.by_id(product_id).await {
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
        Ok(None) => Err(ApiError::NotFound("Product not found".to_string())),
        Err(e) => Err(ApiError::InternalError(e.to_string())),
    }
}

pub async fn create_product(
    product_data: web::Json<CreateProductRequest>,
    create_product_use_case: web::Data<Arc<dyn CreateProduct>>,
) -> Result<HttpResponse, ApiError> {
    match create_product_use_case.execute(
        product_data.code.clone(),
        product_data.name.clone(),
        product_data.description.clone()
    ).await {
        Ok(created_product) => {
            let api_product = ApiProduct {
                id: created_product.id,
                code: created_product.code,
                name: created_product.name,
                description: created_product.description,
                created_at: created_product.created_at,
                updated_at: created_product.updated_at,
            };
            Ok(HttpResponse::Created().json(ApiResponse::success(api_product)))
        }
        Err(e) => Err(ApiError::BadRequest(e.to_string())),
    }
}