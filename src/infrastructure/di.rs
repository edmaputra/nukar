use std::sync::Arc;
use sqlx::SqlitePool;

// Domain layer imports
use crate::domain::{
    repositories::{ProductRepository, ProductPriceRepository, ProductStockRepository},
    usecases::{
        CreateProduct, GetProduct, UpdateProduct, DeleteProduct,
        UpdateProductPrice, GetProductPrice,
        AddStock, RemoveStock, AdjustStock, GetProductStock,
    },
};

use crate::application::services::{
    ProductService, ProductManagementService, ProductPricingService, ProductInventoryService
};

use crate::infrastructure::persistence::sqlite::{
    SqliteProductRepository, SqliteProductPriceRepository, SqliteProductStockRepository
};

pub struct DependencyContainer {
    // Product management (CRUD operations)
    pub create_product_use_case: Arc<dyn CreateProduct>,
    pub get_product_use_case: Arc<dyn GetProduct>,
    pub update_product_use_case: Arc<dyn UpdateProduct>,
    pub delete_product_use_case: Arc<dyn DeleteProduct>,
    
    // Pricing management
    // pub update_product_price_use_case: Arc<dyn UpdateProductPrice>,
    // pub get_product_price_use_case: Arc<dyn GetProductPrice>,
    
    // Inventory management
    // pub add_stock_use_case: Arc<dyn AddStock>,
    // pub remove_stock_use_case: Arc<dyn RemoveStock>,
    // pub adjust_stock_use_case: Arc<dyn AdjustStock>,
    // pub get_product_stock_use_case: Arc<dyn GetProductStock>,
    
    // Legacy service (for backward compatibility)
    // pub legacy_product_service: Arc<ProductService<SqliteProductRepository, SqliteProductPriceRepository, SqliteProductStockRepository>>,
}

impl DependencyContainer {
    pub fn new(pool: SqlitePool) -> Self {
        // Infrastructure layer (outermost) - concrete implementations
        let product_repository = Arc::new(SqliteProductRepository::new(pool.clone()));
        // let price_repository = Arc::new(SqliteProductPriceRepository::new(pool.clone()));
        // let stock_repository = Arc::new(SqliteProductStockRepository::new(pool.clone()));

        let product_management_service = Arc::new(ProductManagementService::new(product_repository.clone()));
        
        // // Application layer - focused services
        // let product_management_service = Arc::new(ProductManagementService::new(
        //     product_repository_impl.clone(),
        // ));
        
        // let product_pricing_service = Arc::new(ProductPricingService::new(
        //     product_repository_impl.clone(),
        //     price_repository.clone(),
        // ));
        
        // let product_inventory_service = Arc::new(ProductInventoryService::new(
        //     product_repository_impl.clone(),
        //     price_repository.clone(),
        //     stock_repository.clone(),
        // ));
        
        // Legacy service for backward compatibility
        // let legacy_service = Arc::new(ProductService::new(
        //     product_repository_impl.clone(),
        //     price_repository.clone(),
        //     stock_repository.clone(),
        // ));
    

        Self {
            // Product management
            create_product_use_case: product_management_service.clone(),
            get_product_use_case: product_management_service.clone(),
            update_product_use_case: product_management_service.clone(),
            delete_product_use_case: product_management_service,
            
            // Pricing
            // update_product_price_use_case: product_pricing_service.clone(),
            // get_product_price_use_case: product_pricing_service,
            
            // // Inventory
            // add_stock_use_case: product_inventory_service.clone(),
            // remove_stock_use_case: product_inventory_service.clone(),
            // adjust_stock_use_case: product_inventory_service.clone(),
            // get_product_stock_use_case: product_inventory_service,
            
            // Legacy
            // legacy_product_service: legacy_service,
        }
    }
}

/// ✅ IMPROVED: Configuration with focused services
pub fn configure_dependencies(cfg: &mut actix_web::web::ServiceConfig, pool: SqlitePool) {
    let container = DependencyContainer::new(pool);

    cfg
        .app_data(actix_web::web::Data::new(container.create_product_use_case))
        .app_data(actix_web::web::Data::new(container.get_product_use_case))
        .app_data(actix_web::web::Data::new(container.update_product_use_case))
        .app_data(actix_web::web::Data::new(container.delete_product_use_case))
        // .app_data(actix_web::web::Data::new(container.update_product_price_use_case))
        // .app_data(actix_web::web::Data::new(container.get_product_price_use_case))
        // .app_data(actix_web::web::Data::new(container.add_stock_use_case))
        // .app_data(actix_web::web::Data::new(container.remove_stock_use_case))
        // .app_data(actix_web::web::Data::new(container.adjust_stock_use_case))
        // .app_data(actix_web::web::Data::new(container.get_product_stock_use_case))
        // .app_data(actix_web::web::Data::new(container.legacy_product_service))
        ;
}
