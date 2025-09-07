# Test Configuration for Nukar POS Integration Tests

This directory contains comprehensive integration tests for the Nukar POS API.

## Test Structure

### `/tests/integration/`
- `product_api_tests.rs` - Product CRUD operations
- `stock_api_tests.rs` - Stock management and expiry functionality
- `mod.rs` - Module declarations

### `/tests/common/`
- `mod.rs` - Common test utilities and helpers

### Test Coverage

#### Product API Tests (`product_api_tests.rs`)
1. **Health Check**: Verifies API health endpoint
2. **Get Products**: Tests retrieval of product lists (empty and with data)
3. **Create Product**: Tests product creation with validation
4. **Get Product by ID**: Tests individual product retrieval
5. **Update Product**: Tests product modification
6. **Delete Product**: Tests product deletion
7. **CRUD Workflow**: End-to-end product lifecycle test
8. **Concurrent Operations**: Tests concurrent product creation
9. **Error Handling**: Tests various error scenarios
10. **API Response Format**: Validates response structure

#### Stock API Tests (`stock_api_tests.rs`)
1. **Create Stock**: Tests stock movement creation with expiry data
2. **Stock Movements**: Tests retrieval of product stock history
3. **Expiring Stock**: Tests expiry date functionality
4. **Expired Stock**: Tests expired product detection
5. **Batch Tracking**: Tests batch number functionality
6. **Stock Workflow**: End-to-end stock management test
7. **Error Handling**: Tests validation and error scenarios
8. **Query Parameters**: Tests API parameter handling

## Running Tests

### Run All Integration Tests
```bash
cargo test --test api_tests
```

### Run Specific Test Module
```bash
# Product API tests only
cargo test --test api_tests integration::product_api_tests

# Stock API tests only
cargo test --test api_tests integration::stock_api_tests
```

### Run Individual Tests
```bash
# Specific test function
cargo test --test api_tests test_create_product_success
```

### Run Tests with Output
```bash
cargo test --test api_tests -- --nocapture
```

## Test Database

Each test creates its own temporary SQLite database to ensure test isolation:
- Uses `tempfile` crate for temporary database files
- Applies all migrations before running tests
- Automatically cleaned up after test completion

## Test Utilities

### Common Helpers
- `create_test_db()` - Creates isolated test database
- `create_test_app()` - Sets up Actix Web test application
- `generate_test_id()` - Generates unique test identifiers

### Product Helpers
- `create_test_product_via_api()` - Creates products through API calls

## Test Data

Tests use realistic but randomized test data:
- Product codes: `TEST001`, `PROD001`, etc.
- Batch numbers: `BATCH001`, `WORKFLOW_BATCH_001`, etc.
- UUIDs for unique identifiers
- Chrono for date/time testing

## Assertions

Tests verify:
- HTTP status codes
- Response body structure and content
- Data persistence across operations
- Error message formats
- API response consistency

## Dependencies

Additional test dependencies in `Cargo.toml`:
- `actix-rt` - Async runtime for tests
- `actix-web-test` - Actix Web testing utilities
- `tokio-test` - Tokio testing utilities
- `tempfile` - Temporary file handling
- `futures` - Async utilities
- `serde_json` - JSON handling

## Test Environment

Tests assume:
- SQLite database backend
- Actix Web 4.x framework
- UTC timezone for timestamps
- JSON API responses
- RESTful endpoint structure

## Continuous Integration

These tests are designed to run in CI environments:
- No external dependencies
- Self-contained database setup
- Deterministic behavior
- Comprehensive error coverage
