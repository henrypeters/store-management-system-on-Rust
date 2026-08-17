use std::collections::HashMap;
use std::fs;
use std::path::Path;
use crate::management_system::Manager;
use crate::store::Store;
use uuid::Uuid;

pub const FILE_PATH: &str = "storage/data.json";

pub fn load_storage() -> HashMap<Uuid, Store> {
    if !Path::new(FILE_PATH).exists() {
        panic!("The storage path does not exist");
    }

    let content = fs::read_to_string(FILE_PATH).expect("Failed to read file");

    let result = match serde_json::from_str(&content) {
        Ok(value) => value,
        Err(_) => HashMap::new()
    };

    result
}

pub fn save_data(data: &HashMap<Uuid, Store>) -> std::io::Result<()> {
    let json = match serde_json::to_string_pretty(data) {
        Ok(data) => data,
        Err(_) => return Err(std::io::Error::other("Failed to serialize file"))
    };

    let write = match  fs::write(FILE_PATH, json) {
        Ok(()) => (),
        Err(_) => return Err(std::io::Error::other("Failed to write file"))
    };

    Ok(write)
}