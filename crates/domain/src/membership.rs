use uuid::Uuid;

/// The link between a [User](crate::domain::user::User) and an
/// [Organization](crate::domain::organization::Organization), carrying that User's
/// role in that Organization.
///
/// _Avoid_: User scope (see GLOSSARY.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    pub id: Uuid,
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub role: Role,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Role {
    Owner,
    Cashier,
}

impl Membership {
    pub fn new(id: Uuid, user_id: Uuid, organization_id: Uuid, role: Role) -> Self {
        Self {
            id,
            user_id,
            organization_id,
            role,
        }
    }
}
