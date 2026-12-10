use super::servers::ServersStore;

#[derive(Clone)]
pub struct Store {
    pub servers: ServersStore,
}

impl Store {
    pub fn new() -> Self {
        Self {
            servers: ServersStore::new(),
        }
    }
}
