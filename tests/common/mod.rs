use sqlx::SqlitePool;
use tempfile::NamedTempFile;

use nukar::infrastructure::persistence::sqlite::create_sqlite_pool;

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

// Macro to create test app with clean architecture setup
#[macro_export]
macro_rules! create_test_app {
    () => {{
        let (pool, temp_file) = $crate::common::create_test_db().await;
        let app = actix_web::test::init_service(
            actix_web::App::new()
                .wrap(actix_web::middleware::Logger::default())
                .configure(|cfg| nukar::presentation::api::v1::routes::setup_clean_architecture(cfg, pool))
        ).await;
        (app, temp_file)
    }};
}

