use async_trait::async_trait;
use crate::domain::entities::User;
use anyhow::Result;

#[async_trait]
pub trait UserRepository {
    async fn create(&self, user: User) -> Result<User>;
    async fn update(&self, user: User) -> Result<User>;
    async fn delete(&self, id: &str) -> Result<()>;
    async fn find_by_id(&self, id: &str) -> Result<Option<User>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>>;
    async fn find_all(&self) -> Result<Vec<User>>;
}
