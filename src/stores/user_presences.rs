use std::collections::HashMap;

use nsh_core::element::{Signal, signal};

use crate::api::api_types::RawUserPresence;

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct UserPresence {
    pub user_id: String,
    pub status: i32,
}

impl From<RawUserPresence> for UserPresence {
    fn from(raw: RawUserPresence) -> Self {
        Self {
            user_id: raw.user_id,
            status: raw.status,
        }
    }
}

#[derive(Clone, Copy)]
pub struct UserPresenceStore {
    by_id: Signal<HashMap<String, UserPresence>>,
}

impl UserPresenceStore {
    pub fn new() -> Self {
        Self {
            by_id: signal(HashMap::new()),
        }
    }

    pub fn by_id(&self) -> Signal<HashMap<String, UserPresence>> {
        self.by_id
    }

    pub fn insert(&self, presence: UserPresence) {
        self.by_id
            .update(|presences: &mut HashMap<String, UserPresence>| {
                presences.insert(presence.user_id.clone(), presence);
            });
    }
}
