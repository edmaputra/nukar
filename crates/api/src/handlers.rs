use std::sync::Arc;

use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use nukar_application::authentication::{self, AuthSession, LoginCommand};
use nukar_application::authorization::{
    PERMISSION_CATALOG_MANAGE, PERMISSION_CATALOG_READ, PERMISSION_PLATFORM_MANAGE,
    PERMISSION_PLATFORM_READ, PERMISSION_SHIFT_CLOSE, PERMISSION_SHIFT_OPEN,
    PERMISSION_USER_MANAGE,
};
use nukar_application::catalog::{
    self, CreateModifierCommand, CreateModifierGroupCommand, CreateProductCommand,
    CreateVariantCommand,
};
use nukar_application::membership::{self, CreateCashierMembershipCommand};
use nukar_application::onboarding::{self, OnboardOrganizationCommand};
use nukar_application::shift;
use nukar_application::ports::{
    EffectiveAccess, ModifierGroupDetail, OrganizationProfile, ProductDetail, ScopeSnapshot,
    ScopedContext,
};
use nukar_common::AppError;
use nukar_domain::catalog::{Category, Modifier, Product, Variant};
use nukar_domain::membership::Role;
use nukar_domain::shift::Shift;

use crate::error::ApiError;
use crate::state::AppState;

/// Liveness check: the server is up and ready to serve requests.
pub async fn health() -> &'static str {
    "ok"
}

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
    pub organization_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct SwitchOrganizationPayload {
    pub organization_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct MembershipDto {
    pub organization_id: Uuid,
    pub role: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponseDto {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub active_organization_id: Option<Uuid>,
    pub organizations: Vec<MembershipDto>,
}

#[derive(Debug, Serialize)]
pub struct OrganizationDto {
    pub id: Uuid,
    pub name: String,
    pub currency: String,
    pub timezone: String,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub user_id: Uuid,
    pub email: String,
    pub active_organization_id: Option<Uuid>,
    pub permissions: Vec<String>,
    pub scopes: Vec<ScopeSnapshot>,
    pub organization: Option<OrganizationDto>,
}

#[derive(Debug, Deserialize)]
pub struct OwnerPayload {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct StorePayload {
    pub name: String,
    pub currency: Option<String>,
    pub timezone: Option<String>,
    pub tax_rate_minor_units: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct OnboardOrganizationPayload {
    pub name: String,
    pub currency: Option<String>,
    pub timezone: Option<String>,
    pub owner: OwnerPayload,
    pub store: StorePayload,
}

#[derive(Debug, Serialize)]
pub struct OrganizationProfileDto {
    pub id: Uuid,
    pub name: String,
    pub currency: String,
    pub timezone: String,
    pub is_active: bool,
    pub store_count: i64,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct OnboardedOwnerDto {
    pub id: Uuid,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct OnboardedStoreDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct OnboardOrganizationResponse {
    pub organization: OrganizationProfileDto,
    pub owner: OnboardedOwnerDto,
    pub store: OnboardedStoreDto,
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<AuthResponseDto>, ApiError> {
    let session = authentication::login(
        state.identity.as_ref(),
        state.password_hasher.as_ref(),
        state.token_service.as_ref(),
        LoginCommand {
            email: payload.email,
            password: payload.password,
            organization_id: payload.organization_id,
        },
    )
    .await?;
    Ok(Json(auth_response(session)))
}

pub async fn switch_organization(
    State(state): State<AppState>,
    Extension(current): Extension<EffectiveAccess>,
    Json(payload): Json<SwitchOrganizationPayload>,
) -> Result<Json<AuthResponseDto>, ApiError> {
    let session = authentication::switch_organization(
        state.identity.as_ref(),
        state.token_service.as_ref(),
        &current,
        payload.organization_id,
    )
    .await?;
    Ok(Json(auth_response(session)))
}

pub async fn me(
    Extension(access): Extension<EffectiveAccess>,
    Extension(context): Extension<Arc<dyn ScopedContext>>,
) -> Result<Json<MeResponse>, ApiError> {
    let organization = context
        .current_organization()
        .await?
        .map(|organization| OrganizationDto {
            id: organization.id,
            name: organization.name,
            currency: organization.currency,
            timezone: organization.timezone,
            is_active: organization.is_active,
        });

    Ok(Json(MeResponse {
        user_id: access.user_id,
        email: access.email.clone(),
        active_organization_id: access.active_organization_id,
        permissions: access.permissions.clone(),
        scopes: access
            .accessible_scopes
            .iter()
            .map(ScopeSnapshot::from)
            .collect(),
        organization,
    }))
}

/// Platform Operator onboarding: create an Organization with its first Owner
/// User and first Store atomically.
pub async fn create_organization(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Json(payload): Json<OnboardOrganizationPayload>,
) -> Result<(StatusCode, Json<OnboardOrganizationResponse>), ApiError> {
    access.require_permission(PERMISSION_PLATFORM_MANAGE)?;

    let result = onboarding::onboard_organization(
        state.platform.as_ref(),
        state.password_hasher.as_ref(),
        OnboardOrganizationCommand {
            name: payload.name,
            currency: payload.currency,
            timezone: payload.timezone,
            owner_email: payload.owner.email,
            owner_password: payload.owner.password,
            store_name: payload.store.name,
            store_currency: payload.store.currency,
            store_timezone: payload.store.timezone,
            tax_rate_minor_units: payload.store.tax_rate_minor_units,
        },
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(OnboardOrganizationResponse {
            organization: profile_dto(result.organization),
            owner: OnboardedOwnerDto {
                id: result.owner_user_id,
                email: result.owner_email,
            },
            store: OnboardedStoreDto {
                id: result.store_id,
                name: result.store_name,
            },
        }),
    ))
}

/// Platform Operator views Organization profile metadata.
pub async fn get_organization_profile(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(organization_id): Path<Uuid>,
) -> Result<Json<OrganizationProfileDto>, ApiError> {
    access.require_permission(PERMISSION_PLATFORM_READ)?;
    let profile =
        onboarding::find_organization_profile(state.platform.as_ref(), organization_id).await?;
    Ok(Json(profile_dto(profile)))
}

/// Platform Operator suspends an Organization.
pub async fn suspend_organization(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(organization_id): Path<Uuid>,
) -> Result<Json<OrganizationProfileDto>, ApiError> {
    access.require_permission(PERMISSION_PLATFORM_MANAGE)?;
    let profile =
        onboarding::suspend_organization(state.platform.as_ref(), organization_id).await?;
    Ok(Json(profile_dto(profile)))
}

fn auth_response(session: AuthSession) -> AuthResponseDto {
    AuthResponseDto {
        access_token: session.token,
        token_type: "Bearer",
        expires_in: session.expires_in,
        active_organization_id: session.access.active_organization_id,
        organizations: session
            .organizations
            .into_iter()
            .map(|membership| MembershipDto {
                organization_id: membership.organization_id,
                role: membership.role.as_str().to_string(),
            })
            .collect(),
    }
}

fn profile_dto(profile: OrganizationProfile) -> OrganizationProfileDto {
    OrganizationProfileDto {
        id: profile.id,
        name: profile.name,
        currency: profile.currency,
        timezone: profile.timezone,
        is_active: profile.is_active,
        store_count: profile.store_count,
        created_at: profile.created_at,
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateCategoryPayload {
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct CategoryDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateVariantPayload {
    pub name: Option<String>,
    pub price_minor_units: i64,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    #[serde(default)]
    pub stockable: bool,
}

#[derive(Debug, Serialize)]
pub struct VariantDto {
    pub id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub price_minor_units: i64,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub stockable: bool,
    pub is_active: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateModifierPayload {
    pub name: String,
    pub price_delta_minor_units: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateModifierGroupPayload {
    pub name: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub min_selections: u32,
    pub max_selections: u32,
    #[serde(default)]
    pub modifiers: Vec<CreateModifierPayload>,
}

#[derive(Debug, Serialize)]
pub struct ModifierDto {
    pub id: Uuid,
    pub modifier_group_id: Uuid,
    pub name: String,
    pub price_delta_minor_units: i64,
}

#[derive(Debug, Serialize)]
pub struct ModifierGroupDetailDto {
    pub id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub required: bool,
    pub min_selections: u32,
    pub max_selections: u32,
    pub modifiers: Vec<ModifierDto>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductPayload {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub category_id: Option<Uuid>,
    pub default_price_minor_units: Option<i64>,
    pub default_sku: Option<String>,
    pub default_barcode: Option<String>,
    #[serde(default)]
    pub default_stockable: bool,
    #[serde(default)]
    pub variants: Vec<CreateVariantPayload>,
    #[serde(default)]
    pub modifier_groups: Vec<CreateModifierGroupPayload>,
}

#[derive(Debug, Serialize)]
pub struct ProductDto {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category_id: Option<Uuid>,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct ProductDetailDto {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category_id: Option<Uuid>,
    pub is_active: bool,
    pub variants: Vec<VariantDto>,
    pub modifier_groups: Vec<ModifierGroupDetailDto>,
}

pub async fn list_categories(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
) -> Result<Json<Vec<CategoryDto>>, ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_READ)?;
    let categories = catalog::list_categories(state.catalog.as_ref(), organization_id).await?;
    Ok(Json(categories.into_iter().map(category_dto).collect()))
}

pub async fn create_category(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Json(payload): Json<CreateCategoryPayload>,
) -> Result<(StatusCode, Json<CategoryDto>), ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    let category =
        catalog::create_category(state.catalog.as_ref(), organization_id, payload.name).await?;
    Ok((StatusCode::CREATED, Json(category_dto(category))))
}

pub async fn list_products(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
) -> Result<Json<Vec<ProductDto>>, ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_READ)?;
    let products = catalog::list_products(state.catalog.as_ref(), organization_id).await?;
    Ok(Json(products.into_iter().map(product_dto).collect()))
}

pub async fn create_product(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Json(payload): Json<CreateProductPayload>,
) -> Result<(StatusCode, Json<ProductDetailDto>), ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;

    let command = CreateProductCommand {
        name: payload.name,
        description: payload.description,
        category_id: payload.category_id,
        default_price_minor_units: payload.default_price_minor_units,
        default_sku: payload.default_sku,
        default_barcode: payload.default_barcode,
        default_stockable: payload.default_stockable,
        variants: payload
            .variants
            .into_iter()
            .map(variant_command_from_payload)
            .collect(),
        modifier_groups: payload
            .modifier_groups
            .into_iter()
            .map(modifier_group_command_from_payload)
            .collect(),
    };

    let detail = catalog::create_product(state.catalog.as_ref(), organization_id, command).await?;
    Ok((StatusCode::CREATED, Json(product_detail_dto(detail))))
}

pub async fn get_product(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(product_id): Path<Uuid>,
) -> Result<Json<ProductDetailDto>, ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_READ)?;
    let detail =
        catalog::get_product(state.catalog.as_ref(), organization_id, product_id).await?;
    Ok(Json(product_detail_dto(detail)))
}

pub async fn add_variant(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<CreateVariantPayload>,
) -> Result<(StatusCode, Json<VariantDto>), ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    let variant = catalog::add_variant(
        state.catalog.as_ref(),
        organization_id,
        product_id,
        variant_command_from_payload(payload),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(variant_dto(variant))))
}

pub async fn add_modifier_group(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<CreateModifierGroupPayload>,
) -> Result<(StatusCode, Json<ModifierGroupDetailDto>), ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    let detail = catalog::add_modifier_group(
        state.catalog.as_ref(),
        organization_id,
        product_id,
        modifier_group_command_from_payload(payload),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(modifier_group_detail_dto(detail))))
}

pub async fn add_modifier(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(group_id): Path<Uuid>,
    Json(payload): Json<CreateModifierPayload>,
) -> Result<(StatusCode, Json<ModifierDto>), ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    let modifier = catalog::add_modifier(
        state.catalog.as_ref(),
        organization_id,
        group_id,
        CreateModifierCommand {
            name: payload.name,
            price_delta_minor_units: payload.price_delta_minor_units,
        },
    )
    .await?;
    Ok((StatusCode::CREATED, Json(modifier_dto(modifier))))
}

pub async fn deactivate_product(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(product_id): Path<Uuid>,
) -> Result<Json<ProductDto>, ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    let product =
        catalog::deactivate_product(state.catalog.as_ref(), organization_id, product_id).await?;
    Ok(Json(product_dto(product)))
}

pub async fn deactivate_variant(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(variant_id): Path<Uuid>,
) -> Result<Json<VariantDto>, ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    let variant =
        catalog::deactivate_variant(state.catalog.as_ref(), organization_id, variant_id).await?;
    Ok(Json(variant_dto(variant)))
}

pub async fn delete_product(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(product_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    catalog::delete_product(state.catalog.as_ref(), organization_id, product_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_variant(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(variant_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_CATALOG_MANAGE)?;
    catalog::delete_variant(state.catalog.as_ref(), organization_id, variant_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn require_organization(access: &EffectiveAccess) -> Result<Uuid, AppError> {
    access
        .active_organization_id
        .ok_or_else(|| AppError::Forbidden("no active organization".into()))
}

fn require_org_permission(
    access: &EffectiveAccess,
    permission: &str,
) -> Result<Uuid, ApiError> {
    access.require_permission(permission)?;
    Ok(require_organization(access)?)
}

#[derive(Debug, Deserialize)]
pub struct CreateCashierMembershipPayload {
    pub email: String,
    pub password: Option<String>,
    pub store_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct CashierMembershipDto {
    pub user_id: Uuid,
    pub email: String,
    pub membership_id: Uuid,
    pub organization_id: Uuid,
    pub role: &'static str,
    pub store_ids: Vec<Uuid>,
    pub user_created: bool,
}

/// Owner creates a Cashier User with a Membership in their Organization and
/// assigned Store scope(s). If the email belongs to an existing platform-wide
/// User, a new Cashier Membership is attached without changing credentials.
pub async fn create_cashier_membership(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Json(payload): Json<CreateCashierMembershipPayload>,
) -> Result<(StatusCode, Json<CashierMembershipDto>), ApiError> {
    let organization_id = require_org_permission(&access, PERMISSION_USER_MANAGE)?;
    let created = membership::create_cashier_membership(
        state.memberships.as_ref(),
        state.password_hasher.as_ref(),
        organization_id,
        CreateCashierMembershipCommand {
            email: payload.email,
            password: payload.password,
            store_ids: payload.store_ids,
        },
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(CashierMembershipDto {
            user_id: created.user_id,
            email: created.email,
            membership_id: created.membership_id,
            organization_id,
            role: Role::Cashier.as_str(),
            store_ids: created.store_ids,
            user_created: created.user_created,
        }),
    ))
}

fn variant_command_from_payload(payload: CreateVariantPayload) -> CreateVariantCommand {
    CreateVariantCommand {
        name: payload.name,
        price_minor_units: payload.price_minor_units,
        sku: payload.sku,
        barcode: payload.barcode,
        stockable: payload.stockable,
    }
}

fn modifier_group_command_from_payload(
    payload: CreateModifierGroupPayload,
) -> CreateModifierGroupCommand {
    CreateModifierGroupCommand {
        name: payload.name,
        required: payload.required,
        min_selections: payload.min_selections,
        max_selections: payload.max_selections,
        modifiers: payload
            .modifiers
            .into_iter()
            .map(|modifier| CreateModifierCommand {
                name: modifier.name,
                price_delta_minor_units: modifier.price_delta_minor_units,
            })
            .collect(),
    }
}

fn category_dto(category: Category) -> CategoryDto {
    CategoryDto {
        id: category.id,
        name: category.name,
    }
}

fn product_dto(product: Product) -> ProductDto {
    ProductDto {
        id: product.id,
        name: product.name,
        description: product.description,
        category_id: product.category_id,
        is_active: product.is_active,
    }
}

fn variant_dto(variant: Variant) -> VariantDto {
    VariantDto {
        id: variant.id,
        product_id: variant.product_id,
        name: variant.name,
        price_minor_units: variant.price_minor_units,
        sku: variant.sku,
        barcode: variant.barcode,
        stockable: variant.stockable,
        is_active: variant.is_active,
    }
}

fn modifier_dto(modifier: Modifier) -> ModifierDto {
    ModifierDto {
        id: modifier.id,
        modifier_group_id: modifier.modifier_group_id,
        name: modifier.name,
        price_delta_minor_units: modifier.price_delta_minor_units,
    }
}

fn modifier_group_detail_dto(detail: ModifierGroupDetail) -> ModifierGroupDetailDto {
    ModifierGroupDetailDto {
        id: detail.group.id,
        product_id: detail.group.product_id,
        name: detail.group.name,
        required: detail.group.required,
        min_selections: detail.group.min_selections,
        max_selections: detail.group.max_selections,
        modifiers: detail.modifiers.into_iter().map(modifier_dto).collect(),
    }
}

fn product_detail_dto(detail: ProductDetail) -> ProductDetailDto {
    ProductDetailDto {
        id: detail.product.id,
        name: detail.product.name,
        description: detail.product.description,
        category_id: detail.product.category_id,
        is_active: detail.product.is_active,
        variants: detail.variants.into_iter().map(variant_dto).collect(),
        modifier_groups: detail
            .modifier_groups
            .into_iter()
            .map(modifier_group_detail_dto)
            .collect(),
    }
}

#[derive(Debug, Deserialize)]
pub struct OpenShiftPayload {
    pub store_id: Uuid,
    pub opening_float_minor_units: i64,
}

#[derive(Debug, Deserialize)]
pub struct CloseShiftPayload {
    pub counted_cash_minor_units: i64,
}

#[derive(Debug, Deserialize)]
pub struct CurrentShiftQuery {
    pub store_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct ShiftDto {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub store_id: Uuid,
    pub cashier_user_id: Uuid,
    pub status: &'static str,
    pub opening_float_minor_units: i64,
    pub counted_cash_minor_units: Option<i64>,
    pub expected_cash_minor_units: Option<i64>,
    pub variance_minor_units: Option<i64>,
}

pub async fn open_shift(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Json(payload): Json<OpenShiftPayload>,
) -> Result<(StatusCode, Json<ShiftDto>), ApiError> {
    access.require_permission(PERMISSION_SHIFT_OPEN)?;
    let organization_id = require_organization(&access)?;
    access.require_store_access(organization_id, payload.store_id)?;
    let shift = shift::open_shift(
        state.shifts.as_ref(),
        organization_id,
        payload.store_id,
        access.user_id,
        payload.opening_float_minor_units,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(shift_dto(shift))))
}

pub async fn close_shift(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Path(shift_id): Path<Uuid>,
    Json(payload): Json<CloseShiftPayload>,
) -> Result<Json<ShiftDto>, ApiError> {
    access.require_permission(PERMISSION_SHIFT_CLOSE)?;
    let organization_id = require_organization(&access)?;
    let shift = shift::close_shift(
        state.shifts.as_ref(),
        organization_id,
        shift_id,
        access.user_id,
        payload.counted_cash_minor_units,
    )
    .await?;
    Ok(Json(shift_dto(shift)))
}

pub async fn current_shift(
    State(state): State<AppState>,
    Extension(access): Extension<EffectiveAccess>,
    Query(query): Query<CurrentShiftQuery>,
) -> Result<Json<ShiftDto>, ApiError> {
    access.require_permission(PERMISSION_SHIFT_OPEN)?;
    let organization_id = require_organization(&access)?;
    access.require_store_access(organization_id, query.store_id)?;
    let shift = shift::current_open_shift(
        state.shifts.as_ref(),
        organization_id,
        query.store_id,
        access.user_id,
    )
    .await?
    .ok_or_else(|| ApiError::from(AppError::NotFound("no open shift for this cashier at this store".into())))?;
    Ok(Json(shift_dto(shift)))
}

fn shift_dto(shift: Shift) -> ShiftDto {
    ShiftDto {
        id: shift.id,
        organization_id: shift.organization_id,
        store_id: shift.store_id,
        cashier_user_id: shift.cashier_user_id,
        status: shift.status.as_str(),
        opening_float_minor_units: shift.opening_float_minor_units,
        counted_cash_minor_units: shift.counted_cash_minor_units,
        expected_cash_minor_units: shift.expected_cash_minor_units,
        variance_minor_units: shift.variance_minor_units,
    }
}
