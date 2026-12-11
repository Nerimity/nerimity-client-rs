use crate::stores::{channels::ChannelsStore, messages::MessagesStore};

use super::servers::ServersStore;

#[derive(Clone)]
pub struct Store {
    pub servers: ServersStore,
    pub channels: ChannelsStore,
    pub messages: MessagesStore,
}

impl Store {
    pub fn new() -> Self {
        Self {
            servers: ServersStore::new(),
            channels: ChannelsStore::new(),
            messages: MessagesStore::new(),
        }
    }
}
