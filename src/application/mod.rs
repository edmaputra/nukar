// Application services and use cases will be defined here.

// Example: Product and Sale service traits

use crate::domain::{product::Product, sale::Sale};

pub trait ProductService {
    fn list_products(&self) -> Vec<Product>;
    fn add_product(&mut self, product: Product);
}

pub trait SaleService {
    fn list_sales(&self) -> Vec<Sale>;
    fn add_sale(&mut self, sale: Sale);
}
