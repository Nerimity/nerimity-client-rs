use serde::Deserialize;

use crate::stores::messages::{Message, User};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawServer {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub hex_color: String,
    pub created_at: u64,
    pub default_channel_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawChannel {
    pub id: String,
    pub name: Option<String>,
    pub server_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawUser {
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

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawMessage {
    pub id: String,
    pub content: Option<String>,
    pub created_by: RawUser,
    pub channel_id: String,
    pub created_at: i64,
}
impl From<RawMessage> for Message {
    fn from(raw: RawMessage) -> Self {
        Self {
            id: raw.id,
            content: raw.content,
            created_by: raw.created_by.into(),
            channel_id: raw.channel_id,
            created_at: raw.created_at,
            local: None,
        }
    }
}
