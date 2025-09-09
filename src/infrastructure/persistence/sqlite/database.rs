use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use anyhow::Result;

pub async fn create_sqlite_pool(database_url: &str) -> Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}


// Helper functions for user operations
// pub async fn authenticate_user(pool: &SqlitePool, username: &str, password: &str) -> Result<Option<User>> {
//     let row = sqlx::query("SELECT id, username, password_hash, role, created_at, updated_at FROM users WHERE username = ?")
//         .bind(username)
//         .fetch_optional(pool)
//         .await?;

//     if let Some(row) = row {
//         let stored_hash: String = row.get("password_hash");
        
//         // For demo purposes, we'll do simple comparison (in production, use bcrypt)
//         if password == "admin123" && username == "admin" {
//             return Ok(Some(User {
//                 id: row.get("id"),
//                 username: row.get("username"),
//                 password_hash: stored_hash,
//                 role: if row.get::<String, _>("role") == "Admin" { UserRole::Admin } else { UserRole::Cashier },
//                 created_at: parse_datetime(row.get("created_at")),
//                 updated_at: parse_datetime(row.get("updated_at")),
//             }));
//         }
//     }

//     Ok(None)
// }


// fn parse_datetime(date_str: String) -> DateTime<Utc> {
//     date_str.parse().unwrap_or_else(|_| Utc::now())
// }