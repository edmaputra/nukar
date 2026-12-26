use uuid::Uuid;

/// A boundary of access: an [Organization] root scope with [Store] scopes beneath it.
/// An Owner holds the Organization scope; a Cashier holds assigned Store scope(s);
/// a Platform Operator holds no Organization or Store scope.
///
/// _Avoid_: Tenant boundary (see GLOSSARY.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// Root scope for an Organization — the Owner inherits access to all Stores.
    Organization { organization_id: Uuid },
    /// A Store scope beneath an Organization — Cashier access to one Store.
    Store { organization_id: Uuid, store_id: Uuid },
}

impl Scope {
    pub fn organization(organization_id: Uuid) -> Self {
        Self::Organization { organization_id }
    }

    pub fn store(organization_id: Uuid, store_id: Uuid) -> Self {
        Self::Store {
            organization_id,
            store_id,
        }
    }

    pub fn organization_id(&self) -> Uuid {
        match self {
            Self::Organization { organization_id } => *organization_id,
            Self::Store { organization_id, .. } => *organization_id,
        }
    }
}
