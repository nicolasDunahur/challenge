use std::collections::HashMap;
use tokio::sync::RwLock;
use crate::models::Client;

pub struct AppState {
    pub clients: RwLock<HashMap<u32, Client>>,
    pub file_counter: RwLock<u32>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            clients: RwLock::new(HashMap::new()),
            file_counter: RwLock::new(0),
        }
    }
}