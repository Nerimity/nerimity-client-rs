use std::collections::HashMap;

use nsh_core::element::{Signal, signal};
use serde::Deserialize;

use crate::{config, http_client::http_client};

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct User {
    pub id: String,
    pub username: String,
    pub avatar: Option<String>,
    pub hex_color: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct Message {
    pub id: String,
    pub content: Option<String>,
    pub created_by: User,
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
}
impl From<RawMessage> for Message {
    fn from(raw: RawMessage) -> Self {
        Self {
            id: raw.id,
            content: raw.content,
            created_by: raw.created_by.into(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct MessagesStore {
    by_channel_id: Signal<HashMap<String, Signal<Vec<Message>>>>,
}

impl MessagesStore {
    pub fn new() -> Self {
        Self {
            by_channel_id: signal(HashMap::new()),
        }
    }

    pub fn by_id(&self, channel_id: String) -> Option<Signal<Vec<Message>>> {
        self.by_channel_id
            .with(|messages| messages.get(&channel_id).copied())
    }

    pub fn fetch_messages(&self, channel_id: String) {
        if self.by_id(channel_id.clone()).is_some() {
            return;
        }
        nsh_core::element::Owner::detached().run(|| {
            let message_store = *self;
            nsh_core::prelude::spawn(async move {
                let client = http_client();
                match client
                    .get(format!(
                        "https://nerimity.com/api/channels/{channel_id}/messages?limit=50"
                    ))
                    .header("authorization", config::TOKEN)
                    .fetch_text_body()
                    .await
                {
                    Ok(body) => {
                        match serde_json::from_str::<Vec<RawMessage>>(&body) {
                            Ok(messages) => {
                                println!("response: {:?}", messages);
                                message_store.insert_all(channel_id, messages);
                            }
                            Err(error) => {
                                eprintln!("Failed to parse messages: {error:?}")
                            }
                        };
                    }
                    Err(error) => eprintln!("Failed to fetch messages: {error:?}"),
                }
            });
        });
    }

    pub fn insert_all(&self, channel_id: String, new_messages: Vec<RawMessage>) {
        self.by_channel_id.update(|messages| {
            messages.insert(
                channel_id,
                signal(
                    new_messages
                        .into_iter()
                        .map(Message::from)
                        .collect::<Vec<Message>>(),
                ),
            );
        });
    }
}
