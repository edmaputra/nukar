use actix_web::{test, web, App, http::StatusCode, middleware::Logger};
use sqlx::SqlitePool;
use tempfile::NamedTempFile;

use nukar::presentation::api::{
    dto::{ApiResponse, ApiProduct, CreateProductRequest, UpdateProductRequest},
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

#[actix_rt::test]
async fn test_get_specific_product_that_exists() {
    let (pool, _temp_file) = create_test_db().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .wrap(Logger::default())
            .configure(configure_routes)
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
