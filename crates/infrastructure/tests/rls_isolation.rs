use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use uuid::Uuid;

/// Database seam: Row-Level Security organization isolation (ADR 0003).
///
/// This test verifies the core invariant: data from one Organization is
/// physically invisible to another Organization's session, even if application
/// code forgets to filter. It requires a running Postgres (docker-compose.dev.yml).
#[tokio::test]
async fn cross_organization_read_is_fail_closed() {
    // Single connection so the session-level organization context set with
    // set_config applies to every following query in this test.
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect("postgres://nukar:nukar_dev_password@127.0.0.1:5432/nukar")
        .await
        .expect("failed to connect to Postgres");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("run migrations");

    // Switch to the non-owner, non-superuser application role: superusers and
    // table owners bypass RLS even with FORCE ROW LEVEL SECURITY (ADR 0003).
    sqlx::query("SET ROLE nukar_app")
        .execute(&pool)
        .await
        .expect("assume app role");

    let org_a_id = Uuid::new_v4();
    let org_b_id = Uuid::new_v4();

    // Insert each organization with its own RLS context set.
    set_context(&pool, org_a_id).await;
    sqlx::query(
        "INSERT INTO organizations (id, organization_id, name, currency, timezone, is_active)
         VALUES ($1, $2, 'Org A', 'IDR', 'Asia/Jakarta', TRUE)",
    )
    .bind(org_a_id)
    .bind(org_a_id)
    .execute(&pool)
    .await
    .expect("insert org A");

    set_context(&pool, org_b_id).await;
    sqlx::query(
        "INSERT INTO organizations (id, organization_id, name, currency, timezone, is_active)
         VALUES ($1, $2, 'Org B', 'IDR', 'Asia/Jakarta', TRUE)",
    )
    .bind(org_b_id)
    .bind(org_b_id)
    .execute(&pool)
    .await
    .expect("insert org B");

    // Session A: set RLS context to Org A.
    set_context(&pool, org_a_id).await;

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
    set_context(&pool, org_b_id).await;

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

    // Cleanup rows under the admin role (bypasses RLS), so tests stay isolated.
    sqlx::query("RESET ROLE")
        .execute(&pool)
        .await
        .expect("reset role");
    sqlx::query("DELETE FROM organizations WHERE id = $1 OR id = $2")
        .bind(org_a_id)
        .bind(org_b_id)
        .execute(&pool)
        .await
        .expect("delete test organizations");
}

async fn set_context(pool: &PgPool, organization_id: Uuid) {
    // PostgreSQL does not accept bind parameters in SET; set_config takes them.
    sqlx::query("SELECT set_config('app.current_organization_id', $1, false)")
        .bind(organization_id.to_string())
        .execute(pool)
        .await
        .expect("set organization context");
}
