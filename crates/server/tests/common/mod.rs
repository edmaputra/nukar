#![allow(dead_code)]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use base64::Engine;
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use nukar_infrastructure::auth::hash_password;
use nukar_infrastructure::persistence::postgres::{connect, migrate};

pub const DB_URL: &str = "postgres://nukar:nukar_dev_password@127.0.0.1:5432/nukar";
pub const JWT_SECRET: &str = "test-jwt-secret-32-bytes-minimum-000";
pub const PASSWORD: &str = "correct-horse-battery-staple";

pub async fn setup() -> PgPool {
    let pool = connect(DB_URL).await.expect("connect to dev Postgres");
    migrate(&pool).await.expect("run migrations");
    pool
}

pub async fn seed_organization(pool: &PgPool, name: &str) -> Uuid {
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

pub async fn seed_store(pool: &PgPool, organization_id: Uuid, name: &str) -> Uuid {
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

pub async fn seed_user(pool: &PgPool, email: &str) -> Uuid {
    seed_user_with_flag(pool, email, false).await
}

pub async fn seed_platform_operator(pool: &PgPool, email: &str) -> Uuid {
    seed_user_with_flag(pool, email, true).await
}

pub async fn seed_user_with_flag(pool: &PgPool, email: &str, is_platform_operator: bool) -> Uuid {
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

pub async fn seed_membership(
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

pub async fn seed_store_scope(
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

pub async fn cleanup(pool: &PgPool, user_ids: &[Uuid], organization_ids: &[Uuid]) {
    for organization_id in organization_ids {
        for statement in [
            "DELETE FROM modifiers WHERE organization_id = $1",
            "DELETE FROM modifier_groups WHERE organization_id = $1",
            "DELETE FROM variants WHERE organization_id = $1",
            "DELETE FROM products WHERE organization_id = $1",
            "DELETE FROM categories WHERE organization_id = $1",
            "DELETE FROM shifts WHERE organization_id = $1",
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

pub fn request(method: &str, uri: &str, body: Option<Value>, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    builder
        .body(Body::from(
            body.map(|value| value.to_string()).unwrap_or_default(),
        ))
        .expect("build request")
}

pub async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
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

/// Log in with email/password and return the response body.
pub async fn login(app: &Router, email: &str, password: &str) -> Value {
    let (status, body) = send(
        app,
        request(
            "POST",
            "/api/v1/auth/login",
            Some(serde_json::json!({ "email": email, "password": password })),
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "login body: {body}");
    body
}

/// Log in with email/password and return the access token.
pub async fn login_token(app: &Router, email: &str, password: &str) -> String {
    login(app, email, password).await["access_token"]
        .as_str()
        .expect("access_token")
        .to_string()
}

pub fn decode_jwt_payload(token: &str) -> Value {
    let payload = token.split('.').nth(1).expect("JWT payload segment");
    let decoded = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .expect("base64 decode JWT payload");
    serde_json::from_slice(&decoded).expect("parse JWT payload JSON")
}
