
mod domain {
    pub mod product;
    pub mod sale;
}
mod application;
mod infrastructure;
mod adapters;

use actix_web::{App, HttpServer};
use std::sync::{Arc, Mutex};
use infrastructure::memory::InMemoryDB;
use adapters::http::HttpHandlers;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let db = Arc::new(Mutex::new(InMemoryDB::new()));
    HttpServer::new(move || {
        App::new()
            .configure(|cfg| HttpHandlers::config(cfg, db.clone()))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
