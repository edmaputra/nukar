use async_trait::async_trait;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use nukar_application::ports::{CatalogRepository, ModifierGroupDetail, ProductDetail};
use nukar_common::AppError;
use nukar_domain::catalog::{Category, Modifier, ModifierGroup, Product, Variant};

use super::{begin_org_tx, db_error};

#[derive(Clone)]
pub struct PostgresCatalogRepository {
    pool: PgPool,
}

impl PostgresCatalogRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type VariantRow = (
    Uuid,
    Uuid,
    Uuid,
    String,
    i64,
    Option<String>,
    Option<String>,
    bool,
    bool,
    bool,
);

type ProductRow = (Uuid, Uuid, Option<Uuid>, String, String, bool, bool);
type GroupRow = (Uuid, Uuid, Uuid, String, bool, i32, i32);

const PRODUCT_COLUMNS: &str =
    "id, organization_id, category_id, name, description, is_active, has_been_sold";
const VARIANT_COLUMNS: &str =
    "id, organization_id, product_id, name, price_minor_units, sku, barcode, stockable, is_active, has_been_sold";

#[async_trait]
impl CatalogRepository for PostgresCatalogRepository {
    async fn create_category(
        &self,
        organization_id: Uuid,
        category: &Category,
    ) -> Result<(), AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        sqlx::query("INSERT INTO categories (id, organization_id, name) VALUES ($1, $2, $3)")
            .bind(category.id)
            .bind(organization_id)
            .bind(&category.name)
            .execute(&mut *tx)
            .await
            .map_err(map_catalog_write_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(())
    }

    async fn list_categories(&self, organization_id: Uuid) -> Result<Vec<Category>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let rows: Vec<(Uuid, Uuid, String)> =
            sqlx::query_as("SELECT id, organization_id, name FROM categories ORDER BY name")
                .fetch_all(&mut *tx)
                .await
                .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(rows.into_iter().map(category_from_row).collect())
    }

    async fn find_category(
        &self,
        organization_id: Uuid,
        category_id: Uuid,
    ) -> Result<Option<Category>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<(Uuid, Uuid, String)> = sqlx::query_as(
            "SELECT id, organization_id, name FROM categories WHERE id = $1",
        )
        .bind(category_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(row.map(category_from_row))
    }

    async fn create_product_detail(
        &self,
        organization_id: Uuid,
        detail: &ProductDetail,
    ) -> Result<(), AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;

        sqlx::query(
            "INSERT INTO products (id, organization_id, category_id, name, description, is_active, has_been_sold)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(detail.product.id)
        .bind(organization_id)
        .bind(detail.product.category_id)
        .bind(&detail.product.name)
        .bind(&detail.product.description)
        .bind(detail.product.is_active)
        .bind(detail.product.has_been_sold)
        .execute(&mut *tx)
        .await
        .map_err(map_catalog_write_error)?;

        for variant in &detail.variants {
            insert_variant(&mut tx, organization_id, variant).await?;
        }

        for group_detail in &detail.modifier_groups {
            insert_modifier_group(&mut tx, organization_id, group_detail).await?;
        }

        tx.commit().await.map_err(db_error)?;
        Ok(())
    }

    async fn find_product_detail(
        &self,
        organization_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<ProductDetail>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let product_row: Option<ProductRow> = sqlx::query_as(&format!(
            "SELECT {PRODUCT_COLUMNS} FROM products WHERE id = $1"
        ))
        .bind(product_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;

        let Some(product_row) = product_row else {
            tx.commit().await.map_err(db_error)?;
            return Ok(None);
        };
        let product = product_from_row(product_row);

        let variant_rows: Vec<VariantRow> = sqlx::query_as(&format!(
            "SELECT {VARIANT_COLUMNS} FROM variants WHERE product_id = $1 ORDER BY name"
        ))
        .bind(product_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(db_error)?;
        let variants = variant_rows.into_iter().map(variant_from_row).collect();

        let group_rows: Vec<GroupRow> = sqlx::query_as(
            "SELECT id, organization_id, product_id, name, required, min_selections, max_selections
             FROM modifier_groups WHERE product_id = $1 ORDER BY created_at",
        )
        .bind(product_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(db_error)?;

        let mut modifier_groups = Vec::with_capacity(group_rows.len());
        for row in group_rows {
            let group = modifier_group_from_row(row);
            let modifier_rows: Vec<(Uuid, Uuid, Uuid, String, i64)> = sqlx::query_as(
                "SELECT id, organization_id, modifier_group_id, name, price_delta_minor_units
                 FROM modifiers WHERE modifier_group_id = $1 ORDER BY created_at",
            )
            .bind(group.id)
            .fetch_all(&mut *tx)
            .await
            .map_err(db_error)?;
            modifier_groups.push(ModifierGroupDetail {
                group,
                modifiers: modifier_rows.into_iter().map(modifier_from_row).collect(),
            });
        }

        tx.commit().await.map_err(db_error)?;
        Ok(Some(ProductDetail {
            product,
            variants,
            modifier_groups,
        }))
    }

    async fn list_products(&self, organization_id: Uuid) -> Result<Vec<Product>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let rows: Vec<ProductRow> = sqlx::query_as(&format!(
            "SELECT {PRODUCT_COLUMNS} FROM products ORDER BY name"
        ))
        .fetch_all(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(rows.into_iter().map(product_from_row).collect())
    }

    async fn add_variant(
        &self,
        organization_id: Uuid,
        variant: &Variant,
    ) -> Result<(), AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        insert_variant(&mut tx, organization_id, variant).await?;
        tx.commit().await.map_err(db_error)?;
        Ok(())
    }

    async fn deactivate_product(
        &self,
        organization_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<Product>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<ProductRow> = sqlx::query_as(&format!(
            "UPDATE products SET is_active = FALSE WHERE id = $1 RETURNING {PRODUCT_COLUMNS}"
        ))
        .bind(product_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        if row.is_some() {
            sqlx::query("UPDATE variants SET is_active = FALSE WHERE product_id = $1")
                .bind(product_id)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        }
        tx.commit().await.map_err(db_error)?;
        Ok(row.map(product_from_row))
    }

    async fn deactivate_variant(
        &self,
        organization_id: Uuid,
        variant_id: Uuid,
    ) -> Result<Option<Variant>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<VariantRow> = sqlx::query_as(&format!(
            "UPDATE variants SET is_active = FALSE WHERE id = $1 RETURNING {VARIANT_COLUMNS}"
        ))
        .bind(variant_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(row.map(variant_from_row))
    }

    async fn add_modifier_group(
        &self,
        organization_id: Uuid,
        group: &ModifierGroup,
        modifiers: &[Modifier],
    ) -> Result<(), AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let detail = ModifierGroupDetail {
            group: group.clone(),
            modifiers: modifiers.to_vec(),
        };
        insert_modifier_group(&mut tx, organization_id, &detail).await?;
        tx.commit().await.map_err(db_error)?;
        Ok(())
    }

    async fn find_modifier_group(
        &self,
        organization_id: Uuid,
        group_id: Uuid,
    ) -> Result<Option<ModifierGroup>, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let row: Option<GroupRow> = sqlx::query_as(
            "SELECT id, organization_id, product_id, name, required, min_selections, max_selections
             FROM modifier_groups WHERE id = $1",
        )
        .bind(group_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(row.map(modifier_group_from_row))
    }

    async fn add_modifier(
        &self,
        organization_id: Uuid,
        modifier: &Modifier,
    ) -> Result<(), AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        insert_modifier(&mut tx, organization_id, modifier).await?;
        tx.commit().await.map_err(db_error)?;
        Ok(())
    }

    async fn delete_product(
        &self,
        organization_id: Uuid,
        product_id: Uuid,
    ) -> Result<bool, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let product: Option<(bool,)> =
            sqlx::query_as("SELECT has_been_sold FROM products WHERE id = $1")
                .bind(product_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db_error)?;
        let Some((product_sold,)) = product else {
            tx.commit().await.map_err(db_error)?;
            return Ok(false);
        };
        if product_sold {
            return Err(AppError::Conflict(
                "product has been sold; deactivate it instead".into(),
            ));
        }
        let sold_variant: Option<(bool,)> = sqlx::query_as(
            "SELECT TRUE FROM variants WHERE product_id = $1 AND has_been_sold = TRUE LIMIT 1",
        )
        .bind(product_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        if sold_variant.is_some() {
            return Err(AppError::Conflict(
                "product has sold variants; deactivate it instead".into(),
            ));
        }
        sqlx::query("DELETE FROM variants WHERE product_id = $1")
            .bind(product_id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        sqlx::query("DELETE FROM products WHERE id = $1")
            .bind(product_id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(true)
    }

    async fn delete_variant(
        &self,
        organization_id: Uuid,
        variant_id: Uuid,
    ) -> Result<bool, AppError> {
        let mut tx = begin_org_tx(&self.pool, organization_id).await?;
        let variant: Option<(bool,)> =
            sqlx::query_as("SELECT has_been_sold FROM variants WHERE id = $1")
                .bind(variant_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db_error)?;
        let Some((variant_sold,)) = variant else {
            tx.commit().await.map_err(db_error)?;
            return Ok(false);
        };
        if variant_sold {
            return Err(AppError::Conflict(
                "variant has been sold; deactivate it instead".into(),
            ));
        }
        sqlx::query("DELETE FROM variants WHERE id = $1")
            .bind(variant_id)
            .execute(&mut *tx)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(true)
    }
}

async fn insert_variant(
    tx: &mut Transaction<'_, Postgres>,
    organization_id: Uuid,
    variant: &Variant,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO variants (id, organization_id, product_id, name, price_minor_units, sku, barcode, stockable, is_active, has_been_sold)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(variant.id)
    .bind(organization_id)
    .bind(variant.product_id)
    .bind(&variant.name)
    .bind(variant.price_minor_units)
    .bind(&variant.sku)
    .bind(&variant.barcode)
    .bind(variant.stockable)
    .bind(variant.is_active)
    .bind(variant.has_been_sold)
    .execute(&mut **tx)
    .await
    .map_err(map_catalog_write_error)?;
    Ok(())
}

async fn insert_modifier(
    tx: &mut Transaction<'_, Postgres>,
    organization_id: Uuid,
    modifier: &Modifier,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO modifiers (id, organization_id, modifier_group_id, name, price_delta_minor_units)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(modifier.id)
    .bind(organization_id)
    .bind(modifier.modifier_group_id)
    .bind(&modifier.name)
    .bind(modifier.price_delta_minor_units)
    .execute(&mut **tx)
    .await
    .map_err(map_catalog_write_error)?;
    Ok(())
}

async fn insert_modifier_group(
    tx: &mut Transaction<'_, Postgres>,
    organization_id: Uuid,
    detail: &ModifierGroupDetail,
) -> Result<(), AppError> {
    let group = &detail.group;
    sqlx::query(
        "INSERT INTO modifier_groups (id, organization_id, product_id, name, required, min_selections, max_selections)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(group.id)
    .bind(organization_id)
    .bind(group.product_id)
    .bind(&group.name)
    .bind(group.required)
    .bind(group.min_selections as i32)
    .bind(group.max_selections as i32)
    .execute(&mut **tx)
    .await
    .map_err(map_catalog_write_error)?;

    for modifier in &detail.modifiers {
        insert_modifier(tx, organization_id, modifier).await?;
    }
    Ok(())
}

fn category_from_row((id, organization_id, name): (Uuid, Uuid, String)) -> Category {
    Category {
        id,
        organization_id,
        name,
    }
}

fn product_from_row(
    (id, organization_id, category_id, name, description, is_active, has_been_sold): ProductRow,
) -> Product {
    Product {
        id,
        organization_id,
        category_id,
        name,
        description,
        is_active,
        has_been_sold,
    }
}

fn variant_from_row(
    (
        id,
        organization_id,
        product_id,
        name,
        price_minor_units,
        sku,
        barcode,
        stockable,
        is_active,
        has_been_sold,
    ): VariantRow,
) -> Variant {
    Variant {
        id,
        organization_id,
        product_id,
        name,
        price_minor_units,
        sku,
        barcode,
        stockable,
        is_active,
        has_been_sold,
    }
}

fn modifier_group_from_row(
    (id, organization_id, product_id, name, required, min_selections, max_selections): GroupRow,
) -> ModifierGroup {
    ModifierGroup {
        id,
        organization_id,
        product_id,
        name,
        required,
        min_selections: min_selections as u32,
        max_selections: max_selections as u32,
    }
}

fn modifier_from_row(
    (id, organization_id, modifier_group_id, name, price_delta_minor_units): (
        Uuid,
        Uuid,
        Uuid,
        String,
        i64,
    ),
) -> Modifier {
    Modifier {
        id,
        organization_id,
        modifier_group_id,
        name,
        price_delta_minor_units,
    }
}

fn map_catalog_write_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(database_error) = &err {
        if database_error.code().as_deref() == Some("23505") {
            return match database_error.constraint() {
                Some("variants_org_sku_unique") => {
                    AppError::Conflict("SKU already exists in this organization".into())
                }
                Some("variants_org_barcode_unique") => {
                    AppError::Conflict("barcode already exists in this organization".into())
                }
                _ => AppError::Conflict("duplicate catalog record".into()),
            };
        }
        if database_error.code().as_deref() == Some("23503") {
            return AppError::BadRequest("referenced catalog record not found".into());
        }
    }
    db_error(err)
}
