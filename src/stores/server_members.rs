use std::collections::HashMap;

use nsh_core::element::{JsObject, Signal, signal};

use crate::{
    api::api_types::RawServerMember,
    stores::{store::Store, users::User},
    ui::hooks::current_server::CurrentServerHook,
};

#[derive(Clone, Debug, PartialEq, Eq, Default, JsObject)]
pub struct ServerMember {
    pub id: String,
    pub nickname: Option<String>,
    pub server_id: Option<String>,
    pub user_id: String,
    pub role_ids: Vec<String>,
}

impl ServerMember {
    pub fn user(&self, store: Store) -> Option<User> {
        store
            .users
            .by_id()
            .with(|users| users.get(&self.user_id).cloned())
    }

    pub fn top_color(&self, current_server_hook: &CurrentServerHook) -> Option<String> {
        current_server_hook.sorted_roles().with(|roles| {
            roles
                .iter()
                .filter(|role| self.role_ids.contains(&role.id))
                .find_map(|role| role.hex_color.clone())
        })
    }
}

impl From<RawServerMember> for ServerMember {
    fn from(raw: RawServerMember) -> Self {
        Self {
            id: raw.id,
            nickname: raw.nickname,
            server_id: raw.server_id,
            user_id: raw.user.id,
            role_ids: raw.role_ids,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ServerMemberStore {
    by_server_id: Signal<HashMap<String, HashMap<String, ServerMember>>>,
}

impl ServerMemberStore {
    pub fn new() -> Self {
        Self {
            by_server_id: signal(HashMap::new()),
        }
    }

    pub fn by_server_id(&self) -> Signal<HashMap<String, HashMap<String, ServerMember>>> {
        self.by_server_id
    }
    pub fn server_members_vec(&self, server_id: &str) -> Vec<ServerMember> {
        self.by_server_id.with(|servers| {
            servers
                .get(server_id)
                .map(|members| members.values().cloned().collect())
                .unwrap_or_default()
        })
    }

    pub fn insert(&self, raw: RawServerMember, store: &Store) {
        store.users.insert(raw.user.clone().into());
        self.by_server_id.update(|servers| {
            if let Some(server_id) = raw.server_id.clone() {
                servers
                    .entry(server_id)
                    .or_default()
                    .insert(raw.user.id.clone(), raw.into());
            }
        });
    }
}
