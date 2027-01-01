pub mod catalog;
pub mod membership;
pub mod platform;
pub mod repository;
pub mod rls;
pub mod scoped_context;
pub mod shift;

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use nukar_common::AppError;

pub use catalog::PostgresCatalogRepository;
pub use membership::PostgresMembershipRepository;
pub use platform::PostgresPlatformRepository;
pub use repository::{PostgresIdentityRepository, PostgresOrganizationRepository};
pub use scoped_context::PostgresRlsContextFactory;
pub use shift::PostgresShiftRepository;

/// Open a Postgres connection pool.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
}

/// Apply all pending SQL migrations.
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

pub fn db_error(err: sqlx::Error) -> AppError {
    AppError::Internal(format!("database error: {err}"))
}

/// Begin a transaction running as the non-owner application role so RLS is
/// enforced even though the pool connects as the migration/admin user.
pub async fn begin_app_tx<'a>(
    pool: &'a PgPool,
) -> Result<Transaction<'a, Postgres>, AppError> {
    let mut tx = pool.begin().await.map_err(db_error)?;
    sqlx::query("SET LOCAL ROLE nukar_app")
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    Ok(tx)
}

/// Least-privilege Platform Operator transaction: role `nukar_platform` has
/// grants on Organization/Store metadata only, never on sales tables.
pub async fn begin_platform_tx<'a>(
    pool: &'a PgPool,
) -> Result<Transaction<'a, Postgres>, AppError> {
    let mut tx = pool.begin().await.map_err(db_error)?;
    sqlx::query("SET LOCAL ROLE nukar_platform")
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    sqlx::query("SELECT set_config('app.platform_operator', 'true', true)")
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    Ok(tx)
}

/// App-role transaction with the authenticated User context set (for reading
/// the User's own Memberships and Store scopes across Organizations).
pub async fn begin_user_tx<'a>(
    pool: &'a PgPool,
    user_id: Uuid,
) -> Result<Transaction<'a, Postgres>, AppError> {
    let mut tx = begin_app_tx(pool).await?;
    sqlx::query("SELECT set_config('app.current_user_id', $1, true)")
        .bind(user_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    Ok(tx)
}

/// App-role transaction scoped to one Organization.
/// Callers must pass an organization id derived from a verified JWT claim (or a
/// server-generated Organization id), never raw client input.
pub async fn begin_org_tx<'a>(
    pool: &'a PgPool,
    organization_id: Uuid,
) -> Result<Transaction<'a, Postgres>, AppError> {
    let mut tx = begin_app_tx(pool).await?;
    sqlx::query("SELECT set_config('app.current_organization_id', $1, true)")
        .bind(organization_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    Ok(tx)
}
