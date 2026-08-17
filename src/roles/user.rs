use crate::product::Product;
use crate::roles::{role::Role, worker::Worker};
use crate::store::{self, Store, appication_data};
use crate::file_storage::{load_storage, save_data};
use crate::management_system::Manager;
use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct User{
    pub id: Uuid,
    pub name: String,
    pub role: Role,
}

impl User {
    pub fn new(user_name: &str) -> Self {
        Self { 
            id: Uuid::new_v4(), 
            name: user_name.to_string(), 
            role: Role::User 
        }
    }

    pub fn apply(&self, store_id: Uuid)  -> Result<(), String>{
        let mut manager = Manager::new();  // In here, I'm loading the storage, if there is any data(id => Store) in the hashmap, 

        let id = Uuid::new_v4();   // Generating id for the user inorder to apply
        let user_name = &self.name.clone();  // // Getting name of the user inorder to apply


        let store_to_be_updated_in_hashmap: Store = if let Some(store) = manager.collections.get_mut(&store_id) {  // Getting the value `Store` from the key `store_id` so i can add this user's application to the `Store`` struct.
            let apply =  appication_data::Data { 
                id,   // Inserting the id generated
                name: user_name.clone()  // Inserting the name of the user
            };

            store.application.push(apply);
            
            store.clone()
        }else {
            return Err(format!("Store Not Found"));
        };
        
        manager.add_store(store_id, store_to_be_updated_in_hashmap);

        Ok(())
        

    }
     
    pub fn buy(&self, id: Uuid ,product_name: &str, quantity: u32) -> Result<(), String>{
        let mut manager = Manager::new();

        let updated_store = if let Some(store) = manager.collections.get_mut(&id) {

            if let Some(product) = store.warehouse.products.iter_mut().find(|product| product.name.to_lowercase() == product_name.to_lowercase()) {

                match product.remove_already_existing_products(quantity) {
                    Ok(_) => store.clone(),
                    Err(e) => return Err(format!("{}", e))
                }          
                    
            }else {
                return Err(format!("This product does not exist in the store"));
            }

        }else {
            return  Err(format!("This store is not initialized"));
        };
        
        manager.add_store(id, updated_store);
        Ok(())    
    }
}