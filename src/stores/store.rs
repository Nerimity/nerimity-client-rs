use crate::stores::channels::ChannelsStore;

use super::servers::ServersStore;

#[derive(Clone)]
pub struct Store {
    pub servers: ServersStore,
    pub channels: ChannelsStore,
}

impl Store {
    pub fn new() -> Self {
        Self {
            servers: ServersStore::new(),
            channels: ChannelsStore::new(),
        }
    }
}
