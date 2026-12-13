use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

use nsh_core::element::{Signal, signal};

use crate::{config, http_client::http_client, raw_structs::RawMessage};

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct User {
    pub id: String,
    pub username: String,
    pub avatar: Option<String>,
    pub hex_color: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::PropEnum)]

enum MessageStatus {
    #[default]
    Sending,
    Sent,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct MessageLocal {
    status: MessageStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct Message {
    pub id: String,
    pub content: Option<String>,
    pub created_by: User,
    pub channel_id: String,
    pub local: Option<MessageLocal>,
}

#[derive(Clone, Copy)]
pub struct MessagesStore {
    by_channel_id: Signal<HashMap<String, Signal<Vec<Message>>>>,
}

pub struct SendMessageOptions {
    pub channel_id: String,
    pub content: String,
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
    pub fn insert(&self, channel_id: &str, new_message: Message) {
        self.by_channel_id.update(|messages| {
            let channel_messages = messages.get(channel_id);
            if let Some(channel_messages) = channel_messages {
                channel_messages.update(|channel_messages| {
                    channel_messages.push(new_message);
                });
            }
        });
    }

    pub fn send_message(&self, options: SendMessageOptions) {
        let message_id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before 1970")
            .as_millis()
            .to_string();

        let message = Message {
            channel_id: options.channel_id.clone(),
            id: message_id,
            content: Some(options.content),
            created_by: User {
                id: "123".to_string(),
                username: "uwu".to_string(),
                avatar: None,
                hex_color: "#ffff".to_string(),
            },
            local: Some(MessageLocal::default()),
        };
        self.insert(&options.channel_id, message);
    }
}
