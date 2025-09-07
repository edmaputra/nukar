use actix_web::{test, App, http::StatusCode};
use serde_json::Value;

use nukar::presentation::api::v1::routes::configure_routes;

fn create_test_app() -> App<
    impl actix_web::dev::ServiceFactory<
        actix_web::dev::ServiceRequest,
        Config = (),
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
        InitError = (),
    >,
> {
    App::new().configure(configure_routes)
}

#[actix_rt::test]
async fn test_health_check() {
    let app = test::init_service(create_test_app()).await;
    
    let req = test::TestRequest::get()
        .uri("/api/v1/health")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["status"], "healthy");
    assert_eq!(body["service"], "Nukar POS API");
}

#[actix_rt::test]
async fn test_get_products() {
    let app = test::init_service(create_test_app()).await;
    
    let req = test::TestRequest::get()
        .uri("/api/v1/products")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert!(body["data"].is_array());
}

#[actix_rt::test]
async fn test_stock_endpoints() {
    let app = test::init_service(create_test_app()).await;
    
    // Test expiring stock endpoint
    let req = test::TestRequest::get()
        .uri("/api/v1/stock/expiring")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert!(body["data"].is_array());
    
    // Test expired stock endpoint
    let req = test::TestRequest::get()
        .uri("/api/v1/stock/expired")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert!(body["data"].is_array());
}

#[actix_rt::test]
async fn test_batch_stock_endpoint() {
    let app = test::init_service(create_test_app()).await;
    
    let req = test::TestRequest::get()
        .uri("/api/v1/stock/batch/TEST001")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["success"], true);
    assert!(body["data"].is_array());
}
