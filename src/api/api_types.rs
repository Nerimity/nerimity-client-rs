use nsh_core::element::{JsObject, PropEnum};
use serde::Deserialize;

use crate::stores::messages::Message;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawServer {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub hex_color: String,
    pub created_at: u64,
    pub default_channel_id: String,
    pub default_role_id: String,
    pub created_by_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsObject)]
#[serde(rename_all = "camelCase")]
pub struct RawChannelPermission {
    pub role_id: String,
    pub permissions: i32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawChannel {
    pub id: String,
    pub name: Option<String>,
    pub server_id: Option<String>,
    pub permissions: Option<Vec<RawChannelPermission>>,
    pub order: Option<i32>,
    pub category_id: Option<String>,
    pub icon: Option<String>,
    pub r#type: i32,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Default, PropEnum)]
pub enum ChannelType {
    #[default]
    DmText = 0,
    ServerText = 1,
    Category = 2,
}

impl TryFrom<i32> for ChannelType {
    type Error = i32;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::DmText),
            1 => Ok(Self::ServerText),
            2 => Ok(Self::Category),
            other => Err(other),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawServerMember {
    pub id: String,
    pub nickname: Option<String>,
    pub server_id: Option<String>,
    pub user: RawUser,
    pub role_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawUser {
    pub id: String,
    pub username: String,
    pub avatar: Option<String>,
    pub hex_color: String,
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

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawServerRole {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub order: i32,
    pub hex_color: Option<String>,
    pub font: Option<i32>,
    pub created_by_id: String,
    pub permissions: i32,
    pub server_id: String,
    pub hide_role: bool,
    pub bot_role: Option<bool>,
    pub apply_on_join: Option<bool>,
}

// #[derive(Debug, Deserialize, Clone)]
// pub enum UserPresenceStatus {
//     Offline,
//     Online,
//     LookingToPlay,
//     AwayFromKeyboard,
//     DoNotDisturb,
// }
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawUserPresence {
    pub user_id: String,
    pub status: i32,
}
