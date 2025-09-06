mod domain;
mod application;
mod infrastructure;
mod presentation;
mod database;

use crate::presentation::api::start_api_server;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Starting Nukar POS API server...");
    start_api_server().await?;
    Ok(())
}
