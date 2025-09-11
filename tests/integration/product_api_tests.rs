use actix_web::{test, http::StatusCode};
use serde_json::{Value, from_str};
use std::fs;

use crate::create_test_app;

/// Helper function to load JSON from test data files
fn load_test_json(file_path: &str) -> Value {
    let content = fs::read_to_string(file_path)
        .unwrap_or_else(|_| panic!("Failed to read test data file: {}", file_path));
    from_str(&content)
        .unwrap_or_else(|_| panic!("Failed to parse JSON from file: {}", file_path))
}

/// Helper function to load JSON string directly from test data files
fn load_test_json_string(file_path: &str) -> String {
    fs::read_to_string(file_path)
        .unwrap_or_else(|_| panic!("Failed to read test data file: {}", file_path))
}

/// Helper function to compare JSON responses with optional field filtering
fn compare_json_response(actual: &Value, expected: &Value) {
    // For simple cases, just compare the JSON values directly
    assert_eq!(actual, expected, "JSON responses don't match");
}

/// Helper function to compare JSON while ignoring specific dynamic fields
fn compare_json_ignoring_fields(actual: &Value, expected: &Value, ignore_fields: &[&str]) {
    match (actual, expected) {
        (Value::Object(actual_obj), Value::Object(expected_obj)) => {
            // Check that all expected fields exist in actual (except ignored ones)
            for (key, expected_value) in expected_obj {
                if ignore_fields.contains(&key.as_str()) {
                    continue; // Skip dynamic fields
                }
                
                let actual_value = actual_obj.get(key)
                    .unwrap_or_else(|| panic!("Missing field '{}' in actual response", key));
                
                // Recursively compare nested objects/arrays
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

/// Simple string-based JSON comparison (most straightforward approach)
fn compare_json_strings(actual_str: &str, expected_str: &str) {
    let actual: Value = serde_json::from_str(actual_str)
        .expect("Failed to parse actual JSON");
    let expected: Value = serde_json::from_str(expected_str)
        .expect("Failed to parse expected JSON");
    
    assert_eq!(actual, expected, "JSON strings don't match");
}

/// Example of the simplest possible comparison - for cases where you have exact expected strings
fn compare_exact_json_strings(actual_str: &str, expected_str: &str) {
    // Remove whitespace and compare directly
    let actual_normalized = actual_str.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let expected_normalized = expected_str.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    
    assert_eq!(actual_normalized, expected_normalized, "JSON strings don't match");
}

#[actix_rt::test]
async fn test_create_product_with_json() {
    let (app, _temp_file) = create_test_app!();

    // Load request JSON string directly
    let request_json_str = load_test_json_string("tests/data/products/create_product_request.json");
    
    // Load expected response from JSON file
    let expected_response = load_test_json("tests/data/products/expected_create_response.json");
    
    // Make the API call using raw JSON string
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .insert_header(("content-type", "application/json"))
        .set_payload(request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    
    // Parse actual response as JSON directly
    let actual_response: Value = test::read_body_json(resp).await;
    
    // For responses with dynamic fields (id, timestamps), ignore them during comparison
    let ignore_fields = ["id", "created_at", "updated_at"];
    compare_json_ignoring_fields(&actual_response, &expected_response, &ignore_fields);
}

#[actix_rt::test]
async fn test_create_product_validation_error_with_json() {
    let (app, _temp_file) = create_test_app!();

    // Load invalid request JSON string directly
    let invalid_request_json_str = load_test_json_string("tests/data/products/invalid_product_request.json");
    
    // Load expected error response from JSON file
    let expected_response = load_test_json("tests/data/products/expected_validation_error.json");
    
    // Make the API call using raw JSON string
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .insert_header(("content-type", "application/json"))
        .set_payload(invalid_request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    
    // Parse actual response as JSON directly
    let actual_response: Value = test::read_body_json(resp).await;
    
    // For error responses, we can often do direct comparison since they don't have dynamic fields
    // But here we'll just check the structure since validation messages might vary
    assert_eq!(actual_response["success"], expected_response["success"]);
    assert_eq!(actual_response["data"], expected_response["data"]);
    // Verify message exists but don't enforce exact match as validation messages may vary
    assert!(actual_response["message"].is_string());
}

#[actix_rt::test]
async fn test_get_all_products_with_json() {
    let (app, _temp_file) = create_test_app!();
    
    // Load bulk create data as JSON string
    let bulk_products_json_str = load_test_json_string("tests/data/products/bulk_create_products.json");
    let bulk_products: Vec<Value> = serde_json::from_str(&bulk_products_json_str)
        .expect("Failed to parse bulk products JSON");
    
    // Create multiple products using raw JSON strings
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
    
    // Load expected list response from JSON file
    let expected_response = load_test_json("tests/data/products/expected_list_response.json");
    
    // Get all products
    let req = test::TestRequest::get()
        .uri("/api/v1/products")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    // Parse actual response as JSON directly
    let actual_response: Value = test::read_body_json(resp).await;
    
    // Compare responses (ignoring dynamic fields)
    let ignore_fields = ["id", "created_at", "updated_at"];
    compare_json_ignoring_fields(&actual_response, &expected_response, &ignore_fields);
}

#[actix_rt::test]
async fn test_update_product_with_json() {
    let (app, _temp_file) = create_test_app!();

    // First create a product using JSON string
    let create_request_json_str = load_test_json_string("tests/data/products/create_product_request.json");
    
    let req = test::TestRequest::post()
        .uri("/api/v1/products")
        .insert_header(("content-type", "application/json"))
        .set_payload(create_request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: Value = test::read_body_json(resp).await;
    let created_product_id = body["data"]["id"].as_str().unwrap();
    
    // Load update request as JSON string
    let update_request_json_str = load_test_json_string("tests/data/products/update_product_request.json");
    
    // Load expected update response from JSON file
    let expected_response = load_test_json("tests/data/products/expected_update_response.json");
    
    // Update the product using raw JSON string
    let req = test::TestRequest::put()
        .uri(&format!("/api/v1/products/{}", created_product_id))
        .insert_header(("content-type", "application/json"))
        .set_payload(update_request_json_str)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    // Parse actual response as JSON directly
    let actual_response: Value = test::read_body_json(resp).await;
    
    // Compare responses (ignoring dynamic fields)
    let ignore_fields = ["id", "created_at", "updated_at"];
    compare_json_ignoring_fields(&actual_response, &expected_response, &ignore_fields);
}

#[actix_rt::test]
async fn test_get_product_not_found_with_json() {
    let (app, _temp_file) = create_test_app!();

    // Load expected not found response from JSON file
    let expected_response = load_test_json("tests/data/products/expected_not_found_error.json");
    
    // Try to get a non-existent product
    let req = test::TestRequest::get()
        .uri("/api/v1/products/non-existent-id")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    
    // Parse actual response as JSON directly
    let actual_response: Value = test::read_body_json(resp).await;
    
    // Compare error response structure
    assert_eq!(actual_response["success"], expected_response["success"]);
    assert_eq!(actual_response["data"], expected_response["data"]);
    // Verify message exists (exact message might vary)
    assert!(actual_response["message"].is_string());
}

#[actix_rt::test]
async fn test_get_specific_product_with_json() {
    let (app, _temp_file) = create_test_app!();

    // Create a product using JSON string
    let create_request_json_str = load_test_json_string("tests/data/products/create_product_request.json");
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
    
    // Get the specific product
    let req = test::TestRequest::get()
        .uri(&format!("/api/v1/products/{}", created_product_id))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    
    // Parse actual response as JSON directly
    let body: Value = test::read_body_json(resp).await;
    assert!(body["success"].as_bool().unwrap());
    let retrieved_product = &body["data"];
    
    // Verify the retrieved product matches what we created
    assert_eq!(retrieved_product["id"].as_str().unwrap(), created_product_id);
    assert_eq!(retrieved_product["code"], create_request_json["code"]);
    assert_eq!(retrieved_product["name"], create_request_json["name"]);
    assert_eq!(retrieved_product["description"], create_request_json["description"]);
}
