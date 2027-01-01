use std::collections::HashSet;

use uuid::Uuid;

use nukar_common::AppError;
use nukar_domain::catalog::{Category, Modifier, ModifierGroup, Product, Variant};

use crate::ports::{CatalogRepository, ModifierGroupDetail, ProductDetail};

#[derive(Debug, Clone)]
pub struct CreateVariantCommand {
    pub name: Option<String>,
    pub price_minor_units: i64,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub stockable: bool,
}

#[derive(Debug, Clone)]
pub struct CreateModifierCommand {
    pub name: String,
    pub price_delta_minor_units: i64,
}

#[derive(Debug, Clone)]
pub struct CreateModifierGroupCommand {
    pub name: String,
    pub required: bool,
    pub min_selections: u32,
    pub max_selections: u32,
    pub modifiers: Vec<CreateModifierCommand>,
}

#[derive(Debug, Clone)]
pub struct CreateProductCommand {
    pub name: String,
    pub description: String,
    pub category_id: Option<Uuid>,
    pub default_price_minor_units: Option<i64>,
    pub default_sku: Option<String>,
    pub default_barcode: Option<String>,
    pub default_stockable: bool,
    pub variants: Vec<CreateVariantCommand>,
    pub modifier_groups: Vec<CreateModifierGroupCommand>,
}

pub async fn create_category(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    name: String,
) -> Result<Category, AppError> {
    let name = required_text(&name, "category name")?;
    let category = Category {
        id: Uuid::new_v4(),
        organization_id,
        name,
    };
    repo.create_category(organization_id, &category).await?;
    Ok(category)
}

pub async fn list_categories(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
) -> Result<Vec<Category>, AppError> {
    repo.list_categories(organization_id).await
}

pub async fn create_product(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    command: CreateProductCommand,
) -> Result<ProductDetail, AppError> {
    let name = required_text(&command.name, "product name")?;
    if let Some(category_id) = command.category_id {
        if repo
            .find_category(organization_id, category_id)
            .await?
            .is_none()
        {
            return Err(AppError::BadRequest(
                "category not found in this organization".into(),
            ));
        }
    }

    let product_id = Uuid::new_v4();
    let product = Product {
        id: product_id,
        organization_id,
        category_id: command.category_id,
        name,
        description: command.description.trim().to_string(),
        is_active: true,
        has_been_sold: false,
    };

    let variant_commands = if command.variants.is_empty() {
        vec![CreateVariantCommand {
            name: Some("Default".to_string()),
            price_minor_units: command.default_price_minor_units.unwrap_or(0),
            sku: command.default_sku,
            barcode: command.default_barcode,
            stockable: command.default_stockable,
        }]
    } else {
        command.variants
    };

    let mut variants = Vec::with_capacity(variant_commands.len());
    for variant_command in &variant_commands {
        variants.push(build_variant(organization_id, product_id, variant_command)?);
    }
    ensure_unique_variant_identifiers(&variants)?;

    let mut modifier_groups = Vec::with_capacity(command.modifier_groups.len());
    for group_command in &command.modifier_groups {
        modifier_groups.push(build_modifier_group(
            organization_id,
            product_id,
            group_command,
        )?);
    }

    let detail = ProductDetail {
        product,
        variants,
        modifier_groups,
    };
    repo.create_product_detail(organization_id, &detail).await?;
    Ok(detail)
}

pub async fn list_products(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
) -> Result<Vec<Product>, AppError> {
    repo.list_products(organization_id).await
}

pub async fn get_product(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    product_id: Uuid,
) -> Result<ProductDetail, AppError> {
    repo.find_product_detail(organization_id, product_id)
        .await?
        .ok_or_else(|| AppError::NotFound("product not found".into()))
}

pub async fn add_variant(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    product_id: Uuid,
    command: CreateVariantCommand,
) -> Result<Variant, AppError> {
    let detail = repo
        .find_product_detail(organization_id, product_id)
        .await?
        .ok_or_else(|| AppError::NotFound("product not found".into()))?;
    if !detail.product.is_active {
        return Err(AppError::BadRequest("product is inactive".into()));
    }
    let variant = build_variant(organization_id, product_id, &command)?;
    repo.add_variant(organization_id, &variant).await?;
    Ok(variant)
}

pub async fn add_modifier_group(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    product_id: Uuid,
    command: CreateModifierGroupCommand,
) -> Result<ModifierGroupDetail, AppError> {
    let product_detail = repo
        .find_product_detail(organization_id, product_id)
        .await?
        .ok_or_else(|| AppError::NotFound("product not found".into()))?;
    if !product_detail.product.is_active {
        return Err(AppError::BadRequest("product is inactive".into()));
    }
    let detail = build_modifier_group(organization_id, product_id, &command)?;
    repo.add_modifier_group(organization_id, &detail.group, &detail.modifiers)
        .await?;
    Ok(detail)
}

pub async fn add_modifier(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    modifier_group_id: Uuid,
    command: CreateModifierCommand,
) -> Result<Modifier, AppError> {
    repo.find_modifier_group(organization_id, modifier_group_id)
        .await?
        .ok_or_else(|| AppError::NotFound("modifier group not found".into()))?;
    let name = required_text(&command.name, "modifier name")?;
    let modifier = Modifier {
        id: Uuid::new_v4(),
        organization_id,
        modifier_group_id,
        name,
        price_delta_minor_units: command.price_delta_minor_units,
    };
    repo.add_modifier(organization_id, &modifier).await?;
    Ok(modifier)
}

pub async fn deactivate_product(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    product_id: Uuid,
) -> Result<Product, AppError> {
    repo.deactivate_product(organization_id, product_id)
        .await?
        .ok_or_else(|| AppError::NotFound("product not found".into()))
}

pub async fn deactivate_variant(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    variant_id: Uuid,
) -> Result<Variant, AppError> {
    repo.deactivate_variant(organization_id, variant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("variant not found".into()))
}

/// Truly delete a Product only if it has never been sold; sold Products must
/// be deactivated instead to keep history intact.
pub async fn delete_product(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    product_id: Uuid,
) -> Result<(), AppError> {
    if repo.delete_product(organization_id, product_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("product not found".into()))
    }
}

pub async fn delete_variant(
    repo: &dyn CatalogRepository,
    organization_id: Uuid,
    variant_id: Uuid,
) -> Result<(), AppError> {
    if repo.delete_variant(organization_id, variant_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("variant not found".into()))
    }
}

fn required_text(value: &str, field: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(AppError::BadRequest(format!("{field} is required")))
    } else {
        Ok(trimmed.to_string())
    }
}

fn optional_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn build_variant(
    organization_id: Uuid,
    product_id: Uuid,
    command: &CreateVariantCommand,
) -> Result<Variant, AppError> {
    Variant::validate_price_minor_units(command.price_minor_units)
        .map_err(|message| AppError::BadRequest(message.to_string()))?;
    let name = match &command.name {
        Some(name) if !name.trim().is_empty() => name.trim().to_string(),
        _ => "Default".to_string(),
    };
    Ok(Variant {
        id: Uuid::new_v4(),
        organization_id,
        product_id,
        name,
        price_minor_units: command.price_minor_units,
        sku: optional_text(command.sku.clone()),
        barcode: optional_text(command.barcode.clone()),
        stockable: command.stockable,
        is_active: true,
        has_been_sold: false,
    })
}

fn ensure_unique_variant_identifiers(variants: &[Variant]) -> Result<(), AppError> {
    let mut skus = HashSet::new();
    let mut barcodes = HashSet::new();
    for variant in variants {
        if let Some(sku) = &variant.sku {
            if !skus.insert(sku) {
                return Err(AppError::Conflict(format!(
                    "duplicate SKU in request: {sku}"
                )));
            }
        }
        if let Some(barcode) = &variant.barcode {
            if !barcodes.insert(barcode) {
                return Err(AppError::Conflict(format!(
                    "duplicate barcode in request: {barcode}"
                )));
            }
        }
    }
    Ok(())
}

fn build_modifier_group(
    organization_id: Uuid,
    product_id: Uuid,
    command: &CreateModifierGroupCommand,
) -> Result<ModifierGroupDetail, AppError> {
    let name = required_text(&command.name, "modifier group name")?;
    ModifierGroup::validate_selection_rules(
        command.required,
        command.min_selections,
        command.max_selections,
    )
    .map_err(|message| AppError::BadRequest(message.to_string()))?;

    let group = ModifierGroup {
        id: Uuid::new_v4(),
        organization_id,
        product_id,
        name,
        required: command.required,
        min_selections: command.min_selections,
        max_selections: command.max_selections,
    };
    let mut modifiers = Vec::with_capacity(command.modifiers.len());
    for modifier_command in &command.modifiers {
        let modifier_name = required_text(&modifier_command.name, "modifier name")?;
        modifiers.push(Modifier {
            id: Uuid::new_v4(),
            organization_id,
            modifier_group_id: group.id,
            name: modifier_name,
            price_delta_minor_units: modifier_command.price_delta_minor_units,
        });
    }
    Ok(ModifierGroupDetail { group, modifiers })
}
