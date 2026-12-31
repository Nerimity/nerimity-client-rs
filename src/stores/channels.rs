use std::collections::HashMap;

use nsh_core::element::{JsObject, Signal, signal};

use crate::api::api_types::{RawChannel, RawChannelPermission};

#[derive(Clone, Debug, PartialEq, Eq, Default, JsObject)]
pub struct Channel {
    pub id: String,
    pub r#type: Option<i32>,
    pub name: Option<String>,
    pub server_id: Option<String>,
    pub permissions: Option<Vec<RawChannelPermission>>,
    pub order: Option<i32>,
    pub category_id: Option<String>,
    pub icon: Option<String>,
}

impl From<RawChannel> for Channel {
    fn from(raw: RawChannel) -> Self {
        Self {
            id: raw.id,
            r#type: raw.r#type,
            name: raw.name,
            server_id: raw.server_id,
            permissions: raw.permissions,
            order: raw.order,
            category_id: raw.category_id,
            icon: raw.icon,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ChannelsStore {
    by_id: Signal<HashMap<String, Channel>>,
    selected_id: Signal<Option<String>>,
}

impl ChannelsStore {
    pub fn new() -> Self {
        Self {
            by_id: signal(HashMap::new()),
            selected_id: signal(None),
        }
    }

    pub fn by_id(&self) -> Signal<HashMap<String, Channel>> {
        self.by_id
    }
    pub fn selected_id(&self) -> Signal<Option<String>> {
        self.selected_id
    }
    pub fn selected(&self) -> Option<Channel> {
        let id = self.selected_id.get()?;
        self.by_id.with(|map| map.get(&id).cloned())
    }

    pub fn insert(&self, channel: Channel) {
        self.by_id.update(|channels| {
            channels.insert(channel.id.clone(), channel);
        });
    }

    pub fn channels_by_server_id(&self, server_id: &str) -> Vec<Channel> {
        self.by_id.with(|map| {
            map.values()
                .filter(|c| c.server_id.as_deref() == Some(server_id))
                .cloned()
                .collect()
        })
    }
}
