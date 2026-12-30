use uuid::Uuid;

/// One Cashier's opened period at one Store, from a counted opening float to a
/// counted close reconciled against the cash moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shift {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub store_id: Uuid,
    pub cashier_user_id: Uuid,
    pub status: ShiftStatus,
    pub opening_float_minor_units: i64,
    pub counted_cash_minor_units: Option<i64>,
    pub expected_cash_minor_units: Option<i64>,
    pub variance_minor_units: Option<i64>,
}

impl Shift {
    pub fn validate_opening_float_minor_units(value: i64) -> Result<(), &'static str> {
        if value < 0 {
            Err("opening_float_minor_units must not be negative")
        } else {
            Ok(())
        }
    }

    pub fn validate_counted_cash_minor_units(value: i64) -> Result<(), &'static str> {
        if value < 0 {
            Err("counted_cash_minor_units must not be negative")
        } else {
            Ok(())
        }
    }

    pub fn is_owned_by(&self, cashier_user_id: Uuid) -> bool {
        self.cashier_user_id == cashier_user_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShiftStatus {
    Open,
    Closed,
}

impl ShiftStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ShiftStatus::Open => "open",
            ShiftStatus::Closed => "closed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "open" => Some(ShiftStatus::Open),
            "closed" => Some(ShiftStatus::Closed),
            _ => None,
        }
    }
}

/// Expected cash at close = opening float + cash payments − cash refunds.
pub fn expected_cash_minor_units(
    opening_float_minor_units: i64,
    cash_payments_minor_units: i64,
    cash_refunds_minor_units: i64,
) -> i64 {
    opening_float_minor_units + cash_payments_minor_units - cash_refunds_minor_units
}

/// Positive variance means the drawer has more cash than expected.
pub fn variance_minor_units(counted_cash_minor_units: i64, expected_cash_minor_units: i64) -> i64 {
    counted_cash_minor_units - expected_cash_minor_units
}

#[cfg(test)]
mod tests {
    use super::{expected_cash_minor_units, variance_minor_units};

    #[test]
    fn expected_cash_adds_payments_and_subtracts_refunds() {
        assert_eq!(expected_cash_minor_units(150_000, 0, 0), 150_000);
        assert_eq!(expected_cash_minor_units(150_000, 42_000, 10_000), 182_000);
        assert_eq!(expected_cash_minor_units(0, 25_000, 25_000), 0);
    }

    #[test]
    fn variance_is_counted_minus_expected() {
        assert_eq!(variance_minor_units(150_000, 150_000), 0);
        assert_eq!(variance_minor_units(140_000, 150_000), -10_000);
        assert_eq!(variance_minor_units(165_000, 150_000), 15_000);
    }
}
