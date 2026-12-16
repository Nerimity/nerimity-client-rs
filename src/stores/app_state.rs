use crate::stores::{
    account::AccountStore, channels::ChannelsStore, messages::MessagesStore,
    server_members::ServerMemberStore, users::UserStore,
};

use super::servers::ServersStore;

#[derive(Clone, Copy)]
pub struct AppState {
    pub servers: ServersStore,
    pub channels: ChannelsStore,
    pub messages: MessagesStore,
    pub account: AccountStore,
    pub server_members: ServerMemberStore,
    pub users: UserStore,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            servers: ServersStore::new(),
            channels: ChannelsStore::new(),
            messages: MessagesStore::new(),
            account: AccountStore::new(),
            server_members: ServerMemberStore::new(),
            users: UserStore::new(),
        }
    }
}
