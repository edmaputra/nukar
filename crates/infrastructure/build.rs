fn main() {
    // `sqlx::migrate!` embeds migration files at compile time. Without this,
    // Cargo does not notice added or edited migrations and tests run against
    // stale embedded SQL.
    println!("cargo:rerun-if-changed=migrations");
}
