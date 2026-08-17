use crate::roles::{role::Role, user::User, worker::Worker};
use uuid::Uuid;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Admin{
    pub id: Uuid,
    pub name: String,
    pub role: Role,
}