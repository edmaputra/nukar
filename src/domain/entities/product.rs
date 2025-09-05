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
        notes: Option<String>,
    ) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            product_id,
            quantity,
            unit_price,
            movement_type,
            notes,
            created_at: now,
        }
    }
}
