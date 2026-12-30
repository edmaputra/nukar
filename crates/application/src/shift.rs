use uuid::Uuid;

use nukar_common::AppError;
use nukar_domain::shift::{Shift, ShiftStatus};

use crate::ports::{EffectiveAccess, ShiftRepository};

/// Cashier opens a Shift at a Store with a counted opening float.
/// One open Shift per Cashier per Store is enforced by the database index.
pub async fn open_shift(
    repo: &dyn ShiftRepository,
    organization_id: Uuid,
    store_id: Uuid,
    cashier_user_id: Uuid,
    opening_float_minor_units: i64,
) -> Result<Shift, AppError> {
    Shift::validate_opening_float_minor_units(opening_float_minor_units)
        .map_err(|message| AppError::BadRequest(message.to_string()))?;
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
/// The expected/variance calculation runs inside the repository's locked
/// transaction so it cannot race a concurrent cash movement.
pub async fn close_shift(
    repo: &dyn ShiftRepository,
    organization_id: Uuid,
    shift_id: Uuid,
    access: &EffectiveAccess,
    counted_cash_minor_units: i64,
) -> Result<Shift, AppError> {
    Shift::validate_counted_cash_minor_units(counted_cash_minor_units)
        .map_err(|message| AppError::BadRequest(message.to_string()))?;
    let shift = repo
        .find_open_shift_by_id(organization_id, shift_id)
        .await?
        .ok_or_else(|| AppError::NotFound("open shift not found".into()))?;
    if !shift.is_owned_by(access.user_id) {
        return Err(AppError::Forbidden(
            "shift belongs to another cashier".into(),
        ));
    }
    access.require_store_access(organization_id, shift.store_id)?;
    repo.close_shift(
        organization_id,
        shift_id,
        access.user_id,
        counted_cash_minor_units,
    )
    .await?
    .ok_or_else(|| AppError::NotFound("open shift not found".into()))
}

/// Guard for sale operations: no sale is possible before a Shift is open.
pub async fn require_open_shift(
    repo: &dyn ShiftRepository,
    organization_id: Uuid,
    store_id: Uuid,
    cashier_user_id: Uuid,
) -> Result<Shift, AppError> {
    repo.find_open_shift(organization_id, store_id, cashier_user_id)
        .await?
        .ok_or_else(|| {
            AppError::NotFound("no open shift for this cashier at this store".into())
        })
}
