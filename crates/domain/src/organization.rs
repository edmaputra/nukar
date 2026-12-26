use uuid::Uuid;

/// A merchant business that owns one or more [Stores](crate::domain::store::Store).
///
/// _Avoid_: Tenant, account, customer (see GLOSSARY.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub currency: String,    // e.g. "IDR"
    pub timezone: String,    // IANA name, e.g. "Asia/Jakarta"
    pub is_active: bool,
}

impl Organization {
    pub fn new(id: Uuid, name: String, currency: String, timezone: String) -> Self {
        Self {
            id,
            name,
            currency,
            timezone,
            is_active: true,
        }
    }

    pub fn suspend(&mut self) {
        self.is_active = false;
    }

    pub fn reactivate(&mut self) {
        self.is_active = true;
    }
}
