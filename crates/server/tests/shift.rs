use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use nukar_server::build_app;

mod common;
use common::*;

#[tokio::test]
async fn cashier_opens_and_closes_shift_with_cash_reconciliation() {
    let pool = setup().await;
    let organization_id = seed_organization(&pool, "Cafe Shift").await;
    let store_a = seed_store(&pool, organization_id, "Front Counter").await;
    let store_b = seed_store(&pool, organization_id, "Back Counter").await;

    let cashier_email = format!("shift-cashier-{}@example.com", Uuid::new_v4());
    let cashier_id = seed_user(&pool, &cashier_email).await;
    let cashier_membership = seed_membership(&pool, organization_id, cashier_id, "cashier").await;
    seed_store_scope(&pool, organization_id, cashier_membership, store_a).await;

    let other_cashier_email = format!("shift-other-{}@example.com", Uuid::new_v4());
    let other_cashier_id = seed_user(&pool, &other_cashier_email).await;
    let other_membership = seed_membership(&pool, organization_id, other_cashier_id, "cashier").await;
    seed_store_scope(&pool, organization_id, other_membership, store_a).await;

    let owner_email = format!("shift-owner-{}@example.com", Uuid::new_v4());
    let owner_id = seed_user(&pool, &owner_email).await;
    let _owner_membership = seed_membership(&pool, organization_id, owner_id, "owner").await;

    let other_org = seed_organization(&pool, "Other Shift Org").await;
    let other_store = seed_store(&pool, other_org, "Other Store").await;
    let other_org_cashier_email = format!("shift-other-org-{}@example.com", Uuid::new_v4());
    let other_org_cashier_id = seed_user(&pool, &other_org_cashier_email).await;
    let other_org_membership =
        seed_membership(&pool, other_org, other_org_cashier_id, "cashier").await;
    seed_store_scope(&pool, other_org, other_org_membership, other_store).await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let cashier_token = login_token(&app, &cashier_email, PASSWORD).await;
    let other_cashier_token = login_token(&app, &other_cashier_email, PASSWORD).await;
    let owner_token = login_token(&app, &owner_email, PASSWORD).await;
    let other_org_cashier_token =
        login_token(&app, &other_org_cashier_email, PASSWORD).await;

    // No sale is possible before a Shift is open (current shift is absent).
    let (status, _) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/shifts/current?store_id={store_a}"),
            None,
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Owner cannot open a Cashier Shift.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/shifts/open",
            Some(json!({
                "store_id": store_a,
                "opening_float_minor_units": 150000
            })),
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Cashier cannot open at a Store outside their assigned Store scope.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/shifts/open",
            Some(json!({
                "store_id": store_b,
                "opening_float_minor_units": 150000
            })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Open Shift with counted opening float.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/shifts/open",
            Some(json!({
                "store_id": store_a,
                "opening_float_minor_units": 150000
            })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "open shift body: {body}");
    let shift_id: Uuid = body["id"].as_str().unwrap().parse().unwrap();
    assert_eq!(body["organization_id"], organization_id.to_string());
    assert_eq!(body["store_id"], store_a.to_string());
    assert_eq!(body["cashier_user_id"], cashier_id.to_string());
    assert_eq!(body["status"], "open");
    assert_eq!(body["opening_float_minor_units"], 150000);
    assert!(body["counted_cash_minor_units"].is_null());
    assert!(body["expected_cash_minor_units"].is_null());
    assert!(body["variance_minor_units"].is_null());

    // Current shift is visible now.
    let (status, body) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/shifts/current?store_id={store_a}"),
            None,
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "current shift body: {body}");
    assert_eq!(body["id"], shift_id.to_string());

    // One open Shift per Cashier per Store.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/shifts/open",
            Some(json!({
                "store_id": store_a,
                "opening_float_minor_units": 100000
            })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "duplicate open body: {body}");

    // Cross-Organization read is fail-closed: another Organization's Cashier
    // cannot see or close this Shift.
    let (status, _) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/shifts/{shift_id}/close"),
            Some(json!({ "counted_cash_minor_units": 150000 })),
            Some(&other_org_cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Another Cashier in the same Organization cannot close someone else's Shift.
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/shifts/{shift_id}/close"),
            Some(json!({ "counted_cash_minor_units": 150000 })),
            Some(&other_cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "other cashier close body: {body}");

    // Cashier closes with counted cash reconciled against expected.
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/shifts/{shift_id}/close"),
            Some(json!({ "counted_cash_minor_units": 140000 })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "close shift body: {body}");
    assert_eq!(body["status"], "closed");
    assert_eq!(body["opening_float_minor_units"], 150000);
    assert_eq!(body["counted_cash_minor_units"], 140000);
    assert_eq!(body["expected_cash_minor_units"], 150000);
    assert_eq!(body["variance_minor_units"], -10000);

    // No open Shift remains after closing.
    let (status, _) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/shifts/current?store_id={store_a}"),
            None,
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Closing an already-closed Shift is not found.
    let (status, _) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/shifts/{shift_id}/close"),
            Some(json!({ "counted_cash_minor_units": 140000 })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // A new Shift can be opened after the previous one is closed.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/shifts/open",
            Some(json!({
                "store_id": store_a,
                "opening_float_minor_units": 100000
            })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "second open body: {body}");
    let second_shift_id = body["id"].as_str().unwrap().to_string();
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/shifts/{second_shift_id}/close"),
            Some(json!({ "counted_cash_minor_units": 100000 })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "second close body: {body}");
    assert_eq!(body["variance_minor_units"], 0);

    cleanup(
        &pool,
        &[
            cashier_id,
            other_cashier_id,
            owner_id,
            other_org_cashier_id,
        ],
        &[organization_id, other_org],
    )
    .await;
}
