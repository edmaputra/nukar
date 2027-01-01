use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use nukar_server::build_app;

mod common;
use common::*;

async fn login_owner(app: &axum::Router, email: &str) -> String {
    login_token(app, email, PASSWORD).await
}

#[tokio::test]
async fn owner_creates_catalog_category_products_variants_modifier_groups_and_modifiers() {
    let pool = setup().await;
    let organization_id = seed_organization(&pool, "Cafe Catalog").await;
    let owner_email = format!("catalog-owner-{}@example.com", Uuid::new_v4());
    let owner_id = seed_user(&pool, &owner_email).await;
    let _membership = seed_membership(&pool, organization_id, owner_id, "owner").await;
    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let token = login_owner(&app, &owner_email).await;

    // Category create.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/categories",
            Some(json!({ "name": "Drinks" })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "category body: {body}");
    let category_id = body["id"].as_str().unwrap().to_string();

    // Product with variants and modifier groups in one create call.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(json!({
                "name": "Es Kopi Gula Aren",
                "description": "Iced palm sugar coffee",
                "category_id": category_id,
                "variants": [
                    {
                        "name": "Regular",
                        "price_minor_units": 22000,
                        "sku": "KOPI-REG",
                        "barcode": "8991001",
                        "stockable": false
                    },
                    {
                        "name": "Large",
                        "price_minor_units": 28000,
                        "sku": "KOPI-LRG",
                        "barcode": "8991002",
                        "stockable": false
                    }
                ],
                "modifier_groups": [
                    {
                        "name": "Sugar Level",
                        "required": true,
                        "min_selections": 1,
                        "max_selections": 1,
                        "modifiers": [
                            { "name": "Less Sugar", "price_delta_minor_units": 0 },
                            { "name": "Normal Sugar", "price_delta_minor_units": 0 }
                        ]
                    },
                    {
                        "name": "Extras",
                        "required": false,
                        "min_selections": 0,
                        "max_selections": 3,
                        "modifiers": [
                            { "name": "Extra Shot", "price_delta_minor_units": 8000 }
                        ]
                    }
                ]
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "product body: {body}");
    let product_id = body["id"].as_str().unwrap().to_string();
    assert_eq!(body["name"], "Es Kopi Gula Aren");
    assert_eq!(body["description"], "Iced palm sugar coffee");
    assert_eq!(body["category_id"], category_id);
    assert_eq!(body["variants"].as_array().unwrap().len(), 2);
    assert_eq!(body["variants"][1]["price_minor_units"], 28000);
    assert_eq!(body["variants"][1]["sku"], "KOPI-LRG");
    assert_eq!(body["variants"][1]["barcode"], "8991002");
    assert_eq!(body["variants"][1]["stockable"], false);
    assert_eq!(body["modifier_groups"].as_array().unwrap().len(), 2);
    assert_eq!(body["modifier_groups"][0]["required"], true);
    assert_eq!(body["modifier_groups"][0]["min_selections"], 1);
    assert_eq!(body["modifier_groups"][0]["max_selections"], 1);
    assert_eq!(
        body["modifier_groups"][0]["modifiers"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        body["modifier_groups"][1]["modifiers"][0]["price_delta_minor_units"],
        8000
    );

    // Read/list product detail.
    let (status, body) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/products/{product_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "get product body: {body}");
    assert_eq!(body["variants"].as_array().unwrap().len(), 2);
    let (status, body) = send(&app, request("GET", "/api/v1/products", None, Some(&token))).await;
    assert_eq!(status, StatusCode::OK, "list products body: {body}");
    assert!(body
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["id"] == product_id));
    let (status, body) = send(
        &app,
        request("GET", "/api/v1/categories", None, Some(&token)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "list categories body: {body}");
    assert!(body
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["name"] == "Drinks"));

    // Product with no Variants gets one implicit default Variant.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(json!({
                "name": "Plastic Bag",
                "default_price_minor_units": 500,
                "default_sku": "BAG-01",
                "default_stockable": true
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "default variant body: {body}");
    assert_eq!(body["variants"].as_array().unwrap().len(), 1);
    assert_eq!(body["variants"][0]["name"], "Default");
    assert_eq!(body["variants"][0]["price_minor_units"], 500);
    assert_eq!(body["variants"][0]["sku"], "BAG-01");
    assert_eq!(body["variants"][0]["stockable"], true);

    // Add a Variant to an existing Product through the dedicated endpoint.
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/products/{product_id}/variants"),
            Some(json!({
                "name": "XL",
                "price_minor_units": 32000,
                "sku": "KOPI-XL",
                "barcode": "8991003",
                "stockable": false
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "add variant body: {body}");
    let variant_id = body["id"].as_str().unwrap().to_string();

    // Add a ModifierGroup then a Modifier through the dedicated endpoints.
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/products/{product_id}/modifier-groups"),
            Some(json!({
                "name": "Ice Level",
                "required": true,
                "min_selections": 1,
                "max_selections": 1,
                "modifiers": [
                    { "name": "Less Ice", "price_delta_minor_units": 0 }
                ]
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "add group body: {body}");
    let group_id = body["id"].as_str().unwrap().to_string();
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/modifier-groups/{group_id}/modifiers"),
            Some(json!({ "name": "No Ice", "price_delta_minor_units": 500 })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "add modifier body: {body}");
    assert_eq!(body["name"], "No Ice");

    // Invalid selection rules are rejected.
    let (status, _) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/products/{product_id}/modifier-groups"),
            Some(json!({
                "name": "Broken Rules",
                "required": false,
                "min_selections": 3,
                "max_selections": 2
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Deactivation keeps records (not deletes).
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/products/{product_id}/deactivate"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "deactivate product body: {body}");
    assert_eq!(body["is_active"], false);
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/variants/{variant_id}/deactivate"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "deactivate variant body: {body}");
    assert_eq!(body["is_active"], false);
    let (status, body) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/products/{product_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "get deactivated product body: {body}"
    );
    assert_eq!(body["is_active"], false);
    assert!(body["variants"]
        .as_array()
        .unwrap()
        .iter()
        .all(|v| v["is_active"] == false));

    cleanup(&pool, &[owner_id], &[organization_id]).await;
}

#[tokio::test]
async fn catalog_identifiers_are_unique_per_organization_only() {
    let pool = setup().await;
    let org_a = seed_organization(&pool, "Org A").await;
    let org_b = seed_organization(&pool, "Org B").await;
    let owner_a_email = format!("owner-a-{}@example.com", Uuid::new_v4());
    let owner_b_email = format!("owner-b-{}@example.com", Uuid::new_v4());
    let owner_a = seed_user(&pool, &owner_a_email).await;
    let owner_b = seed_user(&pool, &owner_b_email).await;
    let _m_a = seed_membership(&pool, org_a, owner_a, "owner").await;
    let _m_b = seed_membership(&pool, org_b, owner_b, "owner").await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let token_a = login_owner(&app, &owner_a_email).await;
    let token_b = login_owner(&app, &owner_b_email).await;

    let product_payload = |sku: &str, barcode: &str| {
        json!({
            "name": "Packaged Snack",
            "variants": [{
                "name": "Default",
                "price_minor_units": 12000,
                "sku": sku,
                "barcode": barcode,
                "stockable": true
            }]
        })
    };

    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(product_payload("SNACK-001", "8992001")),
            Some(&token_a),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "org A product body: {body}");
    let product_a_id = body["id"].as_str().unwrap().to_string();

    // Same SKU in same Organization -> conflict.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(product_payload("SNACK-001", "8992999")),
            Some(&token_a),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Same barcode in same Organization -> conflict.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(product_payload("SNACK-002", "8992001")),
            Some(&token_a),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Same SKU and barcode in another Organization -> allowed.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(product_payload("SNACK-001", "8992001")),
            Some(&token_b),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "org B product body: {body}");

    // Cross-Organization read is fail-closed (RLS hides Org A's Product).
    let (status, _) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/products/{product_a_id}"),
            None,
            Some(&token_b),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, body) = send(
        &app,
        request("GET", "/api/v1/products", None, Some(&token_b)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body
        .as_array()
        .unwrap()
        .iter()
        .any(|product| product["id"] == product_a_id));

    cleanup(&pool, &[owner_a, owner_b], &[org_a, org_b]).await;
}

#[tokio::test]
async fn cashier_can_read_catalog_but_cannot_mutate_it() {
    let pool = setup().await;
    let organization_id = seed_organization(&pool, "Cafe Roles").await;
    let owner_email = format!("owner-{}@example.com", Uuid::new_v4());
    let cashier_email = format!("cashier-{}@example.com", Uuid::new_v4());
    let owner_id = seed_user(&pool, &owner_email).await;
    let cashier_id = seed_user(&pool, &cashier_email).await;
    let _owner_membership = seed_membership(&pool, organization_id, owner_id, "owner").await;
    let _cashier_membership = seed_membership(&pool, organization_id, cashier_id, "cashier").await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let cashier_token = login_owner(&app, &cashier_email).await;

    let (status, _) = send(
        &app,
        request("GET", "/api/v1/categories", None, Some(&cashier_token)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(
        &app,
        request("GET", "/api/v1/products", None, Some(&cashier_token)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/categories",
            Some(json!({ "name": "Forbidden" })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(json!({ "name": "Forbidden Product" })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    cleanup(&pool, &[owner_id, cashier_id], &[organization_id]).await;
}

#[tokio::test]
async fn delete_only_succeeds_for_never_sold_and_deactivate_is_separate() {
    let pool = setup().await;
    let organization_id = seed_organization(&pool, "Cafe Delete Rules").await;
    let owner_email = format!("delete-owner-{}@example.com", Uuid::new_v4());
    let owner_id = seed_user(&pool, &owner_email).await;
    let _membership = seed_membership(&pool, organization_id, owner_id, "owner").await;
    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let token = login_owner(&app, &owner_email).await;

    // Never-sold Product can be truly deleted.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(json!({
                "name": "Never Sold Item",
                "variants": [{
                    "price_minor_units": 10000,
                    "sku": "NEVER-1",
                    "barcode": "8993001"
                }]
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "product body: {body}");
    let never_sold_id = body["id"].as_str().unwrap().to_string();
    let (status, _) = send(
        &app,
        request(
            "DELETE",
            &format!("/api/v1/products/{never_sold_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/products/{never_sold_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Sold Product/Variant cannot be truly deleted; deactivate instead.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/products",
            Some(json!({
                "name": "Sold Item",
                "variants": [{
                    "price_minor_units": 15000,
                    "sku": "SOLD-1",
                    "barcode": "8993002"
                }]
            })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "sold product body: {body}");
    let sold_product_id: Uuid = body["id"].as_str().unwrap().parse().unwrap();
    let sold_variant_id: Uuid = body["variants"][0]["id"].as_str().unwrap().parse().unwrap();

    sqlx::query("UPDATE products SET has_been_sold = TRUE WHERE id = $1")
        .bind(sold_product_id)
        .execute(&pool)
        .await
        .expect("mark product sold");
    sqlx::query("UPDATE variants SET has_been_sold = TRUE WHERE id = $1")
        .bind(sold_variant_id)
        .execute(&pool)
        .await
        .expect("mark variant sold");

    let (status, body) = send(
        &app,
        request(
            "DELETE",
            &format!("/api/v1/products/{sold_product_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "delete sold product body: {body}"
    );
    let (status, body) = send(
        &app,
        request(
            "DELETE",
            &format!("/api/v1/variants/{sold_variant_id}"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "delete sold variant body: {body}"
    );

    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/products/{sold_product_id}/deactivate"),
            None,
            Some(&token),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "deactivate sold product body: {body}"
    );
    assert_eq!(body["is_active"], false);

    cleanup(&pool, &[owner_id], &[organization_id]).await;
}
