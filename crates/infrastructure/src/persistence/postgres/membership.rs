use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use nukar_application::ports::{
    CreatedCashierMembership, MembershipRepository, NewCashierMembership,
};
use nukar_common::AppError;
use nukar_domain::membership::Role;

use super::{begin_org_tx, db_error};

#[derive(Clone)]
pub struct PostgresMembershipRepository {
    pool: PgPool,
}

impl PostgresMembershipRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MembershipRepository for PostgresMembershipRepository {
    async fn create_cashier_membership(
        &self,
        organization_id: Uuid,
        membership: &NewCashierMembership,
    ) -> Result<CreatedCashierMembership, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;

        // Every assigned Store must exist in this Organization (RLS scoped).
        for store_id in &membership.store_ids {
            let row: Option<(Uuid,)> =
                sqlx::query_as("SELECT id FROM stores WHERE id = $1")
                    .bind(store_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(db_error)?;
            if row.is_none() {
                return Err(AppError::BadRequest(
                    "store not found in this organization".into(),
                ));
            }
        }

        // Reuse existing platform-wide User by email; otherwise create one.
        let existing_user: Option<(Uuid, bool)> =
            sqlx::query_as("SELECT id, is_platform_operator FROM users WHERE email = $1")
                .bind(&membership.email)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db_error)?;

        let (user_id, user_created) = match existing_user {
            Some((_user_id, true)) => {
                return Err(AppError::BadRequest(
                    "platform operator cannot be a cashier".into(),
                ));
            }
            Some((user_id, false)) => (user_id, false),
            None => {
                let Some(password_hash) = &membership.password_hash else {
                    return Err(AppError::BadRequest(
                        "password is required for a new user".into(),
                    ));
                };
                let new_user_id = Uuid::new_v4();
                sqlx::query(
                    "INSERT INTO users (id, email, password_hash)
                     VALUES ($1, $2, $3)",
                )
                .bind(new_user_id)
                .bind(&membership.email)
                .bind(password_hash)
                .execute(&mut *tx)
                .await
                .map_err(map_membership_write_error)?;
                (new_user_id, true)
            }
        };

        let membership_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO memberships (id, organization_id, user_id, role)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(membership_id)
        .bind(organization_id)
        .bind(user_id)
        .bind(Role::Cashier.as_str())
        .execute(&mut *tx)
        .await
        .map_err(map_membership_write_error)?;

        for store_id in &membership.store_ids {
            sqlx::query(
                "INSERT INTO membership_store_scopes (id, organization_id, membership_id, store_id)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(Uuid::new_v4())
            .bind(organization_id)
            .bind(membership_id)
            .bind(store_id)
            .execute(&mut *tx)
            .await
            .map_err(map_membership_write_error)?;
        }

        tx.commit().await.map_err(db_error)?;

        Ok(CreatedCashierMembership {
            user_id,
            email: membership.email.clone(),
            membership_id,
            store_ids: membership.store_ids.clone(),
            user_created,
        })
    }
}

fn map_membership_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &err {
        if database_error.code().as_deref() == Some("23505") {
            return match database_error.constraint() {
                Some("memberships_organization_id_user_id_key") => {
                    AppError::Conflict("user already has a membership in this organization".into())
                }
                Some("users_email_key") => {
                    AppError::Conflict("email already exists".into())
                }
                _ => AppError::Conflict("duplicate membership record".into()),
            };
        }
        if database_error.code().as_deref() == Some("23503") {
            return AppError::BadRequest("referenced record not found".into());
        }
    }
    db_error(err)
}
