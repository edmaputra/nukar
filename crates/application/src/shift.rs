use uuid::Uuid;

use nukar_common::AppError;
use nukar_domain::shift::{
    expected_cash_minor_units, variance_minor_units, Shift, ShiftStatus,
};

use crate::ports::ShiftRepository;

/// Cashier opens a Shift at a Store with a counted opening float.
/// One open Shift per Cashier per Store is enforced by the database index.
pub async fn open_shift(
    repo: &dyn ShiftRepository,
    organization_id: Uuid,
    store_id: Uuid,
    cashier_user_id: Uuid,
    opening_float_minor_units: i64,
) -> Result<Shift, AppError> {
    if opening_float_minor_units < 0 {
        return Err(AppError::BadRequest(
            "opening_float_minor_units must not be negative".into(),
        ));
    }
    let shift = Shift {
        id: Uuid::new_v4(),
        organization_id,
        store_id,
        cashier_user_id,
        status: ShiftStatus::Open,
        opening_float_minor_units,
        counted_cash_minor_units: None,
        expected_cash_minor_units: None,
        variance_minor_units: None,
    };
    repo.create_open_shift(organization_id, &shift).await
}

/// Cashier closes their open Shift with a counted cash amount reconciled
/// against expected cash (opening float + cash payments − cash refunds).
///
/// No Order/Payment/Refund tables exist yet (Tickets #13–#15); the cash
/// payment/refund totals are therefore zero until those tickets wire them in.
pub async fn close_shift(
    repo: &dyn ShiftRepository,
    organization_id: Uuid,
    shift_id: Uuid,
    cashier_user_id: Uuid,
    counted_cash_minor_units: i64,
) -> Result<Shift, AppError> {
    if counted_cash_minor_units < 0 {
        return Err(AppError::BadRequest(
            "counted_cash_minor_units must not be negative".into(),
        ));
    }
    let shift = repo
        .find_open_shift_by_id(organization_id, shift_id)
        .await?
        .ok_or_else(|| AppError::NotFound("open shift not found".into()))?;
    if shift.cashier_user_id != cashier_user_id {
        return Err(AppError::Forbidden(
            "shift belongs to another cashier".into(),
        ));
    }
    let expected =
        expected_cash_minor_units(shift.opening_float_minor_units, 0, 0);
    let variance = variance_minor_units(counted_cash_minor_units, expected);
    repo.close_shift(
        organization_id,
        shift_id,
        cashier_user_id,
        counted_cash_minor_units,
        expected,
        variance,
    )
    .await?
    .ok_or_else(|| AppError::NotFound("open shift not found".into()))
}

pub async fn current_open_shift(
    repo: &dyn ShiftRepository,
    organization_id: Uuid,
    store_id: Uuid,
    cashier_user_id: Uuid,
) -> Result<Option<Shift>, AppError> {
    repo.find_open_shift(organization_id, store_id, cashier_user_id)
        .await
}

/// Guard for sale operations: no sale is possible before a Shift is open.
pub async fn require_open_shift(
    repo: &dyn ShiftRepository,
    organization_id: Uuid,
    store_id: Uuid,
    cashier_user_id: Uuid,
) -> Result<Shift, AppError> {
    current_open_shift(repo, organization_id, store_id, cashier_user_id)
        .await?
        .ok_or_else(|| {
            AppError::NotFound("no open shift for this cashier at this store".into())
        })
}
