use async_trait::async_trait;
use anyhow::Result;
use crate::domain::entities::{User, UserRole};

#[async_trait]
pub trait CreateUser {
    async fn execute(&self, username: String, password: String, role: UserRole) -> Result<User>;
}

#[async_trait]
pub trait UpdateUser {
    async fn execute(&self, id: String, username: Option<String>, password: Option<String>, role: Option<UserRole>) -> Result<User>;
}

#[async_trait]
pub trait DeleteUser {
    async fn execute(&self, id: String) -> Result<()>;
}

#[async_trait]
pub trait GetUser {
    async fn by_id(&self, id: String) -> Result<Option<User>>;
    async fn by_username(&self, username: String) -> Result<Option<User>>;
    async fn all(&self) -> Result<Vec<User>>;
}

#[async_trait]
pub trait AuthenticateUser {
    async fn execute(&self, username: String, password: String) -> Result<Option<User>>;
}
