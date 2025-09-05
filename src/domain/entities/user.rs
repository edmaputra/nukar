use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub role: UserRole,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UserRole {
    Admin,
    Cashier,
}

impl User {
    pub fn new(username: String, password: String, role: UserRole) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            username,
            password_hash: bcrypt::hash(password.as_bytes(), bcrypt::DEFAULT_COST).unwrap(),
            role,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn verify_password(&self, password: &str) -> bool {
        bcrypt::verify(password.as_bytes(), &self.password_hash).unwrap_or(false)
    }
}
