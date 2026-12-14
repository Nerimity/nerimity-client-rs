use std::collections::HashMap;

use nsh_core::element::{Signal, signal};

use crate::api::api_types::RawServer;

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
pub struct ServersStore {
    by_id: Signal<HashMap<String, Server>>,
    selected_id: Signal<Option<String>>,
}

impl ServersStore {
    pub fn new() -> Self {
        Self {
            by_id: signal(HashMap::new()),
            selected_id: signal(None),
        }
    }

    pub fn by_id(&self) -> Signal<HashMap<String, Server>> {
        self.by_id
    }
    pub fn selected_id(&self) -> Signal<Option<String>> {
        self.selected_id
    }

    pub fn insert(&self, server: Server) {
        self.by_id.update(|servers| {
            servers.insert(server.id.clone(), server);
        });
    }
}
