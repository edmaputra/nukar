use actix_web::web;
use super::handlers;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1")
            // Health check
            .route("/health", web::get().to(handlers::health_check))
            
            // Product routes
            .service(
                web::scope("/products")
                    .route("", web::get().to(handlers::get_products))
                    .route("", web::post().to(handlers::create_product))
                    .route("/{id}", web::get().to(handlers::get_product))
                    .route("/{id}", web::put().to(handlers::update_product))
                    .route("/{id}", web::delete().to(handlers::delete_product))
                    
                    // Stock routes for specific products
                    .route("/{id}/stock", web::get().to(handlers::get_stock_movements))
            )
            
            // Stock management routes
            .service(
                web::scope("/stock")
                    .route("", web::post().to(handlers::create_stock))
                    .route("/expiring", web::get().to(handlers::get_expiring_stock))
                    .route("/expired", web::get().to(handlers::get_expired_stock))
                    .route("/batch/{batch_number}", web::get().to(handlers::get_batch_stock))
            )
            
            // Transaction routes
            .service(
                web::scope("/transactions")
                    .route("", web::get().to(handlers::get_transactions))
                    .route("", web::post().to(handlers::create_transaction))
            )
    );
}
