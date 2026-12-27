use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use base64::Engine;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use nukar_infrastructure::auth::hash_password;
use nukar_infrastructure::persistence::postgres::{connect, migrate};
use nukar_server::build_app;

const DB_URL: &str = "postgres://nukar:nukar_dev_password@127.0.0.1:5432/nukar";
const JWT_SECRET: &str = "test-jwt-secret-32-bytes-minimum-000";
const PASSWORD: &str = "correct-horse-battery-staple";

async fn setup() -> PgPool {
    let pool = connect(DB_URL).await.expect("connect to dev Postgres");
    migrate(&pool).await.expect("run migrations");
    pool
}

async fn seed_organization(pool: &PgPool, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO organizations (id, organization_id, name, currency, timezone, is_active)
         VALUES ($1, $2, $3, 'IDR', 'Asia/Jakarta', TRUE)",
    )
    .bind(id)
    .bind(id)
    .bind(name)
    .execute(pool)
    .await
    .expect("insert organization");
    id
}

async fn seed_store(pool: &PgPool, organization_id: Uuid, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO stores (id, organization_id, name, currency, timezone, is_active)
         VALUES ($1, $2, $3, 'IDR', 'Asia/Jakarta', TRUE)",
    )
    .bind(id)
    .bind(organization_id)
    .bind(name)
    .execute(pool)
    .await
    .expect("insert store");
    id
}

async fn seed_user(pool: &PgPool, email: &str) -> Uuid {
    seed_user_with_flag(pool, email, false).await
}

async fn seed_platform_operator(pool: &PgPool, email: &str) -> Uuid {
    seed_user_with_flag(pool, email, true).await
}

async fn seed_user_with_flag(pool: &PgPool, email: &str, is_platform_operator: bool) -> Uuid {
    let id = Uuid::new_v4();
    let hash = hash_password(PASSWORD, 4);
    sqlx::query(
        "INSERT INTO users (id, email, password_hash, is_platform_operator)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(email)
    .bind(hash)
    .bind(is_platform_operator)
    .execute(pool)
    .await
    .expect("insert user");
    id
}

async fn seed_membership(
    pool: &PgPool,
    organization_id: Uuid,
    user_id: Uuid,
    role: &str,
) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO memberships (id, organization_id, user_id, role)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(organization_id)
    .bind(user_id)
    .bind(role)
    .execute(pool)
    .await
    .expect("insert membership");
    id
}

async fn seed_store_scope(
    pool: &PgPool,
    organization_id: Uuid,
    membership_id: Uuid,
    store_id: Uuid,
) {
    sqlx::query(
        "INSERT INTO membership_store_scopes (id, organization_id, membership_id, store_id)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(organization_id)
    .bind(membership_id)
    .bind(store_id)
    .execute(pool)
    .await
    .expect("insert membership store scope");
}

async fn cleanup(pool: &PgPool, user_ids: &[Uuid], organization_ids: &[Uuid]) {
    for organization_id in organization_ids {
        for statement in [
            "DELETE FROM membership_store_scopes WHERE organization_id = $1",
            "DELETE FROM memberships WHERE organization_id = $1",
            "DELETE FROM stores WHERE organization_id = $1",
            "DELETE FROM organizations WHERE id = $1",
        ] {
            sqlx::query(statement)
                .bind(organization_id)
                .execute(pool)
                .await
                .expect("cleanup organization rows");
        }
    }
    for user_id in user_ids {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(user_id)
            .execute(pool)
            .await
            .expect("cleanup user row");
    }
}

fn request(method: &str, uri: &str, body: Option<Value>, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    builder
        .body(Body::from(body.map(|value| value.to_string()).unwrap_or_default()))
        .expect("build request")
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.expect("send request");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("collect response body")
        .to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).to_string()))
    };
    (status, body)
}

fn decode_jwt_payload(token: &str) -> Value {
    let payload = token.split('.').nth(1).expect("JWT payload segment");
    let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .expect("base64 decode JWT payload");
    serde_json::from_slice(&decoded).expect("parse JWT payload JSON")
}

#[tokio::test]
async fn login_with_email_and_password_issues_effective_access_jwt() {
    let pool = setup().await;
    let organization_id = seed_organization(&pool, "Cafe A").await;
    let user_id = seed_user(&pool, &format!("owner-{}@example.com", Uuid::new_v4())).await;
    let _membership_id = seed_membership(&pool, organization_id, user_id, "owner").await;
    let email: String = sqlx::query_scalar("SELECT email FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .expect("fetch email");

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);

    // Wrong password is rejected.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": email, "password": "wrong-password" })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Correct password signs in and issues a JWT with EffectiveAccess claims.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": email, "password": PASSWORD })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login response: {body}");
    assert_eq!(body["active_organization_id"], organization_id.to_string());
    assert_eq!(body["token_type"], "Bearer");
    assert_eq!(body["organizations"][0]["organization_id"], organization_id.to_string());
    assert_eq!(body["organizations"][0]["role"], "owner");

    let token = body["access_token"].as_str().expect("access_token");
    let claims = decode_jwt_payload(token);
    assert_eq!(claims["sub"], user_id.to_string());
    assert_eq!(claims["email"], email);
    assert_eq!(claims["active_organization_id"], organization_id.to_string());
    let permissions = claims["permissions"].as_array().expect("permissions array");
    assert!(permissions.iter().any(|p| p == "organization:manage"));
    assert!(permissions.iter().any(|p| p == "refund:create"));
    assert!(
        claims["scopes"].as_array().expect("scopes array").iter().any(|scope| {
            scope["type"] == "organization"
                && scope["organization_id"] == organization_id.to_string()
                && scope["store_id"].is_null()
        }),
        "owner scope must carry the Organization root scope: {claims}"
    );
    assert!(claims["exp"].as_u64().unwrap() > claims["iat"].as_u64().unwrap());

    cleanup(&pool, &[user_id], &[organization_id]).await;
}

#[tokio::test]
async fn switch_organization_reissues_token_with_new_scope() {
    let pool = setup().await;
    let org_a = seed_organization(&pool, "Cafe A").await;
    let org_b = seed_organization(&pool, "Shop B").await;
    let store_b = seed_store(&pool, org_b, "Shop B Front").await;
    let user_id = seed_user(&pool, &format!("multi-{}@example.com", Uuid::new_v4())).await;
    let email: String = sqlx::query_scalar("SELECT email FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .expect("fetch email");
    let _member_a = seed_membership(&pool, org_a, user_id, "owner").await;
    let member_b = seed_membership(&pool, org_b, user_id, "cashier").await;
    seed_store_scope(&pool, org_b, member_b, store_b).await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);

    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({
                "email": email,
                "password": PASSWORD,
                "organization_id": org_a
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login response: {body}");
    let token_a = body["access_token"].as_str().unwrap().to_string();
    let claims_a = decode_jwt_payload(&token_a);
    assert_eq!(claims_a["active_organization_id"], org_a.to_string());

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
    assert_eq!(status, StatusCode::OK, "switch response: {body}");
    let token_b = body["access_token"].as_str().unwrap();
    assert_ne!(token_b, token_a);
    assert_eq!(body["active_organization_id"], org_b.to_string());
    let claims_b = decode_jwt_payload(token_b);
    assert_eq!(claims_b["active_organization_id"], org_b.to_string());
    let permissions = claims_b["permissions"].as_array().unwrap();
    assert!(permissions.iter().any(|p| p == "shift:open"));
    assert!(!permissions.iter().any(|p| p == "refund:create"));
    let scopes = claims_b["scopes"].as_array().unwrap();
    assert_eq!(scopes.len(), 1);
    assert_eq!(scopes[0]["type"], "store");
    assert_eq!(scopes[0]["organization_id"], org_b.to_string());
    assert_eq!(scopes[0]["store_id"], store_b.to_string());

    // Switching to an Organization the User does not belong to is forbidden.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/switch-organization",
            Some(json!({ "organization_id": Uuid::new_v4() })),
            Some(&token_a),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "switch random org body: {body}");

    // Switching requires a valid token.
    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/switch-organization",
            Some(json!({ "organization_id": org_b })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    cleanup(&pool, &[user_id], &[org_a, org_b]).await;
}

#[tokio::test]
async fn suspended_organization_is_rejected_on_login_and_switch() {
    let pool = setup().await;
    let org_a = seed_organization(&pool, "Active Org").await;
    let org_b = seed_organization(&pool, "Suspended Org").await;
    sqlx::query("UPDATE organizations SET is_active = FALSE WHERE id = $1")
        .bind(org_b)
        .execute(&pool)
        .await
        .expect("suspend org B");
    let user_id = seed_user(&pool, &format!("suspended-{}@example.com", Uuid::new_v4())).await;
    let email: String = sqlx::query_scalar("SELECT email FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .expect("fetch email");
    let _member_a = seed_membership(&pool, org_a, user_id, "owner").await;
    let _member_b = seed_membership(&pool, org_b, user_id, "owner").await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);

    // Login directly into the suspended Organization is forbidden.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({
                "email": email,
                "password": PASSWORD,
                "organization_id": org_b
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "suspended login body: {body}");

    // Login into the active Organization succeeds...
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({
                "email": email,
                "password": PASSWORD,
                "organization_id": org_a
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "active login body: {body}");
    let token = body["access_token"].as_str().unwrap().to_string();

    // ...but switching to the suspended Organization is forbidden.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/switch-organization",
            Some(json!({ "organization_id": org_b })),
            Some(&token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "suspended switch body: {body}");

    cleanup(&pool, &[user_id], &[org_a, org_b]).await;
}

#[tokio::test]
async fn middleware_uses_verified_claim_for_rls_context() {
    let pool = setup().await;
    let org_a = seed_organization(&pool, "Org A").await;
    let org_b = seed_organization(&pool, "Org B").await;
    let user_id = seed_user(&pool, &format!("rls-{}@example.com", Uuid::new_v4())).await;
    let email: String = sqlx::query_scalar("SELECT email FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pool)
        .await
        .expect("fetch email");
    let _member_a = seed_membership(&pool, org_a, user_id, "owner").await;
    let _member_b = seed_membership(&pool, org_b, user_id, "owner").await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);

    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({
                "email": email,
                "password": PASSWORD,
                "organization_id": org_a
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login response: {body}");
    let token = body["access_token"].as_str().unwrap().to_string();

    // Client-sent organization hints are ignored: active Organization must come
    // from the verified JWT claim, and the DB read runs under that RLS context.
    let request_with_hint = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/auth/me?organization_id={org_b}"))
        .header("authorization", format!("Bearer {token}"))
        .header("x-organization-id", org_b.to_string())
        .body(Body::empty())
        .expect("build request");
    let (status, body) = send(&app, request_with_hint).await;
    assert_eq!(status, StatusCode::OK, "me response: {body}");
    assert_eq!(body["active_organization_id"], org_a.to_string());
    assert_eq!(body["organization"]["id"], org_a.to_string());
    assert_eq!(body["organization"]["name"], "Org A");

    // No token / invalid token is rejected by middleware.
    let (status, _) = send(&app, request("GET", "/api/v1/auth/me", None, None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some("not-a-jwt")),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    cleanup(&pool, &[user_id], &[org_a, org_b]).await;
}

#[tokio::test]
async fn platform_operator_onboards_organization_owner_and_store() {
    let pool = setup().await;
    let operator_email = format!("operator-{}@example.com", Uuid::new_v4());
    let operator_id = seed_platform_operator(&pool, &operator_email).await;
    let owner_email = format!("new-owner-{}@example.com", Uuid::new_v4());

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);

    // Platform Operator signs in with no active Organization / scope.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": operator_email, "password": PASSWORD })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "operator login body: {body}");
    assert!(body["active_organization_id"].is_null());
    let operator_token = body["access_token"].as_str().unwrap().to_string();
    let operator_claims = decode_jwt_payload(&operator_token);
    assert!(operator_claims["active_organization_id"].is_null());
    assert_eq!(operator_claims["scopes"].as_array().unwrap().len(), 0);
    let operator_permissions = operator_claims["permissions"].as_array().unwrap();
    assert!(operator_permissions
        .iter()
        .any(|permission| permission == "platform:organization:manage"));

    // Platform Operator has no Organization metadata through the normal /me route.
    let (status, me_body) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some(&operator_token)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "operator me body: {me_body}");
    assert!(me_body["active_organization_id"].is_null());
    assert!(me_body["organization"].is_null());

    // Onboard Organization + first Owner + first Store in one call.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/platform/organizations",
            Some(json!({
                "name": "Cafe Baru",
                "owner": { "email": owner_email, "password": "owner-password-123" },
                "store": { "name": "Cafe Baru Main", "tax_rate_minor_units": 1100 }
            })),
            Some(&operator_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "onboard body: {body}");
    let organization_id: Uuid = body["organization"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let owner_user_id: Uuid = body["owner"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(body["organization"]["name"], "Cafe Baru");
    assert_eq!(body["organization"]["is_active"], true);
    assert_eq!(body["organization"]["store_count"], 1);
    assert!(!body["organization"]["created_at"].as_str().unwrap().is_empty());
    assert_eq!(body["owner"]["email"], owner_email);
    assert_eq!(body["store"]["name"], "Cafe Baru Main");

    // First Owner can sign in with the credentials chosen at onboarding.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": owner_email, "password": "owner-password-123" })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "owner login body: {body}");
    assert_eq!(body["active_organization_id"], organization_id.to_string());
    assert_eq!(body["organizations"][0]["role"], "owner");
    let owner_token = body["access_token"].as_str().unwrap().to_string();

    // Platform Operator can view Organization profile metadata.
    let (status, body) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/platform/organizations/{organization_id}"),
            None,
            Some(&operator_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "profile body: {body}");
    assert_eq!(body["name"], "Cafe Baru");
    assert_eq!(body["store_count"], 1);
    assert_eq!(body["is_active"], true);

    // Owner has no platform permissions.
    let (status, _) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/platform/organizations/{organization_id}"),
            None,
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/platform/organizations/{organization_id}/suspend"),
            None,
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Platform Operator suspends the Organization; its Owner can no longer sign in.
    let (status, body) = send(
        &app,
        request(
            "POST",
            &format!("/api/v1/platform/organizations/{organization_id}/suspend"),
            None,
            Some(&operator_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "suspend body: {body}");
    assert_eq!(body["is_active"], false);

    // Suspension also takes effect for already-issued tokens.
    let (status, body) = send(
        &app,
        request("GET", "/api/v1/auth/me", None, Some(&owner_token)),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "suspended active-token body: {body}"
    );

    let (status, _) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({
                "email": owner_email,
                "password": "owner-password-123",
                "organization_id": organization_id
            })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Unknown Organization profile returns 404.
    let (status, _) = send(
        &app,
        request(
            "GET",
            &format!("/api/v1/platform/organizations/{}", Uuid::new_v4()),
            None,
            Some(&operator_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    cleanup(&pool, &[operator_id, owner_user_id], &[organization_id]).await;
}

#[tokio::test]
async fn onboarding_adds_membership_for_existing_platform_wide_user() {
    let pool = setup().await;
    let existing_org = seed_organization(&pool, "First Org").await;
    let owner_email = format!("existing-owner-{}@example.com", Uuid::new_v4());
    let existing_user_id = seed_user(&pool, &owner_email).await;
    let _existing_membership = seed_membership(&pool, existing_org, existing_user_id, "owner").await;

    let operator_email = format!("operator-{}@example.com", Uuid::new_v4());
    let operator_id = seed_platform_operator(&pool, &operator_email).await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": operator_email, "password": PASSWORD })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "operator login body: {body}");
    let operator_token = body["access_token"].as_str().unwrap().to_string();

    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/platform/organizations",
            Some(json!({
                "name": "Second Org",
                "owner": { "email": owner_email, "password": "ignored-password-123" },
                "store": { "name": "Second Store" }
            })),
            Some(&operator_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "onboard existing body: {body}");
    assert_eq!(body["owner"]["id"], existing_user_id.to_string());
    let new_org_id: Uuid = body["organization"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();

    // The existing User's original password still works and they now have two Memberships.
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": owner_email, "password": PASSWORD })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "existing owner login body: {body}");
    assert_eq!(body["organizations"].as_array().unwrap().len(), 2);

    cleanup(&pool, &[operator_id, existing_user_id], &[existing_org, new_org_id]).await;
}

#[tokio::test]
async fn owner_cannot_create_organizations() {
    let pool = setup().await;
    let organization_id = seed_organization(&pool, "Existing Org").await;
    let owner_email = format!("plain-owner-{}@example.com", Uuid::new_v4());
    let user_id = seed_user(&pool, &owner_email).await;
    let _membership_id = seed_membership(&pool, organization_id, user_id, "owner").await;

    let app = build_app(pool.clone(), JWT_SECRET.to_string(), 900);
    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(json!({ "email": owner_email, "password": PASSWORD })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "owner login body: {body}");
    let owner_token = body["access_token"].as_str().unwrap().to_string();

    let (status, body) = send(
        &app,
        request(
            "POST",
            "/api/v1/platform/organizations",
            Some(json!({
                "name": "Not Allowed",
                "owner": { "email": "someone@example.com", "password": "owner-password-123" },
                "store": { "name": "Not Allowed Store" }
            })),
            Some(&owner_token),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "owner create org body: {body}");

    cleanup(&pool, &[user_id], &[organization_id]).await;
}
