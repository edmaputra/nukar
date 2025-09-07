use actix_web::{test, web, App, http::StatusCode, middleware::Logger};
use sqlx::SqlitePool;
use tempfile::NamedTempFile;
use uuid::Uuid;
use chrono::{Utc, Duration};

use nukar::presentation::api::{
    dto::{ApiResponse, ApiProductStock, CreateStockRequest, CreateProductRequest, ApiProduct, ExpiringStockResponse},
    v1::routes::configure_routes,
};
use nukar::database::create_sqlite_pool;

/// Helper function to create a test database using migrations
async fn create_test_db() -> (SqlitePool, NamedTempFile) {
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let db_url = format!("sqlite:{}", temp_file.path().to_str().unwrap());
    
    let pool = create_sqlite_pool(&db_url)
        .await
        .expect("Failed to create test database");
    
    // ✅ Use migrations - single source of truth for schema
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");
    
    (pool, temp_file)
}

/// Helper function to create a test product via API
async fn create_test_product_via_api(pool: &SqlitePool) -> ApiProduct {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .configure(configure_routes)
    ).await;

    let create_request = CreateProductRequest {
        code: format!("TEST{}", Uuid::new_v4().to_string()[..8].to_uppercase()),
        name: "Test Product for Stock".to_string(),
        description: Some("A test product for stock testing".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .set_json(&create_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    let body: ApiResponse<ApiProduct> = test::read_body_json(resp).await;
    body.data.unwrap()
}

#[actix_rt::test]
async fn test_create_stock_success() {
    let (pool, _temp_file) = create_test_db().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .configure(configure_routes)
    ).await;
    
    let product = create_test_product_via_api(&pool).await;
    
    let stock_request = CreateStockRequest {
        product_id: product.id.clone(),
        quantity: 100,
        unit_price: 10.99,
        movement_type: "StockIn".to_string(),
        batch_number: Some("BATCH001".to_string()),
        manufacture_date: Some(Utc::now() - Duration::days(30)),
        expiry_date: Some(Utc::now() + Duration::days(365)),
        supplier_id: Some("supplier123".to_string()),
        notes: Some("Initial stock".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/stock")
        .set_json(&stock_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    let body: ApiResponse<String> = test::read_body_json(resp).await;
    assert!(body.success);
    assert!(body.message.unwrap_or_default().contains("Stock added successfully"));
}

#[actix_rt::test]
async fn test_get_stock_by_product() {
    let (pool, _temp_file) = create_test_db().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .configure(configure_routes)
    ).await;
    
    let product = create_test_product_via_api(&pool).await;
    
    // First create some stock
    let stock_request = CreateStockRequest {
        product_id: product.id.clone(),
        quantity: 50,
        unit_price: 15.99,
        movement_type: "StockIn".to_string(),
        batch_number: Some("BATCH002".to_string()),
        manufacture_date: Some(Utc::now() - Duration::days(15)),
        expiry_date: Some(Utc::now() + Duration::days(180)),
        supplier_id: Some("supplier456".to_string()),
        notes: Some("Test stock".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/stock")
        .set_json(&stock_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    // Now get the stock
    let req = test::TestRequest::get()
        .uri(&format!("/api/v1/stock/product/{}", product.id))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: ApiResponse<Vec<ApiProductStock>> = test::read_body_json(resp).await;
    assert!(body.success);
    let stocks = body.data.unwrap();
    assert_eq!(stocks.len(), 1);
    assert_eq!(stocks[0].quantity, 50);
    assert_eq!(stocks[0].unit_price, 15.99);
}

#[actix_rt::test]
async fn test_get_expiring_stock() {
    let (pool, _temp_file) = create_test_db().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .configure(configure_routes)
    ).await;
    
    let product = create_test_product_via_api(&pool).await;
    
    // Create stock that expires soon
    let stock_request = CreateStockRequest {
        product_id: product.id.clone(),
        quantity: 25,
        unit_price: 20.00,
        movement_type: "StockIn".to_string(),
        batch_number: Some("BATCH003".to_string()),
        manufacture_date: Some(Utc::now() - Duration::days(300)),
        expiry_date: Some(Utc::now() + Duration::days(5)), // Expires in 5 days
        supplier_id: Some("supplier789".to_string()),
        notes: Some("Soon to expire".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/stock")
        .set_json(&stock_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    // Check for expiring stock (within 30 days)
    let req = test::TestRequest::get()
        .uri("/api/v1/stock/expiring?days=30")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: ApiResponse<Vec<ExpiringStockResponse>> = test::read_body_json(resp).await;
    assert!(body.success);
    let expiring_stocks = body.data.unwrap();
    assert_eq!(expiring_stocks.len(), 1);
    assert_eq!(expiring_stocks[0].quantity, 25);
    assert!(expiring_stocks[0].days_until_expiry <= 30);
}

#[actix_rt::test]
async fn test_create_stock_invalid_product() {
    let (pool, _temp_file) = create_test_db().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .configure(configure_routes)
    ).await;
    
    let stock_request = CreateStockRequest {
        product_id: "nonexistent-product-id".to_string(),
        quantity: 100,
        unit_price: 10.99,
        movement_type: "StockIn".to_string(),
        batch_number: Some("BATCH001".to_string()),
        manufacture_date: Some(Utc::now() - Duration::days(30)),
        expiry_date: Some(Utc::now() + Duration::days(365)),
        supplier_id: Some("supplier123".to_string()),
        notes: Some("Invalid product test".to_string()),
    };
    
    let req = test::TestRequest::post()
        .uri("/api/v1/stock")
        .set_json(&stock_request)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}
