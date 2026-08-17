use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::product::Product;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Warehouse {
    pub products: Vec<Product>,
}

impl Warehouse {
    pub fn new() -> Self {
        Self {
            products: vec![]
        }
    }

    pub fn stock_warehouse(&mut self, product: Product) {
        self.products.push(product);
    }

    // pub fn update_product(&mut self, _product: Product) {
    //     let product = self.products.iter().find(|product| product.id == _product.id).unwrap();

    //     product = _product
    // }

    pub fn remove_from_warehouse(&mut self, id: Uuid) {

        let index = self.products.iter().position(|product| product.id == id).unwrap();

        self.products.remove(index);
    }
}