use actix_web::{test, web, App, http::StatusCode, middleware::Logger};
use sqlx::SqlitePool;
use tempfile::NamedTempFile;

use nukar::presentation::api::{
    dto::{ApiResponse, ApiProduct, CreateProductRequest, UpdateProductRequest},
    v1::routes::configure_routes,
};
use nukar::infrastructure::persistence::create_sqlite_pool;
use crate::common::create_test_app;

#[actix_rt::test]
async fn test_get_specific_product_that_exists() {
    let app = create_test_app().await;

    // First create a product
    let create_request = CreateProductRequest {
        code: "GET001".to_string(),
        name: "Product to Get".to_string(),
        description: Some("Test getting this product".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .set_json(&create_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: ApiResponse<ApiProduct> = test::read_body_json(resp).await;
    let created_product = body.data.unwrap();
    
    // Now get the specific product
    let req = test::TestRequest::get()
        .uri(&format!("/api/v1/products/{}", created_product.id))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: ApiResponse<ApiProduct> = test::read_body_json(resp).await;
    assert!(body.success);
    let retrieved_product = body.data.unwrap();
    assert_eq!(retrieved_product.id, created_product.id);
    assert_eq!(retrieved_product.code, "GET001");
}

#[actix_rt::test]
async fn test_create_product() {
    let app = create_test_app().await;
    
    let create_request = CreateProductRequest {
        code: "PROD001".to_string(),
        name: "Test Product".to_string(),
        description: Some("A test product".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .set_json(&create_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    let body: ApiResponse<ApiProduct> = test::read_body_json(resp).await;
    assert!(body.success);
    let product = body.data.unwrap();
    assert_eq!(product.code, "PROD001");
    assert_eq!(product.name, "Test Product");
}

#[actix_rt::test]
async fn test_update_product() {
    let app = create_test_app().await;
    
    // First create a product
    let create_request = CreateProductRequest {
        code: "UPD001".to_string(),
        name: "Original Name".to_string(),
        description: Some("Original description".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .set_json(&create_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: ApiResponse<ApiProduct> = test::read_body_json(resp).await;
    let created_product = body.data.unwrap();
    
    // Now update the product
    let update_request = UpdateProductRequest {
        code: Some("UPD001_UPDATED".to_string()),
        name: Some("Updated Name".to_string()),
        description: Some("Updated description".to_string()),
    };
    
    let req = test::TestRequest::put()
        .uri(&format!("/api/v1/products/{}", created_product.id))
        .set_json(&update_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: ApiResponse<ApiProduct> = test::read_body_json(resp).await;
    assert!(body.success);
    let updated_product = body.data.unwrap();
    assert_eq!(updated_product.code, "UPD001_UPDATED");
    assert_eq!(updated_product.name, "Updated Name");
}

#[actix_rt::test]
async fn test_delete_product() {
    let app = create_test_app().await;
    
    // First create a product
    let create_request = CreateProductRequest {
        code: "DEL001".to_string(),
        name: "Product to Delete".to_string(),
        description: Some("This will be deleted".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .set_json(&create_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: ApiResponse<ApiProduct> = test::read_body_json(resp).await;
    let created_product = body.data.unwrap();
    
    // Now delete the product
    let req = test::TestRequest::delete()
        .uri(&format!("/api/v1/products/{}", created_product.id))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
    
    // Verify the product is deleted
    let req = test::TestRequest::get()
        .uri(&format!("/api/v1/products/{}", created_product.id))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[actix_rt::test]
async fn test_get_all_products() {
    let app = create_test_app().await;
    
    // Create multiple products
    for i in 1..=3 {
        let create_request = CreateProductRequest {
            code: format!("LIST{:03}", i),
            name: format!("Product {}", i),
            description: Some(format!("Description {}", i)),
        };
        
        let req = test::TestRequest::post()
            .uri("/api/v1/products")
            .set_json(&create_request)
            .to_request();
        
        test::call_service(&app, req).await;
    }
    
    // Get all products
    let req = test::TestRequest::get()
        .uri("/api/v1/products")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: ApiResponse<Vec<ApiProduct>> = test::read_body_json(resp).await;
    assert!(body.success);
    let products = body.data.unwrap();
    assert_eq!(products.len(), 3);
}
