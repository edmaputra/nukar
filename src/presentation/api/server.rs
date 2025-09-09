use actix_web::{web, App, HttpServer, middleware::Logger};
use actix_cors::Cors;
use crate::presentation::api::v1;
use crate::infrastructure::persistence::create_sqlite_pool;
use crate::infrastructure::persistence::{
    SqliteProductRepository, SqliteProductPriceRepository, SqliteProductStockRepository
};
use crate::application::services::ProductService;
use std::sync::Arc;

pub async fn start_api_server() -> std::io::Result<()> {
    println!("🚀 Starting Nukar POS API server on http://localhost:8080");
    
    // Create database connection pool
    let pool = create_sqlite_pool("nukar.db").await
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    
    // Create repositories
    let product_repo = SqliteProductRepository::new(pool.clone());
    let price_repo = SqliteProductPriceRepository::new(pool.clone());
    let stock_repo = SqliteProductStockRepository::new(pool.clone());
    
    // Create services
    let product_service = Arc::new(ProductService::new(product_repo, price_repo, stock_repo));
    
    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(web::Data::from(product_service.clone()))
            .app_data(web::Data::new(pool.clone()))
            .wrap(cors)
            .wrap(Logger::default())
            .configure(v1::configure_routes)
            // Static index page for API documentation
            .route("/", web::get().to(api_index))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

async fn api_index() -> actix_web::Result<actix_web::HttpResponse> {
    let html = r#"
<!DOCTYPE html>
<html>
<head>
    <title>Nukar POS API</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 40px; }
        .endpoint { background: #f5f5f5; padding: 10px; margin: 10px 0; border-radius: 5px; }
        .method { font-weight: bold; color: #007acc; }
    </style>
</head>
<body>
    <h1>🛒 Nukar POS API</h1>
    <p>Welcome to the Nukar POS REST API. This API provides endpoints for managing products, transactions, and more.</p>
    
    <h2>Available Endpoints:</h2>
    
    <div class="endpoint">
        <span class="method">GET</span> <code>/api/v1/health</code><br>
        Health check endpoint
    </div>
    
    <h3>Products</h3>
    <div class="endpoint">
        <span class="method">GET</span> <code>/api/v1/products</code><br>
        Get all products
    </div>
    <div class="endpoint">
        <span class="method">GET</span> <code>/api/v1/products/{id}</code><br>
        Get a specific product by ID
    </div>
    <div class="endpoint">
        <span class="method">POST</span> <code>/api/v1/products</code><br>
        Create a new product<br>
        <small>Body: { "code": "string", "name": "string", "description": "string" }</small>
    </div>
    <div class="endpoint">
        <span class="method">PUT</span> <code>/api/v1/products/{id}</code><br>
        Update a product<br>
        <small>Body: { "code": "string", "name": "string", "description": "string" }</small>
    </div>
    <div class="endpoint">
        <span class="method">DELETE</span> <code>/api/v1/products/{id}</code><br>
        Delete a product
    </div>
    
    <h3>Transactions</h3>
    <div class="endpoint">
        <span class="method">GET</span> <code>/api/v1/transactions</code><br>
        Get all transactions
    </div>
    <div class="endpoint">
        <span class="method">POST</span> <code>/api/v1/transactions</code><br>
        Create a new transaction<br>
        <small>Body: { "items": [{"product_id": "string", "quantity": number}], "payment_method": "string", "payment_amount": number }</small>
    </div>
    
    <p><em>Note: Authentication is currently disabled for development purposes.</em></p>
</body>
</html>
    "#;
    
    Ok(actix_web::HttpResponse::Ok()
        .content_type("text/html")
        .body(html))
}
