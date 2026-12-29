use std::net::SocketAddr;

use tokio::net::TcpListener;

use nukar_server::build_app;

/// Development defaults match deploy/compose/docker-compose.dev.yml.
const DEFAULT_DATABASE_URL: &str =
    "postgres://nukar:nukar_dev_password@127.0.0.1:5432/nukar";
const DEFAULT_JWT_SECRET: &str = "dev-jwt-secret-change-me-nukar-32bytes-minimum";
const DEFAULT_PORT: u16 = 3000;
const DEFAULT_TOKEN_TTL_SECONDS: u64 = 900;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| DEFAULT_DATABASE_URL.to_string());
    let pool = nukar_infrastructure::persistence::postgres::connect(&database_url).await?;
    nukar_infrastructure::persistence::postgres::migrate(&pool).await?;

    let jwt_secret =
        std::env::var("JWT_SECRET").unwrap_or_else(|_| DEFAULT_JWT_SECRET.to_string());
    let token_ttl_seconds = std::env::var("ACCESS_TOKEN_TTL_SECONDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_TOKEN_TTL_SECONDS);
    let app = build_app(pool, jwt_secret, token_ttl_seconds);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(addr).await?;
    println!("nukar-server listening on http://{addr}");

    axum::serve(listener, app).await?;
    Ok(())
}
