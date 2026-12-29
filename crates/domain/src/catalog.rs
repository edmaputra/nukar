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

/// A single choice within a ModifierGroup, with a name and a price delta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modifier {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub modifier_group_id: Uuid,
    pub name: String,
    pub price_delta_minor_units: i64,
}
