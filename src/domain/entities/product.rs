use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductPrice {
    pub id: String,
    pub product_id: String,
    pub price: f64,
    pub effective_from: chrono::DateTime<chrono::Utc>,
    pub effective_to: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductStock {
    pub id: String,
    pub product_id: String,
    pub quantity: i32,
    pub unit_price: f64,
    pub movement_type: StockMovementType,
    pub batch_number: Option<String>,
    pub manufacture_date: Option<chrono::DateTime<chrono::Utc>>,
    pub expiry_date: Option<chrono::DateTime<chrono::Utc>>,
    pub supplier_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StockMovementType {
    StockIn,
    StockOut,
    Adjustment,
}

impl Product {
    pub fn new(code: String, name: String, description: Option<String>) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            code,
            name,
            description,
            created_at: now,
            updated_at: now,
        }
    }
}

impl ProductPrice {
    pub fn new(product_id: String, price: f64) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            product_id,
            price,
            effective_from: now,
            effective_to: None,
            created_at: now,
        }
    }

    pub fn end_validity(&mut self) {
        self.effective_to = Some(chrono::Utc::now());
    }
}

impl ProductStock {
    pub fn new(
        product_id: String,
        quantity: i32,
        unit_price: f64,
        movement_type: StockMovementType,
        batch_number: Option<String>,
        manufacture_date: Option<chrono::DateTime<chrono::Utc>>,
        expiry_date: Option<chrono::DateTime<chrono::Utc>>,
        supplier_id: Option<String>,
        notes: Option<String>,
    ) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            product_id,
            quantity,
            unit_price,
            movement_type,
            batch_number,
            manufacture_date,
            expiry_date,
            supplier_id,
            notes,
            created_at: now,
        }
    }

    pub fn new_simple(
        product_id: String,
        quantity: i32,
        unit_price: f64,
        movement_type: StockMovementType,
        notes: Option<String>,
    ) -> Self {
        Self::new(
            product_id,
            quantity,
            unit_price,
            movement_type,
            None, // batch_number
            None, // manufacture_date
            None, // expiry_date
            None, // supplier_id
            notes,
        )
    }

    pub fn is_expired(&self) -> bool {
        match self.expiry_date {
            Some(expiry) => chrono::Utc::now() > expiry,
            None => false,
        }
    }

    pub fn days_until_expiry(&self) -> Option<i32> {
        self.expiry_date.map(|expiry| {
            let diff = expiry - chrono::Utc::now();
            diff.num_days() as i32
        })
    }

    pub fn is_near_expiry(&self, days_threshold: i32) -> bool {
        match self.days_until_expiry() {
            Some(days) => days >= 0 && days <= days_threshold,
            None => false,
        }
    }
}
