use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use nukar_application::ports::{IdentityRepository, OrganizationRepository, UserCredentials};
use nukar_common::AppError;
use nukar_domain::membership::{Membership, Role};
use nukar_domain::organization::Organization;
use nukar_domain::user::User;

use super::{begin_app_tx, begin_org_tx, begin_user_tx, db_error};

/// Postgres-backed identity lookups used by authentication/effective access.
/// All reads run as the non-owner `nukar_app` role under RLS:
/// - `users` is a platform-wide identity table (ADR 0006);
/// - Memberships and Store scopes use the self-read policies keyed on
///   `app.current_user_id`, set only after credentials are verified.
#[derive(Clone)]
pub struct PostgresIdentityRepository {
    pool: PgPool,
}

impl PostgresIdentityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl IdentityRepository for PostgresIdentityRepository {
    async fn find_user_by_email(&self, email: &str) -> Result<Option<UserCredentials>, AppError> {
        let mut tx = begin_app_tx(&self.pool).await?;
        let row: Option<(Uuid, String, String, bool)> = sqlx::query_as(
            "SELECT id, email, password_hash, is_platform_operator
             FROM users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        Ok(row.map(
            |(id, email, password_hash, is_platform_operator)| UserCredentials {
                user: User {
                    id,
                    email,
                    is_platform_operator,
                },
                password_hash,
            },
        ))
    }

    async fn find_user_by_id(&self, user_id: Uuid) -> Result<Option<User>, AppError> {
        let mut tx = begin_app_tx(&self.pool).await?;
        let row: Option<(Uuid, String, bool)> =
            sqlx::query_as("SELECT id, email, is_platform_operator FROM users WHERE id = $1")
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        Ok(row.map(|(id, email, is_platform_operator)| User {
            id,
            email,
            is_platform_operator,
        }))
    }

    async fn list_memberships_for_user(&self, user_id: Uuid) -> Result<Vec<Membership>, AppError> {
        let mut tx = begin_user_tx(&self.pool, user_id).await?;
        let rows: Vec<(Uuid, Uuid, Uuid, String)> = sqlx::query_as(
            "SELECT id, user_id, organization_id, role
             FROM memberships WHERE user_id = $1 ORDER BY organization_id",
        )
        .bind(user_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        rows.into_iter()
            .map(|(id, user_id, organization_id, role)| {
                let role = Role::parse(&role)
                    .ok_or_else(|| AppError::Internal(format!("unknown role: {role}")))?;
                Ok(Membership::new(id, user_id, organization_id, role))
            })
            .collect()
    }

    async fn list_store_scopes(
        &self,
        user_id: Uuid,
        organization_id: Uuid,
        membership_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError> {
        let mut tx = begin_user_tx(&self.pool, user_id).await?;
        let rows: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT store_id FROM membership_store_scopes
             WHERE organization_id = $1 AND membership_id = $2
             ORDER BY store_id",
        )
        .bind(organization_id)
        .bind(membership_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        Ok(rows.into_iter().map(|(store_id,)| store_id).collect())
    }

    async fn is_organization_active(&self, organization_id: Uuid) -> Result<bool, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<(bool,)> =
            sqlx::query_as("SELECT is_active FROM organizations WHERE id = $1")
                .bind(organization_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(row.map(|(is_active,)| is_active).unwrap_or(false))
    }
}

/// Postgres Organization repository operating under the RLS organization context.
#[derive(Clone)]
pub struct PostgresOrganizationRepository {
    pool: PgPool,
}

impl PostgresOrganizationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OrganizationRepository for PostgresOrganizationRepository {
    async fn create(&self, org: &Organization) -> Result<(), AppError> {
        let mut tx = begin_org_tx(&self.pool, org.id).await?;
        sqlx::query(
            "INSERT INTO organizations (id, organization_id, name, currency, timezone, is_active)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(org.id)
        .bind(org.id)
        .bind(&org.name)
        .bind(&org.currency)
        .bind(&org.timezone)
        .bind(org.is_active)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(())
    }
}
