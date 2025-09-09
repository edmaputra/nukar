use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Enhanced Transaction with IN/OUT types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub reference_number: String,
    pub transaction_type: TransactionType,
    pub items: Vec<TransactionItem>,
    pub subtotal: f64,
    pub tax: f64,
    pub discount: f64,
    pub total_amount: f64,
    pub payment_method: Option<PaymentMethod>, // None for IN transactions
    pub payment_amount: f64,
    pub change_amount: f64,
    pub status: TransactionStatus,
    pub notes: Option<String>,
    pub user_id: String, // Cashier for OUT, Buyer for IN
    pub customer_id: Option<String>, // Only for OUT transactions
    pub supplier_id: Option<String>, // Only for IN transactions
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransactionType {
    In,  // Purchase/Stock In
    Out, // Sale/Stock Out
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionItem {
    pub id: String,
    pub transaction_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub unit_cost: f64,        // Cost price for IN, selling price for OUT
    pub unit_selling_price: Option<f64>, // Suggested selling price for IN transactions
    pub subtotal: f64,
    
    // Batch/Expiry info (mainly for IN transactions)
    pub batch_number: Option<String>,
    pub manufacture_date: Option<DateTime<Utc>>,
    pub expiry_date: Option<DateTime<Utc>>,
    
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PaymentMethod {
    Cash,
    CreditCard,
    DebitCard,
    DigitalWallet,
    BankTransfer, // Common for IN transactions
    Credit,       // Supplier credit
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransactionStatus {
    Draft,
    Pending,
    Completed,
    Cancelled,
    Refunded,
}

// New entity: Product Batches (replaces some ProductStock functionality)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductBatch {
    pub id: String,
    pub product_id: String,
    pub batch_number: String,
    pub purchase_transaction_id: String, // Links to IN transaction
    pub quantity_received: i32,
    pub quantity_remaining: i32,
    pub unit_cost: f64,
    pub suggested_selling_price: f64,
    pub manufacture_date: Option<DateTime<Utc>>,
    pub expiry_date: Option<DateTime<Utc>>,
    pub supplier_id: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// Simplified ProductPrice (for general pricing rules)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductPriceRule {
    pub id: String,
    pub product_id: String,
    pub price_type: PriceType,
    pub markup_percentage: Option<f64>, // % markup over cost
    pub fixed_price: Option<f64>,       // Fixed price regardless of cost
    pub effective_from: DateTime<Utc>,
    pub effective_to: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PriceType {
    MarkupBased,    // Price = cost * (1 + markup_percentage)
    Fixed,          // Price = fixed_price
    BatchSpecific,  // Price comes from specific batch
}

impl Transaction {
    pub fn new_purchase(user_id: String, supplier_id: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            reference_number: format!("IN-{}", now.format("%Y%m%d%H%M%S")),
            transaction_type: TransactionType::In,
            items: Vec::new(),
            subtotal: 0.0,
            tax: 0.0,
            discount: 0.0,
            total_amount: 0.0,
            payment_method: None,
            payment_amount: 0.0,
            change_amount: 0.0,
            status: TransactionStatus::Draft,
            notes: None,
            user_id,
            customer_id: None,
            supplier_id,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn new_sale(cashier_id: String, customer_id: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            reference_number: format!("OUT-{}", now.format("%Y%m%d%H%M%S")),
            transaction_type: TransactionType::Out,
            items: Vec::new(),
            subtotal: 0.0,
            tax: 0.0,
            discount: 0.0,
            total_amount: 0.0,
            payment_method: Some(PaymentMethod::Cash),
            payment_amount: 0.0,
            change_amount: 0.0,
            status: TransactionStatus::Draft,
            notes: None,
            user_id: cashier_id,
            customer_id,
            supplier_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_purchase_item(
        &mut self, 
        product_id: String, 
        quantity: i32, 
        unit_cost: f64,
        suggested_selling_price: Option<f64>,
        batch_number: Option<String>,
        expiry_date: Option<DateTime<Utc>>
    ) -> Result<(), &'static str> {
        if self.transaction_type != TransactionType::In {
            return Err("Can only add purchase items to IN transactions");
        }

        let subtotal = unit_cost * quantity as f64;
        let item_id = Uuid::new_v4().to_string();
        
        self.items.push(TransactionItem {
            id: item_id,
            transaction_id: self.id.clone(),
            product_id,
            quantity,
            unit_cost,
            unit_selling_price: suggested_selling_price,
            subtotal,
            batch_number,
            manufacture_date: None,
            expiry_date,
            created_at: Utc::now(),
        });
        
        self.update_total();
        Ok(())
    }

    pub fn add_sale_item(
        &mut self, 
        product_id: String, 
        quantity: i32, 
        selling_price: f64
    ) -> Result<(), &'static str> {
        if self.transaction_type != TransactionType::Out {
            return Err("Can only add sale items to OUT transactions");
        }

        let subtotal = selling_price * quantity as f64;
        let item_id = Uuid::new_v4().to_string();
        
        self.items.push(TransactionItem {
            id: item_id,
            transaction_id: self.id.clone(),
            product_id,
            quantity,
            unit_cost: selling_price, // For OUT, this is the selling price
            unit_selling_price: None,
            subtotal,
            batch_number: None,
            manufacture_date: None,
            expiry_date: None,
            created_at: Utc::now(),
        });
        
        self.update_total();
        Ok(())
    }

    fn update_total(&mut self) {
        self.subtotal = self.items.iter().map(|item| item.subtotal).sum();
        self.total_amount = self.subtotal + self.tax - self.discount;
        self.updated_at = Utc::now();
    }
}

impl ProductBatch {
    pub fn from_purchase_item(item: &TransactionItem, supplier_id: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            product_id: item.product_id.clone(),
            batch_number: item.batch_number.clone().unwrap_or_else(|| 
                format!("BATCH-{}", Utc::now().format("%Y%m%d%H%M%S"))
            ),
            purchase_transaction_id: item.transaction_id.clone(),
            quantity_received: item.quantity,
            quantity_remaining: item.quantity,
            unit_cost: item.unit_cost,
            suggested_selling_price: item.unit_selling_price.unwrap_or(item.unit_cost * 1.3), // 30% markup default
            manufacture_date: item.manufacture_date,
            expiry_date: item.expiry_date,
            supplier_id,
            is_active: true,
            created_at: Utc::now(),
        }
    }

    pub fn reduce_quantity(&mut self, quantity: i32) -> Result<(), &'static str> {
        if self.quantity_remaining < quantity {
            return Err("Insufficient quantity in batch");
        }
        self.quantity_remaining -= quantity;
        if self.quantity_remaining == 0 {
            self.is_active = false;
        }
        Ok(())
    }
}
