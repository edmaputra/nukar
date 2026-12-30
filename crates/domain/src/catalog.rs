use uuid::Uuid;

/// A grouping of [Products](Product) for menu organization and reporting.
/// A Product is in at most one Category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
}

/// A named item sold by a Store, in one or more Variants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub category_id: Option<Uuid>,
    pub name: String,
    pub description: String,
    pub is_active: bool,
    pub has_been_sold: bool,
}

/// A priced, sellable form of a Product. Price, SKU, barcode, and stock belong
/// to the Variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub price_minor_units: i64,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub stockable: bool,
    pub is_active: bool,
    pub has_been_sold: bool,
}

impl Variant {
    pub fn validate_price_minor_units(price_minor_units: i64) -> Result<(), &'static str> {
        if price_minor_units < 0 {
            Err("variant price must not be negative")
        } else {
            Ok(())
        }
    }
}

/// A set of choices attached to a Product, with selection rules (required or
/// optional, minimum and maximum picks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModifierGroup {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub required: bool,
    pub min_selections: u32,
    pub max_selections: u32,
}

impl ModifierGroup {
    /// Pure domain validation of ModifierGroup selection rules.
    pub fn validate_selection_rules(
        required: bool,
        min_selections: u32,
        max_selections: u32,
    ) -> Result<(), &'static str> {
        if max_selections == 0 {
            return Err("max_selections must be at least 1");
        }
        if min_selections > max_selections {
            return Err("min_selections must not exceed max_selections");
        }
        if required && min_selections == 0 {
            return Err("required modifier group must have min_selections >= 1");
        }
        if max_selections > i32::MAX as u32 || min_selections > i32::MAX as u32 {
            return Err("selection bounds are too large");
        }
        Ok(())
    }
}

/// A single choice within a ModifierGroup, with a name and a price delta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modifier {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub modifier_group_id: Uuid,
    pub name: String,
    pub price_delta_minor_units: i64,
}

#[cfg(test)]
mod tests {
    use super::{ModifierGroup, Variant};

    #[test]
    fn rejects_negative_variant_price() {
        assert!(Variant::validate_price_minor_units(-1).is_err());
        assert!(Variant::validate_price_minor_units(0).is_ok());
    }

    #[test]
    fn accepts_valid_selection_rules() {
        assert!(ModifierGroup::validate_selection_rules(true, 1, 1).is_ok());
        assert!(ModifierGroup::validate_selection_rules(false, 0, 3).is_ok());
        assert!(ModifierGroup::validate_selection_rules(false, 2, 2).is_ok());
    }

    #[test]
    fn rejects_invalid_selection_rules() {
        assert!(ModifierGroup::validate_selection_rules(false, 0, 0).is_err());
        assert!(ModifierGroup::validate_selection_rules(false, 3, 2).is_err());
        assert!(ModifierGroup::validate_selection_rules(true, 0, 1).is_err());
        assert!(ModifierGroup::validate_selection_rules(false, 0, u32::MAX).is_err());
    }
}
