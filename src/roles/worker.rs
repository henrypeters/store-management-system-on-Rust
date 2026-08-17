use crate::roles::{role::Role, user::User};
use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum Shifts {
    ClockIn,
    ClockOut
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Worker {
    pub id: Uuid,
    pub name: String,
    pub store_id: Uuid,
    pub shift: Shifts,
    pub role: Role
}
