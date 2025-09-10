use actix_web::{App, middleware::Logger, test, web};
use sqlx::SqlitePool;
use tempfile::NamedTempFile;

use nukar::infrastructure::persistence::sqlite::create_sqlite_pool;
use nukar::presentation::api::v1::routes::setup_clean_architecture;

/// Helper function to create a test database using migrations
pub async fn create_test_db() -> (SqlitePool, NamedTempFile) {
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let db_url = format!("sqlite:{}", temp_file.path().to_str().unwrap());

    let pool = create_sqlite_pool(&db_url)
        .await
        .expect("Failed to create test database");

    // ✅ Use migrations - single source of truth for schema
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    (pool, temp_file)
}

// Helper function to create a test app with a fresh database
// pub async fn create_test_app() -> impl actix_web::dev::Service<
//     actix_web::dev::ServiceRequest,
//     Response = actix_web::dev::ServiceResponse,
//     Error = actix_web::Error,
// > {
//     let (pool, _temp_file) = create_test_db().await;

//     App::new()
//         .wrap(Logger::default())
//         .configure(|cfg| setup_clean_architecture(cfg, pool))
// }
