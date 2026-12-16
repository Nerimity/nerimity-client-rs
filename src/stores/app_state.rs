use crate::stores::{
    account::AccountStore, channels::ChannelsStore, messages::MessagesStore,
    server_members::ServerMemberStore, server_roles::ServerRoleStore,
    user_presences::UserPresenceStore, users::UserStore,
};

use super::servers::ServersStore;

#[derive(Clone, Copy)]
pub struct AppState {
    pub servers: ServersStore,
    pub server_members: ServerMemberStore,
    pub server_roles: ServerRoleStore,
    pub channels: ChannelsStore,
    pub messages: MessagesStore,
    pub account: AccountStore,
    pub users: UserStore,
    pub user_presences: UserPresenceStore,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            servers: ServersStore::new(),
            server_members: ServerMemberStore::new(),
            server_roles: ServerRoleStore::new(),
            channels: ChannelsStore::new(),
            messages: MessagesStore::new(),
            account: AccountStore::new(),
            users: UserStore::new(),
            user_presences: UserPresenceStore::new(),
        }
    }
}
