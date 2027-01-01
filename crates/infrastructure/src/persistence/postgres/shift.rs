use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use nukar_application::ports::ShiftRepository;
use nukar_common::AppError;
use nukar_domain::shift::{expected_cash_minor_units, variance_minor_units, Shift, ShiftStatus};

use super::{begin_org_tx, db_error};

const SHIFT_COLUMNS: &str =
    "id, organization_id, store_id, cashier_user_id, status, opening_float_minor_units, counted_cash_minor_units, expected_cash_minor_units, variance_minor_units";

type ShiftRow = (
    Uuid,
    Uuid,
    Uuid,
    Uuid,
    String,
    i64,
    Option<i64>,
    Option<i64>,
    Option<i64>,
);

#[derive(Clone)]
pub struct PostgresShiftRepository {
    pool: PgPool,
}

impl PostgresShiftRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ShiftRepository for PostgresShiftRepository {
    async fn create_open_shift(
        &self,
        organization_id: Uuid,
        shift: &Shift,
    ) -> Result<Shift, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: ShiftRow = sqlx::query_as(&format!(
            "INSERT INTO shifts (id, organization_id, store_id, cashier_user_id, status, opening_float_minor_units)
             VALUES ($1, $2, $3, $4, 'open', $5)
             RETURNING {SHIFT_COLUMNS}"
        ))
        .bind(shift.id)
        .bind(organization_id)
        .bind(shift.store_id)
        .bind(shift.cashier_user_id)
        .bind(shift.opening_float_minor_units)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_shift_write_error)?;
        tx.commit().await.map_err(db_error)?;
        shift_from_row(row)
    }

    async fn find_open_shift(
        &self,
        organization_id: Uuid,
        store_id: Uuid,
        cashier_user_id: Uuid,
    ) -> Result<Option<Shift>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<ShiftRow> = sqlx::query_as(&format!(
            "SELECT {SHIFT_COLUMNS} FROM shifts
             WHERE store_id = $1 AND cashier_user_id = $2 AND status = 'open'
             ORDER BY opened_at LIMIT 1"
        ))
        .bind(store_id)
        .bind(cashier_user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        row.map(shift_from_row).transpose()
    }

    async fn find_open_shift_by_id(
        &self,
        organization_id: Uuid,
        shift_id: Uuid,
    ) -> Result<Option<Shift>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<ShiftRow> = sqlx::query_as(&format!(
            "SELECT {SHIFT_COLUMNS} FROM shifts WHERE id = $1 AND status = 'open'"
        ))
        .bind(shift_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        row.map(shift_from_row).transpose()
    }

    async fn close_shift(
        &self,
        organization_id: Uuid,
        shift_id: Uuid,
        cashier_user_id: Uuid,
        counted_cash_minor_units: i64,
    ) -> Result<Option<Shift>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<ShiftRow> = sqlx::query_as(&format!(
            "SELECT {SHIFT_COLUMNS} FROM shifts
             WHERE id = $1 AND status = 'open' FOR UPDATE"
        ))
        .bind(shift_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        let Some(row) = row else {
            tx.commit().await.map_err(db_error)?;
            return Ok(None);
        };
        let shift = shift_from_row(row)?;
        if shift.cashier_user_id != cashier_user_id {
            return Err(AppError::Forbidden(
                "shift belongs to another cashier".into(),
            ));
        }
        let expected = expected_cash_minor_units(shift.opening_float_minor_units, 0, 0);
        let variance = variance_minor_units(counted_cash_minor_units, expected);
        let updated: Option<ShiftRow> = sqlx::query_as(&format!(
            "UPDATE shifts
             SET status = 'closed', counted_cash_minor_units = $2,
                 expected_cash_minor_units = $3, variance_minor_units = $4,
                 closed_at = NOW()
             WHERE id = $1
             RETURNING {SHIFT_COLUMNS}"
        ))
        .bind(shift_id)
        .bind(counted_cash_minor_units)
        .bind(expected)
        .bind(variance)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        updated.map(shift_from_row).transpose()
    }
}

fn shift_from_row(
    (
        id,
        organization_id,
        store_id,
        cashier_user_id,
        status,
        opening_float_minor_units,
        counted_cash_minor_units,
        expected_cash_minor_units,
        variance_minor_units,
    ): ShiftRow,
) -> Result<Shift, AppError> {
    let status = ShiftStatus::parse(&status)
        .ok_or_else(|| AppError::Internal(format!("unknown shift status: {status}")))?;
    Ok(Shift {
        id,
        organization_id,
        store_id,
        cashier_user_id,
        status,
        opening_float_minor_units,
        counted_cash_minor_units,
        expected_cash_minor_units,
        variance_minor_units,
    })
}

fn map_shift_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &err {
        if database_error.code().as_deref() == Some("23505") {
            return match database_error.constraint() {
                Some("shifts_one_open_per_cashier_store") => {
                    AppError::Conflict("cashier already has an open shift at this store".into())
                }
                _ => AppError::Conflict("duplicate shift record".into()),
            };
        }
        if database_error.code().as_deref() == Some("23503") {
            return AppError::BadRequest("store not found in this organization".into());
        }
    }
    db_error(err)
}
