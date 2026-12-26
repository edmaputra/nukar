use std::net::SocketAddr;

use tokio::net::TcpListener;

/// Development defaults match deploy/compose/docker-compose.dev.yml.
const DEFAULT_DATABASE_URL: &str =
    "postgres://nukar:nukar_dev_password@127.0.0.1:5432/nukar";
const DEFAULT_PORT: u16 = 3000;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| DEFAULT_DATABASE_URL.to_string());
    let pool = nukar_infrastructure::persistence::postgres::connect(&database_url).await?;
    nukar_infrastructure::persistence::postgres::migrate(&pool).await?;

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(addr).await?;
    println!("nukar-server listening on http://{addr}");

    axum::serve(listener, nukar_api::routes::router()).await?;
    Ok(())
}
