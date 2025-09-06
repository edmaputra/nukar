# Product Expiry Date Functionality

This document describes the expiry date functionality added to the Nukar POS system.

## Overview

The system now supports tracking expiry dates, batch numbers, and manufacture dates for products. This enhancement helps businesses manage inventory more effectively by identifying expiring or expired products.

## Database Schema Changes

### ProductStock Entity Fields Added:
- `batch_number: Option<String>` - Optional batch/lot number for tracking
- `manufacture_date: Option<DateTime<Utc>>` - Optional manufacture date
- `expiry_date: Option<DateTime<Utc>>` - Optional expiry date
- `supplier_id: Option<String>` - Optional supplier identifier

### Migration
A new migration file has been created: `migrations/20250905000002_add_expiry_fields.sql`

To apply the migration:
```sql
ALTER TABLE product_stocks ADD COLUMN batch_number TEXT;
ALTER TABLE product_stocks ADD COLUMN manufacture_date DATETIME;
ALTER TABLE product_stocks ADD COLUMN expiry_date DATETIME;
ALTER TABLE product_stocks ADD COLUMN supplier_id TEXT;
```

## Domain Model Enhancements

### ProductStock Entity Methods

#### Constructor Methods:
- `ProductStock::new()` - Full constructor with all expiry fields
- `ProductStock::new_simple()` - Convenient constructor for basic stock operations (existing behavior)

#### Expiry Check Methods:
- `is_expired() -> bool` - Returns true if the product has expired
- `days_until_expiry() -> Option<i32>` - Returns number of days until expiry
- `is_near_expiry(days_threshold: i32) -> bool` - Returns true if expiry is within threshold

### Repository Methods Added:
- `find_expiring_stock(days_ahead: i32)` - Find products expiring within specified days
- `find_expired_stock()` - Find products that have already expired
- `find_by_batch(batch_number: &str)` - Find all stock movements for a batch

## API Endpoints

### Stock Management Endpoints:

#### 1. Create Stock Movement
- **POST** `/api/v1/stock`
- **Body:** `CreateStockRequest`
```json
{
  "product_id": "string",
  "quantity": 10,
  "unit_price": 25.50,
  "movement_type": "StockIn",
  "batch_number": "BATCH001",
  "manufacture_date": "2024-01-15T00:00:00Z",
  "expiry_date": "2025-01-15T00:00:00Z",
  "supplier_id": "supplier123",
  "notes": "Fresh batch from supplier"
}
```

#### 2. Get Product Stock Movements
- **GET** `/api/v1/products/{id}/stock`
- Returns all stock movements for a specific product

#### 3. Get Expiring Stock
- **GET** `/api/v1/stock/expiring?days=30`
- Returns products expiring within specified days (default: 30)
- **Response:** Array of `ExpiringStockResponse`

#### 4. Get Expired Stock
- **GET** `/api/v1/stock/expired`
- Returns products that have already expired
- **Response:** Array of `ApiProductStock`

#### 5. Get Stock by Batch
- **GET** `/api/v1/stock/batch/{batch_number}`
- Returns all stock movements for a specific batch
- **Response:** Array of `ApiProductStock`

## Data Transfer Objects (DTOs)

### ApiProductStock
```json
{
  "id": "string",
  "product_id": "string",
  "quantity": 10,
  "unit_price": 25.50,
  "movement_type": "StockIn",
  "batch_number": "BATCH001",
  "manufacture_date": "2024-01-15T00:00:00Z",
  "expiry_date": "2025-01-15T00:00:00Z",
  "supplier_id": "supplier123",
  "notes": "Fresh batch from supplier",
  "created_at": "2024-09-05T10:30:00Z"
}
```

### ExpiringStockResponse
```json
{
  "product_id": "string",
  "product_name": "Product Name",
  "batch_number": "BATCH001",
  "quantity": 10,
  "expiry_date": "2025-01-15T00:00:00Z",
  "days_until_expiry": 30
}
```

### CreateStockRequest
```json
{
  "product_id": "string",
  "quantity": 10,
  "unit_price": 25.50,
  "movement_type": "StockIn",
  "batch_number": "BATCH001",
  "manufacture_date": "2024-01-15T00:00:00Z",
  "expiry_date": "2025-01-15T00:00:00Z",
  "supplier_id": "supplier123",
  "notes": "Fresh batch from supplier"
}
```

## Usage Examples

### Tracking a New Product Batch with Expiry
When receiving inventory with expiry information:

```bash
curl -X POST "http://localhost:8080/api/v1/stock" \
  -H "Content-Type: application/json" \
  -d '{
    "product_id": "prod123",
    "quantity": 50,
    "unit_price": 10.99,
    "movement_type": "StockIn",
    "batch_number": "BATCH2024001",
    "manufacture_date": "2024-09-01T00:00:00Z",
    "expiry_date": "2025-03-01T00:00:00Z",
    "supplier_id": "supplier456",
    "notes": "Fresh dairy products"
  }'
```

### Checking for Expiring Products
Get products expiring in the next 7 days:

```bash
curl -X GET "http://localhost:8080/api/v1/stock/expiring?days=7"
```

### Finding Already Expired Products
```bash
curl -X GET "http://localhost:8080/api/v1/stock/expired"
```

### Tracking Batch Information
Find all movements for a specific batch:

```bash
curl -X GET "http://localhost:8080/api/v1/stock/batch/BATCH2024001"
```

## Implementation Notes

1. **Backward Compatibility**: Existing stock operations continue to work using `ProductStock::new_simple()` which sets expiry fields to `None`.

2. **Optional Fields**: All expiry-related fields are optional, allowing the system to work with products that don't have expiry dates.

3. **Clean Architecture**: The functionality follows Clean Architecture principles with proper separation between domain entities, use cases, repositories, and presentation layers.

4. **Database Migration**: The schema changes are applied via SQL migration files, ensuring data integrity during upgrades.

5. **Type Safety**: Strong typing ensures dates are properly validated and timezone-aware (UTC).

## Future Enhancements

Potential future improvements could include:
- Automatic alerts/notifications for expiring products
- FIFO (First In, First Out) stock management
- Batch recall functionality
- Integration with supplier systems for automatic batch tracking
- Reporting and analytics for expiry management
