use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub items: Vec<TransactionItem>,
    pub total_amount: f64,
    pub payment_method: PaymentMethod,
    pub status: TransactionStatus,
    pub cashier_id: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionItem {
    pub product_id: String,
    pub quantity: i32,
    pub price_at_time: f64,
    pub subtotal: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PaymentMethod {
    Cash,
    Card,
    Digital,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TransactionStatus {
    Pending,
    Completed,
    Cancelled,
}

impl Transaction {
    pub fn new(cashier_id: String) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            items: Vec::new(),
            total_amount: 0.0,
            payment_method: PaymentMethod::Cash,
            status: TransactionStatus::Pending,
            cashier_id,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_item(&mut self, product_id: String, quantity: i32, price: f64) {
        let subtotal = price * quantity as f64;
        self.items.push(TransactionItem {
            product_id,
            quantity,
            price_at_time: price,
            subtotal,
        });
        self.update_total();
    }

    fn update_total(&mut self) {
        self.total_amount = self.items.iter().map(|item| item.subtotal).sum();
        self.updated_at = chrono::Utc::now();
    }

    pub fn finalize(&mut self, payment_method: PaymentMethod) -> Result<(), &'static str> {
        if self.items.is_empty() {
            return Err("Cannot finalize an empty transaction");
        }
        self.payment_method = payment_method;
        self.status = TransactionStatus::Completed;
        self.updated_at = chrono::Utc::now();
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), &'static str> {
        if self.status == TransactionStatus::Completed {
            return Err("Cannot cancel a completed transaction");
        }
        self.status = TransactionStatus::Cancelled;
        self.updated_at = chrono::Utc::now();
        Ok(())
    }
}
