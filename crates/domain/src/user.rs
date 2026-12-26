use uuid::Uuid;

/// A person with a platform-wide identity who signs in. A User may hold
/// [Memberships](crate::domain::membership::Membership) in several
/// [Organizations](crate::domain::organization::Organization), each with its own role,
/// and chooses the active Organization per session.
///
/// _Avoid_: Account (see GLOSSARY.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub is_platform_operator: bool,
}

impl User {
    pub fn new(id: Uuid, email: String) -> Self {
        Self {
            id,
            email,
            is_platform_operator: false,
        }
    }

    pub fn as_platform_operator(mut self) -> Self {
        self.is_platform_operator = true;
        self
    }
}

/// A person who buys from a [Store](crate::domain::store::Store). Never the
/// [Organization] that operates the store.
///
/// _Avoid_: Client, buyer, account (see GLOSSARY.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Customer {
    pub id: Uuid,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
}
