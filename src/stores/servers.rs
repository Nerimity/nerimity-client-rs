use std::collections::HashMap;

use nsh_core::element::{JsObject, Signal, signal};

use crate::{
    api::api_types::{ChannelType, RawServer},
    stores::channels::{Channel, ChannelsStore},
};

#[derive(Clone, Debug, PartialEq, Eq, Default, JsObject)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub hex_color: String,
    pub created_at: u64,
    pub default_channel_id: String,
    pub default_role_id: String,
    pub created_by_id: String,

    pub lazy: bool,
}

impl Server {
    pub fn sorted_channels(&self, channels: &ChannelsStore) -> Vec<Channel> {
        let mut sorted: Vec<Channel> = channels.by_id().with(|map| {
            map.values()
                .filter(|c| c.server_id.as_deref() == Some(&self.id))
                .cloned()
                .collect()
        });
        sorted.sort_by_key(|c| c.order);

        let mut top_level = Vec::new();
        let mut by_category: HashMap<String, Vec<Channel>> = HashMap::new();

        for channel in sorted {
            match channel.category_id.clone() {
                Some(category_id) => by_category.entry(category_id).or_default().push(channel),
                None => top_level.push(channel),
            }
        }

        let mut results = Vec::new();

        for channel in top_level {
            let kind = channel.r#type.and_then(|t| ChannelType::try_from(t).ok());
            let children = if matches!(kind, Some(ChannelType::Category)) {
                by_category.remove(&channel.id)
            } else {
                None
            };

            results.push(channel);
            results.extend(children.into_iter().flatten());
        }

        results
    }
}

impl From<RawServer> for Server {
    fn from(raw: RawServer) -> Self {
        Self {
            id: raw.id,
            name: raw.name,
            avatar: raw.avatar,
            hex_color: raw.hex_color,
            created_at: raw.created_at,
            default_channel_id: raw.default_channel_id,
            default_role_id: raw.default_role_id,
            created_by_id: raw.created_by_id,

            lazy: true,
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
