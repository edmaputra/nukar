use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Sale {
    pub id: u32,
    pub product_id: u32,
    pub quantity: u32,
    pub total: f64,
}
