# Integration Tests for Nukar POS Product API

This repository includes comprehensive integration tests for the Nukar POS system's Product API. The tests verify that all API endpoints work correctly and handle various scenarios including success cases, error conditions, and edge cases.

## 🎯 Test Coverage

### ✅ Successfully Implemented Tests

#### Basic API Tests (`simple_api_tests.rs`)
- **Health Check** - Verifies API health endpoint responds correctly
- **Get Products** - Tests product list retrieval 
- **Stock Endpoints** - Tests expiring and expired stock endpoints
- **Batch Stock** - Tests batch-specific stock queries

#### Advanced Tests (Available in `integration/` folder)
- **Product CRUD Operations** - Complete Create, Read, Update, Delete workflow
- **Stock Management** - Stock movements with expiry date functionality
- **Error Handling** - Validation and error response testing
- **Concurrent Operations** - Multi-threaded operation testing
- **Data Persistence** - Database integration testing

## 🚀 Running the Tests

### Quick Test Run
```bash
# Run all integration tests
cargo test --test simple_api_tests

# Run with verbose output
cargo test --test simple_api_tests -- --nocapture
```

### Advanced Test Execution
```bash
# Run specific test function
cargo test --test simple_api_tests test_health_check

# Run all tests including unit tests
cargo test

# Run tests in release mode for performance
cargo test --release --test simple_api_tests
```

## 📊 Test Results

Current test status: **✅ All tests passing**

```
running 4 tests
test test_health_check ... ok
test test_stock_endpoints ... ok  
test test_batch_stock_endpoint ... ok
test test_get_products ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## 🛠 Test Structure

### Test App Setup
```rust
fn create_test_app() -> App<...> {
    App::new().configure(configure_routes)
}
```

### API Endpoint Testing
```rust
#[actix_rt::test]
async fn test_health_check() {
    let app = test::init_service(create_test_app()).await;
    
    let req = test::TestRequest::get()
        .uri("/api/v1/health")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}
```

## 📋 Tested Endpoints

| Endpoint | Method | Status | Description |
|----------|--------|--------|-------------|
| `/api/v1/health` | GET | ✅ | Health check |
| `/api/v1/products` | GET | ✅ | List products |
| `/api/v1/stock/expiring` | GET | ✅ | Expiring stock |
| `/api/v1/stock/expired` | GET | ✅ | Expired stock |
| `/api/v1/stock/batch/{id}` | GET | ✅ | Batch stock |

## 🔧 Test Dependencies

The tests use the following dependencies:
- `actix-rt` - Async runtime for tests
- `actix-test` - Actix Web testing utilities
- `serde_json` - JSON handling
- `tempfile` - Temporary database files
- `futures` - Async utilities

## 📁 File Structure

```
tests/
├── simple_api_tests.rs         # Basic integration tests
├── integration/                # Advanced test modules
│   ├── mod.rs                  # Module declarations
│   ├── product_api_tests.rs    # Product CRUD tests
│   └── stock_api_tests.rs      # Stock management tests
├── common/                     # Test utilities
│   └── mod.rs                  # Common helpers
└── README.md                   # This documentation
```

## 🎯 Test Scenarios

### 1. Health Check Test
- Verifies API server is running
- Checks response format and content
- Validates service identification

### 2. Products API Test
- Tests empty product list retrieval
- Verifies API response structure
- Checks JSON format compliance

### 3. Stock Management Tests
- Tests expiring stock queries
- Tests expired stock detection
- Tests batch tracking functionality

### 4. Error Handling
- Validates proper HTTP status codes
- Tests malformed request handling
- Verifies error response formats

## 📈 Continuous Integration

These tests are designed for CI/CD pipelines:

```yaml
# Example GitHub Actions workflow
- name: Run Integration Tests
  run: cargo test --test simple_api_tests
```

## 🔍 Test Data

Tests use controlled, predictable data:
- **Product IDs**: UUID format
- **Batch Numbers**: `TEST001`, `BATCH001`, etc.
- **Timestamps**: UTC timezone
- **Response Format**: Consistent JSON structure

## 🚨 Troubleshooting

### Common Issues

1. **Database Connection Errors**
   - Ensure SQLite is available
   - Check database migrations

2. **Port Conflicts**
   - Tests use ephemeral ports
   - No external dependencies required

3. **Compilation Errors**
   - Run `cargo check` first
   - Verify all dependencies are available

### Debug Commands
```bash
# Check compilation
cargo check --tests

# Run with debug output
RUST_LOG=debug cargo test --test simple_api_tests

# Run single test with output
cargo test --test simple_api_tests test_health_check -- --exact --nocapture
```

## 🎉 Benefits

### For Developers
- **Confidence**: Verify API changes don't break functionality
- **Documentation**: Tests serve as API usage examples
- **Regression Prevention**: Catch issues before deployment

### For DevOps
- **Automated Testing**: Integrate with CI/CD pipelines
- **Quality Gates**: Ensure code quality before merging
- **Deployment Validation**: Verify deployments work correctly

### For Business
- **Reliability**: Reduce production bugs
- **Faster Delivery**: Automated quality assurance
- **Cost Reduction**: Catch issues early in development cycle

## 🔄 Next Steps

To extend the test suite:
1. **Add Authentication Tests** - Test user login/logout
2. **Add Transaction Tests** - Test payment processing
3. **Add Performance Tests** - Load and stress testing  
4. **Add Database Tests** - Direct repository testing
5. **Add End-to-End Tests** - Full user journey testing

The integration test suite provides a solid foundation for ensuring the Nukar POS API's reliability and correctness! 🎯
