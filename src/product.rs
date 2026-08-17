use crate::warehouse::Warehouse;
use crate::roles::{worker::Worker, role::Role};

use serde::{Deserialize, Serialize};
use uuid::Uuid;



#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub price: u32,
    pub quantity: u32,
    pub available: bool,
}

impl Product {
    pub fn new( name: &str, price: u32) -> Self {
        Self { 
            id: Uuid::new_v4(), 
            name: name.to_string(), 
            price, 
            quantity: 1,
            available: true 
        }
    }
    
    ////// This function adds a product or products depending on the `quantity` to the to it's already exisiting product.
    /// For example, if there is product A and the admin adds another product A, the quantity would be increased. 
    /// And if by the process of adding product A the admin changes the price, the whole of product A's price would be changed. 
    pub fn add_already_existing_products(&mut self, price: u32, quantity: u32) { 
        self.quantity += quantity;
        self.price = price;
    } 

     pub fn remove_already_existing_products(&mut self, quantity: u32) -> Result<(), String> { 
        match self.quantity.checked_sub(quantity) {
            Some(value) => {
                self.quantity = value;
                Ok(())
            },
            None => Err(format!("We don't have this quantity in warehouse"))
    
        }
    } 
}