use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

use nsh_core::element::{Signal, signal};

use crate::{
    config, http_client::http_client, raw_structs::RawMessage, stores::account::AccountStore,
};

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct User {
    pub id: String,
    pub username: String,
    pub avatar: Option<String>,
    pub hex_color: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::PropEnum)]

pub enum MessageState {
    #[default]
    Sending,
    Sent,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct MessageLocal {
    pub state: MessageState,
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
    by_channel_id: Signal<HashMap<String, Vec<Message>>>,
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

    pub fn by_id(&self, channel_id: String) -> Option<Vec<Message>> {
        self.by_channel_id
            .with(|messages| messages.get(&channel_id).cloned())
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
                                println!("Fetched Messages from channel: {}", channel_id);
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
                new_messages
                    .into_iter()
                    .map(Message::from)
                    .collect::<Vec<Message>>(),
            );
        });
    }
    pub fn insert(&self, channel_id: &str, new_message: Message) {
        self.by_channel_id.update(|messages| {
            let channel_messages = messages.get_mut(channel_id);
            if let Some(channel_messages) = channel_messages {
                channel_messages.push(new_message);
            }
        });
    }

    pub fn send_message(&self, options: SendMessageOptions, account: &AccountStore) {
        let content = options.content.trim().to_string();
        if content.is_empty() {
            return;
        }

        let message_id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before 1970")
            .as_millis()
            .to_string();

        let Some(user) = account.user().get() else {
            return;
        };

        let message = Message {
            channel_id: options.channel_id.clone(),
            id: message_id.clone(),
            content: Some(content.clone()),
            created_by: user,
            local: Some(MessageLocal::default()),
        };
        self.insert(&options.channel_id, message);

        let channel_id = options.channel_id.clone();
        let content = content.clone();

        let payload = serde_json::json!({
            "content": content,
            "socketId": account.socket_id().get().unwrap_or_default()
        });
        let message_store = *self;

        nsh_core::element::Owner::detached().run(move || {
            nsh_core::prelude::spawn(async move {
                let client = http_client();

                match client
                    .post(format!(
                        "https://nerimity.com/api/channels/{channel_id}/messages"
                    ))
                    .header("authorization", config::TOKEN)
                    .json(&payload)
                    .fetch_text_body()
                    .await
                {
                    Ok(body) => match serde_json::from_str::<RawMessage>(&body) {
                        Ok(raw_message) => {
                            println!("Message Sent!");

                            let sent_message: Message = raw_message.into();

                            message_store.by_channel_id.update(|channels| {
                                if let Some(messages) = channels.get_mut(&sent_message.channel_id) {
                                    if let Some(index) =
                                        messages.iter().position(|message| message.id == message_id)
                                    {
                                        messages[index] = sent_message;
                                    }
                                }
                            });
                        }
                        Err(error) => eprintln!("Failed to parse message: {error:?}"),
                    },
                    Err(error) => eprintln!("Failed to send message: {error:?}"),
                }
            });
        });
    }
}
