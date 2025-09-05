use async_trait::async_trait;
use anyhow::Result;

use crate::domain::{
    entities::{User, UserRole},
    repositories::UserRepository,
    usecases::{CreateUser, UpdateUser, DeleteUser, GetUser, AuthenticateUser},
};

pub struct UserService<R: UserRepository> {
    repository: R,
}

impl<R: UserRepository> UserService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl<R: UserRepository + Send + Sync> CreateUser for UserService<R> {
    async fn execute(&self, username: String, password: String, role: UserRole) -> Result<User> {
        let user = User::new(username, password, role);
        self.repository.create(user).await
    }
}

#[async_trait]
impl<R: UserRepository + Send + Sync> UpdateUser for UserService<R> {
    async fn execute(&self, id: String, username: Option<String>, password: Option<String>, role: Option<UserRole>) -> Result<User> {
        let mut user = self.repository.find_by_id(&id).await?
            .ok_or_else(|| anyhow::anyhow!("User not found"))?;
        
        if let Some(username) = username {
            user.username = username;
        }
        if let Some(password) = password {
            user.password_hash = bcrypt::hash(password.as_bytes(), bcrypt::DEFAULT_COST)?;
        }
        if let Some(role) = role {
            user.role = role;
        }
        user.updated_at = chrono::Utc::now();

        self.repository.update(user).await
    }
}

#[async_trait]
impl<R: UserRepository + Send + Sync> DeleteUser for UserService<R> {
    async fn execute(&self, id: String) -> Result<()> {
        self.repository.delete(&id).await
    }
}

#[async_trait]
impl<R: UserRepository + Send + Sync> GetUser for UserService<R> {
    async fn by_id(&self, id: String) -> Result<Option<User>> {
        self.repository.find_by_id(&id).await
    }

    async fn by_username(&self, username: String) -> Result<Option<User>> {
        self.repository.find_by_username(&username).await
    }

    async fn all(&self) -> Result<Vec<User>> {
        self.repository.find_all().await
    }
}

#[async_trait]
impl<R: UserRepository + Send + Sync> AuthenticateUser for UserService<R> {
    async fn execute(&self, username: String, password: String) -> Result<Option<User>> {
        if let Some(user) = self.repository.find_by_username(&username).await? {
            if user.verify_password(&password) {
                Ok(Some(user))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }
}
