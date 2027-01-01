use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use nukar_server::build_app;

mod common;
use common::*;

#[tokio::test]
async fn owner_creates_cashier_user_with_store_scopes() {
    let pool = setup().await;
    let organization_id = seed_organization(&pool, "Cafe Cashier").await;
    let store_a = seed_store(&pool, organization_id, "Front Counter").await;
    let store_b = seed_store(&pool, organization_id, "Back Counter").await;
    let owner_email = format!("cashier-owner-{}@example.com", Uuid::new_v4());
    let owner_id = seed_user(&pool, &owner_email).await;
    let _owner_membership = seed_membership(&pool, organization_id, owner_id, "owner").await;
    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);

    let owner_body = login(&app, &owner_email, PASSWORD).await;
    let owner_token = owner_body["access_token"].as_str().unwrap().to_string();

    let cashier_email = format!("cashier-{}@example.com", Uuid::new_v4());
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/memberships",
            Some(json!({
                "email": cashier_email,
                "password": "cashier-password-123",
                "store_ids": [store_a, store_b]
            })),
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create cashier body: {body}");
    let cashier_user_id: Uuid = body["user_id"].as_str().unwrap().parse().unwrap();
    assert_eq!(body["email"], cashier_email);
    assert_eq!(body["organization_id"], organization_id.to_string());
    assert_eq!(body["role"], "cashier");
    assert_eq!(body["user_created"], true);
    let returned_stores = body["store_ids"].as_array().unwrap();
    assert_eq!(returned_stores.len(), 2);
    assert!(returned_stores.iter().any(|id| id == &store_a.to_string()));
    assert!(returned_stores.iter().any(|id| id == &store_b.to_string()));

    // New Cashier can sign in and receives Cashier permissions + Store scopes.
    let cashier_body = login(&app, &cashier_email, "cashier-password-123").await;
    assert_eq!(
        cashier_body["active_organization_id"],
        organization_id.to_string()
    );
    assert_eq!(cashier_body["organizations"][0]["role"], "cashier");
    let cashier_token = cashier_body["access_token"].as_str().unwrap().to_string();
    let claims = decode_jwt_payload(&cashier_token);
    let permissions = claims["permissions"].as_array().unwrap();
    assert!(permissions.iter().any(|p| p == "shift:open"));
    assert!(permissions.iter().any(|p| p == "catalog:read"));
    assert!(!permissions.iter().any(|p| p == "refund:create"));
    let scopes = claims["scopes"].as_array().unwrap();
    assert_eq!(scopes.len(), 2);
    assert!(scopes
        .iter()
        .all(|scope| scope["type"] == "store"
            && scope["organization_id"] == organization_id.to_string()));
    assert!(scopes
        .iter()
        .any(|scope| scope["store_id"] == store_a.to_string()));
    assert!(scopes
        .iter()
        .any(|scope| scope["store_id"] == store_b.to_string()));

    // Duplicate Membership in the same Organization is rejected.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/memberships",
            Some(json!({
                "email": cashier_email,
                "password": "another-password-123",
                "store_ids": [store_a]
            })),
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "duplicate membership body: {body}"
    );

    // Unknown Store id is rejected.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/memberships",
            Some(json!({
                "email": format!("other-{}@example.com", Uuid::new_v4()),
                "password": "cashier-password-123",
                "store_ids": [Uuid::new_v4()]
            })),
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Store from another Organization is rejected (RLS hides it).
    let other_org = seed_organization(&pool, "Other Org").await;
    let other_store = seed_store(&pool, other_org, "Other Store").await;
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/memberships",
            Some(json!({
                "email": format!("cross-{}@example.com", Uuid::new_v4()),
                "password": "cashier-password-123",
                "store_ids": [other_store]
            })),
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Platform Operator cannot be attached as a Cashier.
    let operator_email = format!("operator-nocashier-{}@example.com", Uuid::new_v4());
    let operator_id = seed_platform_operator(&pool, &operator_email).await;
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/memberships",
            Some(json!({
                "email": operator_email,
                "password": "cashier-password-123",
                "store_ids": [store_a]
            })),
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "platform operator body: {body}"
    );

    // Cashier cannot create Memberships.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/memberships",
            Some(json!({
                "email": format!("no-perm-{}@example.com", Uuid::new_v4()),
                "password": "cashier-password-123",
                "store_ids": [store_a]
            })),
            Some(&cashier_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    cleanup(
        &pool,
        &[owner_id, cashier_user_id, operator_id],
        &[organization_id, other_org],
    )
    .await;
}

#[tokio::test]
async fn user_can_hold_owner_and_cashier_memberships_in_multiple_organizations() {
    let pool = setup().await;
    let org_a = seed_organization(&pool, "Cafe Owner Org").await;
    let org_b = seed_organization(&pool, "Shop Cashier Org").await;
    let store_b = seed_store(&pool, org_b, "Shop Front").await;

    let user_a_email = format!("multi-owner-{}@example.com", Uuid::new_v4());
    let user_b_email = format!("multi-owner-b-{}@example.com", Uuid::new_v4());
    let user_a_id = seed_user(&pool, &user_a_email).await;
    let user_b_id = seed_user(&pool, &user_b_email).await;
    let _member_a = seed_membership(&pool, org_a, user_a_id, "owner").await;
    let _member_b = seed_membership(&pool, org_b, user_b_id, "owner").await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let owner_b_token = login(&app, &user_b_email, PASSWORD).await["access_token"]
        .as_str()
        .unwrap()
        .to_string();

    // Owner B adds User A as Cashier in Org B with Store scope; no password
    // needed because the platform-wide User already exists.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/memberships",
            Some(json!({
                "email": user_a_email,
                "store_ids": [store_b]
            })),
            Some(&owner_b_token),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "existing user membership body: {body}"
    );
    assert_eq!(body["user_id"], user_a_id.to_string());
    assert_eq!(body["user_created"], false);

    // User A signs in with the original password and sees both Organizations/roles.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({
                "email": user_a_email,
                "password": PASSWORD,
                "organization_id": org_a
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "multi-org login body: {body}");
    let organizations = body["organizations"].as_array().unwrap();
    assert_eq!(organizations.len(), 2);
    assert!(organizations
        .iter()
        .any(|m| m["organization_id"] == org_a.to_string() && m["role"] == "owner"));
    assert!(organizations
        .iter()
        .any(|m| m["organization_id"] == org_b.to_string() && m["role"] == "cashier"));
    let token_a = body["access_token"].as_str().unwrap().to_string();

    // Switching to Org B gives Cashier permissions and Org B Store scope.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/switch-organization",
            Some(json!({ "organization_id": org_b })),
            Some(&token_a),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "switch body: {body}");
    let token_b = body["access_token"].as_str().unwrap().to_string();
    let claims = decode_jwt_payload(&token_b);
    assert_eq!(claims["active_organization_id"], org_b.to_string());
    let permissions = claims["permissions"].as_array().unwrap();
    assert!(permissions.iter().any(|p| p == "shift:open"));
    assert!(!permissions.iter().any(|p| p == "refund:create"));
    let scopes = claims["scopes"].as_array().unwrap();
    assert_eq!(scopes.len(), 1);
    assert_eq!(scopes[0]["type"], "store");
    assert_eq!(scopes[0]["organization_id"], org_b.to_string());
    assert_eq!(scopes[0]["store_id"], store_b.to_string());

    cleanup(&pool, &[user_a_id, user_b_id], &[org_a, org_b]).await;
}
