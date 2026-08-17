use crate::store::Store;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum Role {
    Admin,
    Worker,
    User
}



// impl Worker {
//     pub fn apply_store() {
//         St
//     }
// }