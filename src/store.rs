use std::fmt::format;

use crate::warehouse::Warehouse;
use crate::roles::{role::Role, worker::{Shifts, Worker}, admin::Admin};
use crate::product::{Product};
use crate::file_storage::{load_storage, save_data};
use crate::management_system::Manager;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Store {
    pub id: Uuid,
    pub name: String,
    pub admin: Admin,
    pub warehouse: Warehouse,
    pub workers: Vec<Worker>,
    pub application: Vec<appication_data>
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub enum appication_data {
    Data {
        id: Uuid,
        name: String
    }
}

impl appication_data {
    pub fn about(&self) -> String {
        match self {
            Self::Data { id, name } => format!("ID {}, Username: {}", id, name)
        }
    }

    pub fn get_id(&self) -> String {
        match self {
            Self::Data { id, ..  } => format!("{}", id)
        }
    }

    pub fn get_name(&self) -> String {
        match self {
            Self::Data { name, .. } => format!("{}", name)
        }
    }
}

impl Store {
    pub fn new(admin_name: &str, store_name: &str) -> Self {
        let admin = Admin { 
            id: Uuid::new_v4(),
            name: admin_name.to_string(), 
            role: Role::Admin 
        };
        
        let store = Self {
            id: Uuid::new_v4(),
            name: store_name.to_string(),
            admin,
            warehouse: Warehouse::new(),
            workers: vec![],
            application: vec![]
        };

        let mut manager = Manager::new();
        // manager.collections.insert(store.id, store.clone());
        manager.add_store(store.id, store.clone());

        store
    }

    /// So basically, what I'm doing in this function is to add products under certain conditions, if the product added already exists, 
    /// this function adds the quantity to the previous quantity using the `add_already_existing_products` method but if the product 
    /// added does not exist in the warehouse, this function utilizes the `new()` method of `Product`. 
    pub fn add_product(&mut self, name: &str, price: u32, quantity: Option<u32>) -> Result<(), String> {
        let mut manager = Manager::new();

        let x = self.id;

        let updated_store =  if let Some(store) = manager.collections.get_mut(&x) {

            if let Some(product) = store.warehouse.products.iter_mut().find(|product| product.name.to_lowercase() == name.to_lowercase()) {
                                                                                                     // In this scope, we're checking if the product name about to   
                if let Some(quantity) = quantity {                                              // be added is similar to the names of previous products. And if 
                    product.add_already_existing_products(price, quantity);                          // the name about to be added matches the name of a particular previous product,       
                }else {                                                                              //  we then chanck if the `admin` inputted value for `quantity`, and if he inputted it the previous  
                    return Err(format!("You need to add quantity since product alredy exists"));     // product is then updated that, but if the field(quantity) field is empty, it throws an error
                }                                                                                    //PLEASE NOTE; In this condition scope of checking whether product added matches any previous product, we didn't return OK of Err, meaning we didn't end the condition here.
                                                                                                           // The only thing returned is the cloned `store`. this is because there is a variable containment of `updated_score` housing the whole `if let` statement, and we urgently need to return the `store`, because it has the changes we need, we can't use `self`. Even though self the store also, but it doesn't have the changes we impplemented in this scope. 
                store.clone()                                                                        // PLEASE ALSO NOTE that this scope is just 1/2 of the coditions we're checking. The second scope is just the opposite of what we're checking in this scope
            }else {                                                                                  
                let product = Product::new(name, price);                                    // In this scope, we're saying that when the name of product added doesn't match any previous product name,  
                self.warehouse.stock_warehouse(product);                                             //  then we're adding a new `Product` to the vector/
                                                                                                     //
                manager.add_store(self.id, self.clone());  // self here means the store       //
                return Ok(());                                                                      //
            }

        }else {
            return Err(format!("This store is not initialized"));
        };

        manager.add_store(self.id, updated_store);  // In here we are using the cloned store that was returned in `updated_score` variable
        Ok(())


    } 

    pub fn remove_product(&mut self, id: Uuid) {
        let mut manager = Manager::new();
        self.warehouse.remove_from_warehouse(id);

        manager.add_store(self.id, self.clone());
    }

    pub fn list_products(&self) -> Result<&Vec<Product>, String> {
        if !&self.warehouse.products.is_empty() {
            Ok(&self.warehouse.products)
        }else {
            Err(format!("There's no product"))
        }
    }

    pub fn view_applicants(&self) -> Result<&Vec<appication_data>, String> {
        let applications = &self.application;

        if applications.is_empty() {
            Err(String::from("No apllicants"))
        }else {
            Ok(applications)
        }

        // for applicant in applications {
        //     println!("{}", applicant.about());
        // }

    }

    pub fn employ_all_applicants(&mut self) -> Result<(), String> {
        let aplications = &self.application;

        if aplications.is_empty(){
            Err(format!("No applicants"))
        }else {
            let mut manager = Manager::new();
    
            for application in aplications.clone() {
                let (id, name) = match application {
                    appication_data::Data { id, name } => (id, name)
                };
    
                let worker = Worker {
                    id,
                    name, 
                    store_id: self.id,
                    shift: Shifts::ClockIn,
                    role: Role::Worker
                };
    
                self.workers.push(worker);
            }

            manager.add_store(self.id, self.clone());
    
            Ok(())
        }

    }


    pub fn empploy_an_applicant(&mut self, id: Uuid, name: &str) -> Result<(), String> {

        let mut manager = Manager::new();
        
        match self.application.iter_mut().find(|applicant| **applicant == appication_data::Data { id, name: name.to_string() })  {
            Some(applicant) => {
                let worker = Worker {
                    id,
                    name: applicant.get_name(),
                    store_id: self.id,
                    shift: Shifts::ClockIn,
                    role: Role::Worker
                };
        
                self.workers.push(worker);
                
                manager.add_store(self.id, self.clone());
                
                Ok(())
            },
            None => {
                Err(format!("Failed to employ applicant"))
            }
        }

    }
}
