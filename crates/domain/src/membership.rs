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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Cashier,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Owner => "owner",
            Role::Cashier => "cashier",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "owner" => Some(Role::Owner),
            "cashier" => Some(Role::Cashier),
            _ => None,
        }
    }

    /// Permissions carried by this role's portion of an EffectiveAccess snapshot.
    pub fn permissions(&self) -> &'static [&'static str] {
        match self {
            Role::Owner => &[
                "organization:manage",
                "store:manage",
                "user:manage",
                "catalog:manage",
                "catalog:read",
                "shift:manage",
                "order:create",
                "order:void",
                "refund:create",
                "stock:adjust",
                "report:read",
            ],
            Role::Cashier => &[
                "catalog:read",
                "shift:open",
                "shift:close",
                "order:create",
                "order:void",
                "receipt:print",
            ],
        }
    }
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
