use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

/// Database seam: Row-Level Security organization isolation (ADR 0003).
///
/// This test verifies the core invariant: data from one Organization is
/// physically invisible to another Organization's session, even if application
/// code forgets to filter. It requires a running Postgres (docker-compose.dev.yml).
#[sqlx::test]
async fn cross_organization_read_is_fail_closed() {
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect("postgres://nukar:nukar_dev_password@localhost:5432/nukar")
        .await
        .expect("failed to connect to Postgres");

    let org_a_id = Uuid::new_v4();
    let org_b_id = Uuid::new_v4();

    // Insert two organizations directly (bypassing RLS for setup as the table owner).
    sqlx::query(
        r#"INSERT INTO organizations (id, name, currency, timezone, is_active)
           VALUES ($1, 'Org A', 'IDR', 'Asia/Jakarta', TRUE),
                  ($2, 'Org B', 'IDR', 'Asia/Jakarta', TRUE)"#,
    )
    .bind(org_a_id)
    .bind(org_b_id)
    .execute(&pool)
    .await
    .expect("insert organizations");

    // Session A: set RLS context to Org A.
    sqlx::query("SET LOCAL app.current_organization_id = $1")
        .bind(org_a_id.to_string())
        .execute(&pool)
        .await
        .expect("set org A context");

    // Org A can see itself.
    let row_a: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM organizations WHERE id = $1")
        .bind(org_a_id)
        .fetch_optional(&pool)
        .await
        .expect("org A reads itself");
    assert!(
        row_a.is_some(),
        "org A should be able to read its own row"
    );
    assert_eq!(row_a.unwrap().0, org_a_id);

    // Session B: set RLS context to Org B.
    sqlx::query("SET LOCAL app.current_organization_id = $1")
        .bind(org_b_id.to_string())
        .execute(&pool)
        .await
        .expect("set org B context");

    // Org B must NOT see Org A's row (fail-closed isolation).
    let result: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM organizations WHERE id = $1")
        .bind(org_a_id)
        .fetch_optional(&pool)
        .await
        .expect("org B reads org A");
    assert!(
        result.is_none(),
        "cross-organization read must return nothing (fail-closed)"
    );
}
