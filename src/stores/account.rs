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
}

impl AccountStore {
    pub fn new() -> Self {
        Self { user: signal(None) }
    }

    pub fn user(&self) -> Signal<Option<User>> {
        self.user
    }

    pub fn set_user(&self, raw_user: RawUser) {
        self.user.set(Some(raw_user.into()));
    }
}
