use std::collections::HashMap;

use nsh_core::element::{Signal, signal};

use crate::api::api_types::RawUser;

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct User {
    pub id: String,
    pub username: String,
    pub avatar: Option<String>,
    pub hex_color: String,
}

impl From<RawUser> for User {
    fn from(raw: RawUser) -> Self {
        Self {
            id: raw.id,
            username: raw.username,
            avatar: raw.avatar,
            hex_color: raw.hex_color,
        }
    }
}

#[derive(Clone, Copy)]
pub struct UserStore {
    by_id: Signal<HashMap<String, User>>,
}

impl UserStore {
    pub fn new() -> Self {
        Self {
            by_id: signal(HashMap::new()),
        }
    }

    pub fn by_id(&self) -> Signal<HashMap<String, User>> {
        self.by_id
    }

    pub fn insert(&self, user: User) {
        self.by_id.update(|users: &mut HashMap<String, User>| {
            users.insert(user.id.clone(), user);
        });
    }
}
