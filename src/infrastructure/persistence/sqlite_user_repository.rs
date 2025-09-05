use async_trait::async_trait;
use sqlx::SqlitePool;
use anyhow::Result;

use crate::domain::{
    entities::{User, UserRole},
    repositories::UserRepository,
};

pub struct SqliteUserRepository {
    pool: SqlitePool,
}

impl SqliteUserRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for SqliteUserRepository {
    async fn create(&self, user: User) -> Result<User> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, username, password_hash, role, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
            user.id,
            user.username,
            user.password_hash,
            match user.role {
                UserRole::Admin => "Admin",
                UserRole::Cashier => "Cashier",
            },
            user.created_at,
            user.updated_at,
        )
        .execute(&self.pool)
        .await?;

        Ok(user)
    }

    async fn update(&self, user: User) -> Result<User> {
        sqlx::query!(
            r#"
            UPDATE users
            SET username = ?, password_hash = ?, role = ?, updated_at = ?
            WHERE id = ?
            "#,
            user.username,
            user.password_hash,
            match user.role {
                UserRole::Admin => "Admin",
                UserRole::Cashier => "Cashier",
            },
            user.updated_at,
            user.id,
        )
        .execute(&self.pool)
        .await?;

        Ok(user)
    }

    async fn delete(&self, id: &str) -> Result<()> {
        sqlx::query!("DELETE FROM users WHERE id = ?", id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<User>> {
        let record = sqlx::query!(
            r#"
            SELECT id, username, password_hash, role, created_at, updated_at
            FROM users
            WHERE id = ?
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.map(|r| User {
            id: r.id,
            username: r.username,
            password_hash: r.password_hash,
            role: match r.role.as_str() {
                "Admin" => UserRole::Admin,
                _ => UserRole::Cashier,
            },
            created_at: r.created_at,
            updated_at: r.updated_at,
        }))
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>> {
        let record = sqlx::query!(
            r#"
            SELECT id, username, password_hash, role, created_at, updated_at
            FROM users
            WHERE username = ?
            "#,
            username
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.map(|r| User {
            id: r.id,
            username: r.username,
            password_hash: r.password_hash,
            role: match r.role.as_str() {
                "Admin" => UserRole::Admin,
                _ => UserRole::Cashier,
            },
            created_at: r.created_at,
            updated_at: r.updated_at,
        }))
    }

    async fn find_all(&self) -> Result<Vec<User>> {
        let records = sqlx::query!(
            r#"
            SELECT id, username, password_hash, role, created_at, updated_at
            FROM users
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|r| User {
                id: r.id,
                username: r.username,
                password_hash: r.password_hash,
                role: match r.role.as_str() {
                    "Admin" => UserRole::Admin,
                    _ => UserRole::Cashier,
                },
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect())
    }
}
