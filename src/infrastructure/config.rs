use sqlx::{SqlitePool, migrate::MigrateDatabase, Sqlite};

pub struct Config {
    pub database_url: String,
}

impl Config {
    pub fn new() -> Self {
        Self {
            database_url: "sqlite:pos.db".to_string(),
        }
    }
}

pub async fn initialize_database(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    // Create database if it doesn't exist
    if !Sqlite::database_exists(database_url).await.unwrap_or(false) {
        Sqlite::create_database(database_url).await?;
    }

    // Connect to database
    let pool = SqlitePool::connect(database_url).await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
