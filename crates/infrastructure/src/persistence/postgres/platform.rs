use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use nukar_application::ports::{
    OnboardedOrganization, OrganizationOnboarding, OrganizationProfile, PlatformRepository,
};
use nukar_common::AppError;

use super::{begin_platform_tx, db_error};

/// Postgres adapter for Platform Operator onboarding and metadata operations.
/// Runs under the least-privilege `nukar_platform` role.
#[derive(Clone)]
pub struct PostgresPlatformRepository {
    pool: PgPool,
}

impl PostgresPlatformRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PlatformRepository for PostgresPlatformRepository {
    async fn create_organization_with_owner_and_store(
        &self,
        onboarding: &OrganizationOnboarding,
    ) -> Result<OnboardedOrganization, AppError> {
        let mut tx = begin_platform_tx(&self.pool).await?;

        sqlx::query(
            "INSERT INTO organizations (id, organization_id, name, currency, timezone, is_active)
             VALUES ($1, $2, $3, $4, $5, TRUE)",
        )
        .bind(onboarding.organization_id)
        .bind(onboarding.organization_id)
        .bind(&onboarding.name)
        .bind(&onboarding.currency)
        .bind(&onboarding.timezone)
        .execute(&mut *tx)
        .await
        .map_err(map_write_error)?;

        // A User is a platform-wide identity: reuse an existing User with this
        // email (adding a Membership) instead of failing onboarding.
        let existing_owner: Option<(Uuid, bool)> =
            sqlx::query_as("SELECT id, is_platform_operator FROM users WHERE email = $1")
                .bind(&onboarding.owner_email)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db_error)?;
        let owner_user_id = match existing_owner {
            Some((_, true)) => {
                return Err(AppError::BadRequest(
                    "platform operator cannot be an organization owner".into(),
                ));
            }
            Some((existing_user_id, false)) => existing_user_id,
            None => {
                sqlx::query(
                    "INSERT INTO users (id, email, password_hash, is_platform_operator)
                     VALUES ($1, $2, $3, FALSE)",
                )
                .bind(onboarding.owner_user_id)
                .bind(&onboarding.owner_email)
                .bind(&onboarding.owner_password_hash)
                .execute(&mut *tx)
                .await
                .map_err(map_write_error)?;
                onboarding.owner_user_id
            }
        };

        sqlx::query(
            "INSERT INTO memberships (id, organization_id, user_id, role)
             VALUES ($1, $2, $3, 'owner')",
        )
        .bind(Uuid::new_v4())
        .bind(onboarding.organization_id)
        .bind(owner_user_id)
        .execute(&mut *tx)
        .await
        .map_err(map_write_error)?;

        sqlx::query(
            "INSERT INTO stores (id, organization_id, name, currency, timezone, tax_rate_minor_units, is_active)
             VALUES ($1, $2, $3, $4, $5, $6, TRUE)",
        )
        .bind(onboarding.store_id)
        .bind(onboarding.organization_id)
        .bind(&onboarding.store_name)
        .bind(&onboarding.store_currency)
        .bind(&onboarding.store_timezone)
        .bind(onboarding.tax_rate_minor_units)
        .execute(&mut *tx)
        .await
        .map_err(map_write_error)?;

        let profile = fetch_profile(&mut tx, onboarding.organization_id)
            .await?
            .ok_or_else(|| AppError::Internal("onboarded organization not found".into()))?;
        tx.commit().await.map_err(db_error)?;
        Ok(OnboardedOrganization {
            profile,
            owner_user_id,
        })
    }

    async fn find_organization_profile(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<OrganizationProfile>, AppError> {
        let mut tx = begin_platform_tx(&self.pool).await?;
        let profile = fetch_profile(&mut tx, organization_id).await?;
        tx.commit().await.map_err(db_error)?;
        Ok(profile)
    }

    async fn suspend_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<OrganizationProfile>, AppError> {
        let mut tx = begin_platform_tx(&self.pool).await?;
        let result = sqlx::query(
            "UPDATE organizations SET is_active = FALSE WHERE id = $1",
        )
        .bind(organization_id)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
        if result.rows_affected() == 0 {
            tx.commit().await.map_err(db_error)?;
            return Ok(None);
        }
        let profile = fetch_profile(&mut tx, organization_id).await?;
        tx.commit().await.map_err(db_error)?;
        Ok(profile)
    }
}

async fn fetch_profile(
    conn: &mut PgConnection,
    organization_id: Uuid,
) -> Result<Option<OrganizationProfile>, AppError> {
    let row: Option<(Uuid, String, String, String, bool, i64, String)> = sqlx::query_as(
        "SELECT o.id, o.name, o.currency, o.timezone, o.is_active,
                (SELECT COUNT(*) FROM stores s WHERE s.organization_id = o.id) AS store_count,
                to_char(o.created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS created_at
         FROM organizations o WHERE o.id = $1",
    )
    .bind(organization_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(db_error)?;

    Ok(row.map(
        |(id, name, currency, timezone, is_active, store_count, created_at)| OrganizationProfile {
            id,
            name,
            currency,
            timezone,
            is_active,
            store_count,
            created_at,
        },
    ))
}

fn map_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &err {
        if database_error.code().as_deref() == Some("23505") {
            if database_error.constraint() == Some("users_email_key") {
                return AppError::Conflict("owner email already exists".into());
            }
            return AppError::Conflict("duplicate record".into());
        }
    }
    db_error(err)
}
