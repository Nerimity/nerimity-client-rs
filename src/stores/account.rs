use nsh_core::element::{Signal, signal};

use crate::{
    raw_structs::{RawServer, RawUser},
    stores::messages::User,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub hex_color: String,
    pub created_at: u64,
}

impl From<RawServer> for Server {
    fn from(raw: RawServer) -> Self {
        Self {
            id: raw.id,
            name: raw.name,
            avatar: raw.avatar,
            hex_color: raw.hex_color,
            created_at: raw.created_at,
        }
    }
}

#[derive(Clone, Copy)]
pub struct AccountStore {
    user: Signal<Option<User>>,
    socket_id: Signal<Option<String>>,
}

impl AccountStore {
    pub fn new() -> Self {
        Self {
            user: signal(None),
            socket_id: signal(None),
        }
    }

    pub fn user(&self) -> Signal<Option<User>> {
        self.user
    }
    pub fn socket_id(&self) -> Signal<Option<String>> {
        self.socket_id
    }
    pub fn set_socket_id(&self, socket_id: Option<String>) {
        self.socket_id.set(socket_id);
    }

    pub fn set_user(&self, raw_user: RawUser) {
        self.user.set(Some(raw_user.into()));
    }
}
