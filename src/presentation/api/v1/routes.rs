use actix_web::web;
use super::handlers;


pub fn setup_clean_architecture(cfg: &mut web::ServiceConfig, pool: sqlx::SqlitePool) {
    crate::infrastructure::di::configure_dependencies(cfg, pool);
    
    configure_routes(cfg);
}

fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1")
            .route("/health", web::get().to(health_check))
            .route("/products", web::get().to(handlers::get_all_products))
            .route("/products/{id}", web::get().to(handlers::get_product))
            .route("/products", web::post().to(handlers::create_product))
            .route("/products/{id}", web::put().to(handlers::update_product))
            .route("/products/{id}", web::delete().to(handlers::delete_product))
    );
}


async fn health_check() -> actix_web::Result<actix_web::HttpResponse> {
    Ok(actix_web::HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "nukar-pos-api",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}
