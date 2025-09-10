use actix_web::{test, App, http::StatusCode, middleware::Logger};
use tempfile::NamedTempFile;

use nukar::presentation::api::{
    dto::{ApiResponse, ApiProduct, CreateProductRequest},
    v1::routes::setup_clean_architecture,
};
use nukar::infrastructure::persistence::sqlite::create_sqlite_pool;

/// Helper function to create a test database using migrations
async fn create_test_db() -> String {
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let db_url = format!("sqlite:{}", temp_file.path().to_str().unwrap());
    
    let pool = create_sqlite_pool(&db_url)
        .await
        .expect("Failed to create test database");
    
    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");
    
    // Keep the temp file alive by forgetting it
    std::mem::forget(temp_file);
    
    db_url
}

#[actix_rt::test]
async fn test_create_product() {
    let db_url = create_test_db().await;
    let pool = create_sqlite_pool(&db_url).await.expect("Failed to create pool");
    

    let app = test::init_service(
        App::new()
            .wrap(Logger::default())
            .configure(|cfg| setup_clean_architecture(cfg, pool))
    ).await;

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
async fn test_get_all_products() {
    let db_url = create_test_db().await;
    let pool = create_sqlite_pool(&db_url).await.expect("Failed to create pool");
    
    let app = test::init_service(
        App::new()
            .wrap(Logger::default())
            .configure(|cfg| setup_clean_architecture(cfg, pool))
    ).await;
    
    // Create a few products first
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

#[actix_rt::test]
async fn test_get_specific_product() {
    let db_url = create_test_db().await;
    let pool = create_sqlite_pool(&db_url).await.expect("Failed to create pool");
    
    let app = test::init_service(
        App::new()
            .wrap(Logger::default())
            .configure(|cfg| setup_clean_architecture(cfg, pool))
    ).await;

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
