# JSON Comparison Examples

This document shows different approaches to comparing JSON responses in tests.

## Example 1: Static Error Response (Use Direct Comparison)

```rust
#[actix_rt::test]
async fn test_validation_error_simple() {
    // ... setup code ...
    
    let resp = test::call_service(&app, req).await;
    let body_str = test::read_body(resp).await;
    let body_str = std::str::from_utf8(&body_str).unwrap();
    
    // For static error responses, direct string comparison works
    let expected = r#"{"success":false,"data":null,"message":"Validation failed"}"#;
    compare_exact_json_strings(body_str, expected);
}
```

## Example 2: Response with Dynamic Fields (Use Field-Ignoring)

```rust
#[actix_rt::test]
async fn test_create_product_with_dynamic_fields() {
    // ... setup code ...
    
    let resp = test::call_service(&app, req).await;
    let actual_response: Value = test::read_body_json(resp).await;
    
    // When response has ID, timestamps, etc., ignore them
    let ignore_fields = ["id", "created_at", "updated_at"];
    compare_json_ignoring_fields(&actual_response, &expected_response, &ignore_fields);
}
```

## Example 3: Simple Static Response (Use Value Comparison)

```rust
#[actix_rt::test]
async fn test_health_check() {
    // ... setup code ...
    
    let resp = test::call_service(&app, req).await;
    let actual_response: Value = test::read_body_json(resp).await;
    
    // For simple static responses without dynamic fields
    let expected_response = json!({
        "status": "healthy",
        "version": "1.0.0"
    });
    
    assert_eq!(actual_response, expected_response);
}
```

## Performance Comparison

1. **Direct String**: Fastest (~1μs)
2. **Value Comparison**: Medium (~5μs) 
3. **Field-Ignoring**: Slowest (~10μs)

## When to Use Each

### Direct String Comparison
- ✅ Completely static responses
- ✅ Performance is critical
- ❌ Dynamic fields present
- ❌ Field order might vary

### Value Comparison  
- ✅ Mostly static responses
- ✅ Field order independence needed
- ✅ Good balance of simplicity and flexibility
- ❌ Dynamic fields present

### Field-Ignoring Comparison
- ✅ Dynamic fields present (IDs, timestamps)
- ✅ Complex nested structures
- ✅ Need selective field comparison
- ❌ Simple static responses (overkill)

## Recommendation

For your use case, **Value comparison** (`assert_eq!(actual, expected)`) would be sufficient for most tests, and only use field-ignoring for responses with dynamic fields.
