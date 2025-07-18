use actix_web::{web, HttpResponse, Responder};
use crate::application::{ProductService, SaleService};
use crate::domain::{product::Product, sale::Sale};
use std::sync::Arc;

pub struct HttpHandlers<T: ProductService + SaleService + Send + Sync + 'static> {
    pub service: Arc<Mutex<T>>,
}

use std::sync::Mutex;

impl<T: ProductService + SaleService + Send + Sync + 'static> HttpHandlers<T> {
    pub fn config(cfg: &mut web::ServiceConfig, service: Arc<Mutex<T>>) {
        let handlers = HttpHandlers { service };
        cfg.app_data(web::Data::new(handlers.service.clone()))
            .route("/products", web::get().to(Self::list_products))
            .route("/products", web::post().to(Self::add_product))
            .route("/sales", web::get().to(Self::list_sales))
            .route("/sales", web::post().to(Self::add_sale));
    }

    async fn list_products(data: web::Data<Arc<Mutex<T>>>) -> impl Responder {
        let service = data.lock().unwrap();
        let products = service.list_products();
        HttpResponse::Ok().json(products)
    }

    async fn add_product(product: web::Json<Product>, data: web::Data<Arc<Mutex<T>>>) -> impl Responder {
        let mut service = data.lock().unwrap();
        service.add_product(product.into_inner());
        HttpResponse::Created().finish()
    }

    async fn list_sales(data: web::Data<Arc<Mutex<T>>>) -> impl Responder {
        let service = data.lock().unwrap();
        let sales = service.list_sales();
        HttpResponse::Ok().json(sales)
    }

    async fn add_sale(sale: web::Json<Sale>, data: web::Data<Arc<Mutex<T>>>) -> impl Responder {
        let mut service = data.lock().unwrap();
        service.add_sale(sale.into_inner());
        HttpResponse::Created().finish()
    }
}
