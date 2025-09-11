use actix_web::{test, http::StatusCode};
use serde_json::{Value, from_str};
use std::fs;

use crate::create_test_app;

fn load_test_json(file_path: &str) -> Value {
    let content = load_test_json_string(file_path);
    from_str(&content)
        .unwrap_or_else(|_| panic!("Failed to parse JSON from file: {}", file_path))
}

fn load_test_json_string(file_path: &str) -> String {
    fs::read_to_string(file_path)
        .unwrap_or_else(|_| panic!("Failed to read test data file: {}", file_path))
}

fn compare_json_ignoring_fields(actual: &Value, expected: &Value, ignore_fields: &[&str]) {
    match (actual, expected) {
        (Value::Object(actual_obj), Value::Object(expected_obj)) => {
            for (key, expected_value) in expected_obj {
                if ignore_fields.contains(&key.as_str()) {
                    continue;
                }
                
                let actual_value = actual_obj.get(key)
                    .unwrap_or_else(|| panic!("Missing field '{}' in actual response", key));
                
                compare_json_ignoring_fields(actual_value, expected_value, ignore_fields);
            }
        },
        (Value::Array(actual_arr), Value::Array(expected_arr)) => {
            assert_eq!(actual_arr.len(), expected_arr.len(), "Array lengths don't match");
            for (actual_item, expected_item) in actual_arr.iter().zip(expected_arr.iter()) {
                compare_json_ignoring_fields(actual_item, expected_item, ignore_fields);
            }
        },
        _ => {
            assert_eq!(actual, expected, "Values don't match: expected {:?}, got {:?}", expected, actual);
        }
    }
}

fn compare_json_strings(actual_str: &str, expected_str: &str) {
    let actual: Value = serde_json::from_str(actual_str)
        .expect("Failed to parse actual JSON");
    let expected: Value = serde_json::from_str(expected_str)
        .expect("Failed to parse expected JSON");
    
    assert_eq!(actual, expected, "JSON strings don't match");
}

fn compare_exact_json_strings(actual_str: &str, expected_str: &str) {
    let actual_normalized = actual_str.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let expected_normalized = expected_str.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    
    assert_eq!(actual_normalized, expected_normalized, "JSON strings don't match");
}

#[actix_rt::test]
async fn test_create_product() {
    let (app, _temp_file) = create_test_app!();

    let request_json_str = load_test_json_string("tests/data/json/products/request/create_product_request.json");
    
    let expected_response = load_test_json("tests/data/json/products/response/expected_create_response.json");
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .insert_header(("content-type", "application/json"))
        .set_payload(request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    let actual_response: Value = test::read_body_json(resp).await;
    
    let ignore_fields = ["id", "created_at", "updated_at"];
    compare_json_ignoring_fields(&actual_response, &expected_response, &ignore_fields);
}

#[actix_rt::test]
async fn test_create_product_validation_error() {
    let (app, _temp_file) = create_test_app!();

    let invalid_request_json_str = load_test_json_string("tests/data/json/products/request/invalid_product_request.json");
    
    let expected_response = load_test_json("tests/data/json/products/response/expected_validation_error.json");
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .insert_header(("content-type", "application/json"))
        .set_payload(invalid_request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    
    let actual_response: Value = test::read_body_json(resp).await;
    
    assert_eq!(actual_response["success"], expected_response["success"]);
    assert_eq!(actual_response["data"], expected_response["data"]);
    assert!(actual_response["message"].is_string());
}

#[actix_rt::test]
async fn test_get_all_products() {
    let (app, _temp_file) = create_test_app!();
    
    let bulk_products_json_str = load_test_json_string("tests/data/json/products/request/bulk_create_products.json");
    let bulk_products: Vec<Value> = serde_json::from_str(&bulk_products_json_str)
        .expect("Failed to parse bulk products JSON");
    
    for product_json in bulk_products {
        let product_json_str = serde_json::to_string(&product_json).unwrap();
        let req = test::TestRequest::post()
            .uri("/api/v1/products")
            .insert_header(("content-type", "application/json"))
            .set_payload(product_json_str)
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CREATED);
    }
    
    let expected_response = load_test_json("tests/data/json/products/response/expected_list_response.json");
    
    let req = test::TestRequest::get()
        .uri("/api/v1/products")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let actual_response: Value = test::read_body_json(resp).await;
    
    let ignore_fields = ["id", "created_at", "updated_at"];
    compare_json_ignoring_fields(&actual_response, &expected_response, &ignore_fields);
}

#[actix_rt::test]
async fn test_get_all_products_expect_empty() {
    let (app, _temp_file) = create_test_app!();
    
    let expected_response = load_test_json_string("tests/data/json/products/response/empty.json");
    
    let req = test::TestRequest::get()
        .uri("/api/v1/products")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let actual_response: Value = test::read_body_json(resp).await;
    
    let actual_response_str = serde_json::to_string(&actual_response).expect("Failed to convert actual response to JSON string");
    compare_exact_json_strings(&actual_response_str, &expected_response);
}

#[actix_rt::test]
async fn test_update_product() {
    let (app, _temp_file) = create_test_app!();

    let create_request_json_str = load_test_json_string("tests/data/json/products/request/create_product_request.json");
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .insert_header(("content-type", "application/json"))
        .set_payload(create_request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: Value = test::read_body_json(resp).await;
    let created_product_id = body["data"]["id"].as_str().unwrap();
    
    let update_request_json_str = load_test_json_string("tests/data/json/products/request/update_product_request.json");
    
    let expected_response = load_test_json("tests/data/json/products/response/expected_update_response.json");
    
    let req = test::TestRequest::put()
        .uri(&format!("/api/v1/products/{}", created_product_id))
        .insert_header(("content-type", "application/json"))
        .set_payload(update_request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let actual_response: Value = test::read_body_json(resp).await;
    
    let ignore_fields = ["id", "created_at", "updated_at"];
    compare_json_ignoring_fields(&actual_response, &expected_response, &ignore_fields);
}

#[actix_rt::test]
async fn test_get_product_not_found() {
    let (app, _temp_file) = create_test_app!();

    let expected_response = load_test_json("tests/data/json/products/response/expected_not_found_error.json");
    
    let req = test::TestRequest::get()
        .uri("/api/v1/products/non-existent-id")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    
    let actual_response: Value = test::read_body_json(resp).await;
    
    assert_eq!(actual_response["success"], expected_response["success"]);
    assert_eq!(actual_response["data"], expected_response["data"]);
    assert!(actual_response["message"].is_string());
}

#[actix_rt::test]
async fn test_get_specific_product() {
    let (app, _temp_file) = create_test_app!();

    let create_request_json_str = load_test_json_string("tests/data/json/products/request/create_product_request.json");
    let create_request_json: Value = serde_json::from_str(&create_request_json_str)
        .expect("Failed to parse create request JSON");
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .insert_header(("content-type", "application/json"))
        .set_payload(create_request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: Value = test::read_body_json(resp).await;
    let created_product_id = body["data"]["id"].as_str().unwrap();
    
    let req = test::TestRequest::get()
        .uri(&format!("/api/v1/products/{}", created_product_id))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    let body: Value = test::read_body_json(resp).await;
    assert!(body["success"].as_bool().unwrap());
    let retrieved_product = &body["data"];
    
    assert_eq!(retrieved_product["id"].as_str().unwrap(), created_product_id);
    assert_eq!(retrieved_product["code"], create_request_json["code"]);
    assert_eq!(retrieved_product["name"], create_request_json["name"]);
    assert_eq!(retrieved_product["description"], create_request_json["description"]);
}
