use uuid::Uuid;

/// A sales location owned by an [Organization](crate::domain::organization::Organization),
/// at which [Customers](crate::domain::user::Customer) buy and stock is held.
///
/// _Avoid_: Outlet, branch (see GLOSSARY.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub currency: String,
    pub timezone: String,
    pub tax_rate_minor_units: i64, // per-store tax rate, integer minor units
    pub is_active: bool,
}

impl Store {
    pub fn new(
        id: Uuid,
        organization_id: Uuid,
        name: String,
        currency: String,
        timezone: String,
    ) -> Self {
        Self {
            id,
            organization_id,
            name,
            currency,
            timezone,
            tax_rate_minor_units: 0,
            is_active: true,
        }
    }
}
