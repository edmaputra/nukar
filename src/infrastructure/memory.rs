use crate::domain::{product::Product, sale::Sale};
use crate::application::{ProductService, SaleService};
use std::sync::Mutex;

pub struct InMemoryDB {
    pub products: Mutex<Vec<Product>>,
    pub sales: Mutex<Vec<Sale>>,
}

impl InMemoryDB {
    pub fn new() -> Self {
        Self {
            products: Mutex::new(vec![]),
            sales: Mutex::new(vec![]),
        }
    }
}

impl ProductService for InMemoryDB {
    fn list_products(&self) -> Vec<Product> {
        self.products.lock().unwrap().clone()
    }
    fn add_product(&mut self, product: Product) {
        self.products.lock().unwrap().push(product);
    }
}

impl SaleService for InMemoryDB {
    fn list_sales(&self) -> Vec<Sale> {
        self.sales.lock().unwrap().clone()
    }
    fn add_sale(&mut self, sale: Sale) {
        self.sales.lock().unwrap().push(sale);
    }
}
