pub mod repository;
pub mod rls;

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use nukar_common::AppError;

pub use repository::{PostgresIdentityRepository, PostgresOrganizationRepository};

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

/// Begin a transaction scoped to one Organization: switch to the non-owner
/// application role (so RLS is enforced even though the pool connects as the
/// owner/admin) and set the RLS organization context for this transaction.
///
/// Callers must pass an organization id derived from a verified JWT claim,
/// never from client input.
pub async fn begin_org_tx<'a>(
    pool: &'a PgPool,
    organization_id: Uuid,
) -> Result<Transaction<'a, Postgres>, AppError> {
    let mut tx = pool.begin().await.map_err(db_error)?;
    sqlx::query("SET LOCAL ROLE nukar_app")
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    sqlx::query("SELECT set_config('app.current_organization_id', $1, true)")
        .bind(organization_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    Ok(tx)
}
