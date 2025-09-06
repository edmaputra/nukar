use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub reference_number: String,
    pub items: Vec<TransactionItem>,
    pub subtotal: f64,
    pub tax: f64,
    pub discount: f64,
    pub total_amount: f64,
    pub payment_method: PaymentMethod,
    pub payment_amount: f64,
    pub change_amount: f64,
    pub status: TransactionStatus,
    pub notes: Option<String>,
    pub cashier_id: String,
    pub customer_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionItem {
    pub id: String,
    pub transaction_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub price_at_time: f64,
    pub subtotal: f64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PaymentMethod {
    Cash,
    CreditCard,
    DebitCard,
    DigitalWallet,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransactionStatus {
    Draft,
    Pending,
    Completed,
    Cancelled,
    Refunded,
}

impl Transaction {
    pub fn new(cashier_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            reference_number: format!("TXN-{}", chrono::Utc::now().format("%Y%m%d%H%M%S")),
            items: Vec::new(),
            subtotal: 0.0,
            tax: 0.0,
            discount: 0.0,
            total_amount: 0.0,
            payment_method: PaymentMethod::Cash,
            payment_amount: 0.0,
            change_amount: 0.0,
            status: TransactionStatus::Draft,
            notes: None,
            cashier_id,
            customer_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_item(&mut self, product_id: String, quantity: i32, price: f64) -> Result<(), &'static str> {
        let subtotal = price * quantity as f64;
        let item_id = Uuid::new_v4().to_string();
        self.items.push(TransactionItem {
            id: item_id,
            transaction_id: self.id.clone(),
            product_id,
            quantity,
            price_at_time: price,
            subtotal,
            created_at: Utc::now(),
        });
        self.update_total();
        Ok(())
    }

    pub fn remove_item(&mut self, item_id: &str) -> Result<(), &'static str> {
        let initial_len = self.items.len();
        self.items.retain(|item| item.id != item_id);
        if self.items.len() == initial_len {
            return Err("Item not found");
        }
        self.update_total();
        Ok(())
    }

    pub fn update_item_quantity(&mut self, item_id: &str, quantity: i32) -> Result<(), &'static str> {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == item_id) {
            item.quantity = quantity;
            item.subtotal = item.price_at_time * quantity as f64;
            self.update_total();
            Ok(())
        } else {
            Err("Item not found")
        }
    }

    pub fn apply_discount(&mut self, amount: f64) -> Result<(), &'static str> {
        if amount < 0.0 {
            return Err("Discount cannot be negative");
        }
        self.discount = amount;
        self.update_total();
        Ok(())
    }

    pub fn process_payment(&mut self, payment_method: PaymentMethod, amount: f64) -> Result<(), &'static str> {
        if amount < self.total_amount {
            return Err("Insufficient payment amount");
        }
        self.payment_method = payment_method;
        self.payment_amount = amount;
        self.change_amount = amount - self.total_amount;
        self.status = TransactionStatus::Pending;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn complete(&mut self) -> Result<(), &'static str> {
        if self.status != TransactionStatus::Pending {
            return Err("Transaction must be pending to complete");
        }
        self.status = TransactionStatus::Completed;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), &'static str> {
        if self.status == TransactionStatus::Completed {
            return Err("Cannot cancel a completed transaction");
        }
        self.status = TransactionStatus::Cancelled;
        self.updated_at = Utc::now();
        Ok(())
    }

    fn update_total(&mut self) {
        self.subtotal = self.items.iter().map(|item| item.subtotal).sum();
        self.total_amount = self.subtotal + self.tax - self.discount;
        self.updated_at = Utc::now();
    }
}
