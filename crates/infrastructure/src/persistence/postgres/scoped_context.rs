use std::sync::Arc;

use async_trait::async_trait;
use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};
use tokio::sync::Mutex;
use uuid::Uuid;

use nukar_application::ports::{RlsContextFactory, ScopedContext};
use nukar_common::AppError;
use nukar_domain::organization::Organization;

use super::db_error;

/// Acquires a pool connection, starts a transaction as the non-owner app role,
/// and sets the Organization RLS context from the verified JWT claim.
pub struct PostgresRlsContextFactory {
    pool: PgPool,
}

impl PostgresRlsContextFactory {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RlsContextFactory for PostgresRlsContextFactory {
    async fn begin(
        &self,
        organization_id: Option<Uuid>,
    ) -> Result<Arc<dyn ScopedContext>, AppError> {
        let mut conn = self.pool.acquire().await.map_err(db_error)?;
        sqlx::query("BEGIN")
            .execute(&mut *conn)
            .await
            .map_err(db_error)?;

        let setup = async {
            sqlx::query("SET LOCAL ROLE nukar_app")
                .execute(&mut *conn)
                .await
                .map_err(db_error)?;
            if let Some(organization_id) = organization_id {
                sqlx::query("SELECT set_config('app.current_organization_id', $1, true)")
                    .bind(organization_id.to_string())
                    .execute(&mut *conn)
                    .await
                    .map_err(db_error)?;
                // Suspending an Organization takes effect immediately for
                // already-issued tokens, not only at next login/switch.
                let active: Option<(bool,)> =
                    sqlx::query_as("SELECT is_active FROM organizations WHERE id = $1")
                        .bind(organization_id)
                        .fetch_optional(&mut *conn)
                        .await
                        .map_err(db_error)?;
                if !matches!(active, Some((true,))) {
                    return Err(AppError::Forbidden("organization is suspended".into()));
                }
            }
            Ok::<(), AppError>(())
        }
        .await;

        if let Err(err) = setup {
            let _ = sqlx::query("ROLLBACK").execute(&mut *conn).await;
            return Err(err);
        }

        Ok(Arc::new(PostgresScopedContext {
            conn: Mutex::new(Some(conn)),
            organization_id,
        }))
    }
}

struct PostgresScopedContext {
    conn: Mutex<Option<PoolConnection<Postgres>>>,
    organization_id: Option<Uuid>,
}

#[async_trait]
impl ScopedContext for PostgresScopedContext {
    async fn current_organization(&self) -> Result<Option<Organization>, AppError> {
        let Some(organization_id) = self.organization_id else {
            return Ok(None);
        };
        let mut guard = self.conn.lock().await;
        let conn = guard
            .as_mut()
            .ok_or_else(|| AppError::Internal("scoped context is closed".into()))?;

        let row: Option<(Uuid, String, String, String, bool)> = sqlx::query_as(
            "SELECT id, name, currency, timezone, is_active
             FROM organizations WHERE id = $1",
        )
        .bind(organization_id)
        .fetch_optional(&mut **conn)
        .await
        .map_err(db_error)?;

        Ok(
            row.map(|(id, name, currency, timezone, is_active)| Organization {
                id,
                name,
                currency,
                timezone,
                is_active,
            }),
        )
    }

    async fn finish(&self) -> Result<(), AppError> {
        let mut guard = self.conn.lock().await;
        if let Some(mut conn) = guard.take() {
            sqlx::query("ROLLBACK")
                .execute(&mut *conn)
                .await
                .map_err(db_error)?;
        }
        Ok(())
    }
}
