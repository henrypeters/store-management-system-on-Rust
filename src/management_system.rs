use std::collections::HashMap;

use crate::store::Store;
use crate::warehouse::Warehouse;
use crate::roles::{role::Role, worker::Worker};

use crate::file_storage::{load_storage, save_data};

use uuid::Uuid;

pub struct Manager {
    pub collections: HashMap<Uuid, Store>
}


impl Manager {

    pub fn new() -> Self {
        let storage = load_storage();

        if !storage.is_empty() {
            Self {
                collections: storage
            }
        }else {
            Self { 
                collections: HashMap::new() 
            }
        }
    }

    pub fn add_store(&mut self, id: Uuid, store: Store) {
        self.collections.insert(id, store);
        let data = &self.collections;
        save_data(data);
    }
}