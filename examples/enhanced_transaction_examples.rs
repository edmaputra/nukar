// Enhanced Transaction System Usage Examples
// This file demonstrates how to use the new IN/OUT transaction system

use chrono::Utc;
use anyhow::Result;

use crate::{
    application::services::EnhancedTransactionService,
    domain::{
        entities::enhanced_transaction::{PaymentMethod, PriceType},
        usecases::{
            CreatePurchaseTransaction, CompletePurchaseTransaction,
            CreateSaleTransaction, AddSaleItem, CompleteSaleTransaction,
            CreatePriceRule, GetProductBatches, GetAvailableStock,
            PurchaseItem
        },
    },
};

/// Example 1: Purchase Flow (IN Transaction)
/// - Create a purchase transaction
/// - Add items with cost, expiry, batch info
/// - Complete the purchase (creates batches automatically)
pub async fn example_purchase_flow<P, T, B, PR>(
    service: &EnhancedTransactionService<P, T, B, PR>
) -> Result<()>
where
    P: crate::domain::repositories::ProductRepository + Send + Sync,
    T: crate::domain::repositories::EnhancedTransactionRepository + Send + Sync,
    B: crate::domain::repositories::ProductBatchRepository + Send + Sync,
    PR: crate::domain::repositories::ProductPriceRuleRepository + Send + Sync,
{
    println!("=== PURCHASE FLOW EXAMPLE ===");
    
    // Step 1: Create purchase transaction
    let purchase_items = vec![
        PurchaseItem {
            product_id: "product-001".to_string(),
            quantity: 100,
            unit_cost: 10.0,
            suggested_selling_price: Some(15.0), // 50% markup
            batch_number: Some("BATCH-2025-001".to_string()),
            expiry_date: Some(Utc::now() + chrono::Duration::days(365)), // 1 year
        },
        PurchaseItem {
            product_id: "product-002".to_string(),
            quantity: 50,
            unit_cost: 25.0,
            suggested_selling_price: Some(35.0), // 40% markup
            batch_number: Some("BATCH-2025-002".to_string()),
            expiry_date: Some(Utc::now() + chrono::Duration::days(180)), // 6 months
        },
    ];

    let purchase_transaction = service.execute(
        "user-001".to_string(),
        Some("supplier-001".to_string()),
        purchase_items,
    ).await?;

    println!("Created purchase transaction: {}", purchase_transaction.reference_number);
    println!("Total cost: ${:.2}", purchase_transaction.total_amount);

    // Step 2: Complete the purchase (this creates batches automatically)
    let completed_purchase = service.execute(purchase_transaction.id).await?;
    println!("Purchase completed! Status: {:?}", completed_purchase.status);

    Ok(())
}

/// Example 2: Sale Flow (OUT Transaction)
/// - Create a sale transaction
/// - Add items (prices calculated automatically)
/// - Complete the sale (reduces stock using FIFO)
pub async fn example_sale_flow<P, T, B, PR>(
    service: &EnhancedTransactionService<P, T, B, PR>
) -> Result<()>
where
    P: crate::domain::repositories::ProductRepository + Send + Sync,
    T: crate::domain::repositories::EnhancedTransactionRepository + Send + Sync,
    B: crate::domain::repositories::ProductBatchRepository + Send + Sync,
    PR: crate::domain::repositories::ProductPriceRuleRepository + Send + Sync,
{
    println!("\n=== SALE FLOW EXAMPLE ===");
    
    // Step 1: Create sale transaction
    let sale_transaction = service.execute(
        "cashier-001".to_string(),
        Some("customer-001".to_string()),
    ).await?;

    println!("Created sale transaction: {}", sale_transaction.reference_number);

    // Step 2: Add items to sale (prices calculated automatically)
    let updated_sale = service.execute(
        sale_transaction.id.clone(),
        "product-001".to_string(),
        10, // quantity
    ).await?;

    println!("Added 10 units of product-001");
    println!("Current total: ${:.2}", updated_sale.total_amount);

    // Step 3: Add another item
    let updated_sale = service.execute(
        sale_transaction.id.clone(),
        "product-002".to_string(),
        5, // quantity
    ).await?;

    println!("Added 5 units of product-002");
    println!("Final total: ${:.2}", updated_sale.total_amount);

    // Step 4: Complete the sale
    let completed_sale = service.execute(
        sale_transaction.id,
        PaymentMethod::Cash,
        updated_sale.total_amount + 10.0, // Pay extra for change
    ).await?;

    println!("Sale completed!");
    println!("Payment: ${:.2}", completed_sale.payment_amount);
    println!("Change: ${:.2}", completed_sale.change_amount);

    Ok(())
}

/// Example 3: Price Management
/// - Set markup-based pricing rules
/// - Set fixed pricing rules
pub async fn example_price_management<P, T, B, PR>(
    service: &EnhancedTransactionService<P, T, B, PR>
) -> Result<()>
where
    P: crate::domain::repositories::ProductRepository + Send + Sync,
    T: crate::domain::repositories::EnhancedTransactionRepository + Send + Sync,
    B: crate::domain::repositories::ProductBatchRepository + Send + Sync,
    PR: crate::domain::repositories::ProductPriceRuleRepository + Send + Sync,
{
    println!("\n=== PRICE MANAGEMENT EXAMPLE ===");
    
    // Set markup-based pricing (30% markup over cost)
    let rule1 = service.execute(
        "product-001".to_string(),
        PriceType::MarkupBased,
        Some(0.30), // 30% markup
        None,
    ).await?;

    println!("Set 30% markup rule for product-001");

    // Set fixed pricing
    let rule2 = service.execute(
        "product-002".to_string(),
        PriceType::Fixed,
        None,
        Some(39.99), // Fixed price $39.99
    ).await?;

    println!("Set fixed price $39.99 for product-002");

    Ok(())
}

/// Example 4: Inventory Management
/// - Check available stock
/// - View product batches
/// - Check expiring products
pub async fn example_inventory_management<P, T, B, PR>(
    service: &EnhancedTransactionService<P, T, B, PR>
) -> Result<()>
where
    P: crate::domain::repositories::ProductRepository + Send + Sync,
    T: crate::domain::repositories::EnhancedTransactionRepository + Send + Sync,
    B: crate::domain::repositories::ProductBatchRepository + Send + Sync,
    PR: crate::domain::repositories::ProductPriceRuleRepository + Send + Sync,
{
    println!("\n=== INVENTORY MANAGEMENT EXAMPLE ===");
    
    // Check available stock
    let stock_product_1 = service.execute("product-001".to_string()).await?;
    let stock_product_2 = service.execute("product-002".to_string()).await?;

    println!("Product-001 stock: {} units", stock_product_1);
    println!("Product-002 stock: {} units", stock_product_2);

    // View batches for a product
    let batches = service.by_product("product-001".to_string()).await?;
    println!("\nBatches for product-001:");
    for batch in batches {
        println!("  Batch: {} | Remaining: {} | Cost: ${:.2} | Expires: {:?}", 
                 batch.batch_number, 
                 batch.quantity_remaining, 
                 batch.unit_cost,
                 batch.expiry_date);
    }

    // Check expiring products (next 30 days)
    let expiring = service.expiring_soon(30).await?;
    println!("\nProducts expiring in next 30 days: {}", expiring.len());

    Ok(())
}

/// Example 5: Complete Business Scenario
/// This example shows a complete flow from purchase to sale
pub async fn example_complete_scenario<P, T, B, PR>(
    service: &EnhancedTransactionService<P, T, B, PR>
) -> Result<()>
where
    P: crate::domain::repositories::ProductRepository + Send + Sync,
    T: crate::domain::repositories::EnhancedTransactionRepository + Send + Sync,
    B: crate::domain::repositories::ProductBatchRepository + Send + Sync,
    PR: crate::domain::repositories::ProductPriceRuleRepository + Send + Sync,
{
    println!("\n=== COMPLETE BUSINESS SCENARIO ===");
    println!("Scenario: Buying and selling groceries");

    // 1. Purchase groceries from supplier
    println!("\n1. Purchasing groceries from supplier...");
    let grocery_items = vec![
        PurchaseItem {
            product_id: "milk-001".to_string(),
            quantity: 24, // 24 bottles
            unit_cost: 2.50,
            suggested_selling_price: Some(3.99),
            batch_number: Some("MILK-240908".to_string()),
            expiry_date: Some(Utc::now() + chrono::Duration::days(7)), // 1 week
        },
        PurchaseItem {
            product_id: "bread-001".to_string(),
            quantity: 20, // 20 loaves
            unit_cost: 1.20,
            suggested_selling_price: Some(2.49),
            batch_number: Some("BREAD-240908".to_string()),
            expiry_date: Some(Utc::now() + chrono::Duration::days(3)), // 3 days
        },
    ];

    let purchase = service.execute(
        "manager-001".to_string(),
        Some("dairy-supplier".to_string()),
        grocery_items,
    ).await?;

    let completed_purchase = service.execute(purchase.id).await?;
    println!("Purchase completed: ${:.2} total cost", completed_purchase.total_amount);

    // 2. Set pricing rules
    println!("\n2. Setting pricing rules...");
    service.execute(
        "milk-001".to_string(),
        PriceType::BatchSpecific, // Use suggested price from batch
        None,
        None,
    ).await?;

    service.execute(
        "bread-001".to_string(),
        PriceType::MarkupBased,
        Some(1.0), // 100% markup
        None,
    ).await?;

    // 3. Check inventory
    println!("\n3. Current inventory:");
    let milk_stock = service.execute("milk-001".to_string()).await?;
    let bread_stock = service.execute("bread-001".to_string()).await?;
    println!("Milk: {} bottles", milk_stock);
    println!("Bread: {} loaves", bread_stock);

    // 4. Customer purchases
    println!("\n4. Customer making a purchase...");
    let sale = service.execute(
        "cashier-001".to_string(),
        Some("customer-001".to_string()),
    ).await?;

    // Add milk to cart
    let sale = service.execute(
        sale.id.clone(),
        "milk-001".to_string(),
        2, // 2 bottles
    ).await?;

    // Add bread to cart  
    let sale = service.execute(
        sale.id.clone(),
        "bread-001".to_string(),
        1, // 1 loaf
    ).await?;

    println!("Items added to cart. Total: ${:.2}", sale.total_amount);

    // Complete the sale
    let completed_sale = service.execute(
        sale.id,
        PaymentMethod::Cash,
        20.0, // Customer pays $20
    ).await?;

    println!("Sale completed!");
    println!("Total: ${:.2}", completed_sale.total_amount);
    println!("Paid: ${:.2}", completed_sale.payment_amount);
    println!("Change: ${:.2}", completed_sale.change_amount);

    // 5. Check updated inventory
    println!("\n5. Updated inventory:");
    let milk_stock = service.execute("milk-001".to_string()).await?;
    let bread_stock = service.execute("bread-001".to_string()).await?;
    println!("Milk: {} bottles (sold 2)", milk_stock);
    println!("Bread: {} loaves (sold 1)", bread_stock);

    Ok(())
}

/// Summary of benefits of the enhanced transaction system:
/// 
/// ✅ **Complete Audit Trail**: Every stock movement traced to transactions
/// ✅ **Automatic Stock Management**: IN transactions add stock, OUT transactions reduce
/// ✅ **Batch Tracking**: Full traceability with expiry dates and batch numbers
/// ✅ **Flexible Pricing**: Markup-based, fixed, or batch-specific pricing
/// ✅ **FIFO Support**: Automatic first-in-first-out stock reduction
/// ✅ **Profit Calculation**: Track cost vs selling price for each transaction
/// ✅ **Expiry Management**: Track and identify expiring products
/// ✅ **Business Logic**: Clear separation of purchasing vs selling processes
pub fn system_benefits() {
    println!("\n=== ENHANCED TRANSACTION SYSTEM BENEFITS ===");
    println!("✅ Complete audit trail from purchase to sale");
    println!("✅ Automatic stock management");
    println!("✅ Batch tracking with expiry dates");
    println!("✅ Flexible pricing strategies");
    println!("✅ FIFO stock reduction");
    println!("✅ Real-time profit calculation");
    println!("✅ Expiry management");
    println!("✅ Clear business process separation");
}
