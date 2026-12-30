use std::collections::HashMap;
use std::sync::Arc;

use nsh_core::element::{Signal, signal};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{
    api::api_types::RawMessage,
    services::message_service::{PostMessageOptions, get_messages, post_message},
    stores::{account::AccountStore, users::User},
};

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
    pub temp_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default, nsh_core::element::JsObject)]
pub struct Message {
    pub id: String,
    pub content: Option<String>,
    pub created_by: User,
    pub channel_id: String,
    pub created_at: i64,
    pub local: Option<MessageLocal>,
}

#[derive(Clone, Copy)]
pub struct MessagesStore {
    by_channel_id: Signal<HashMap<String, Arc<Vec<Message>>>>,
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

    pub fn by_id(&self, channel_id: String) -> Option<Arc<Vec<Message>>> {
        self.by_channel_id
            .with(|messages| messages.get(&channel_id).cloned())
    }

    pub fn contains_channel(&self, channel_id: &str) -> bool {
        self.by_channel_id
            .with(|messages| messages.contains_key(channel_id))
    }

    pub fn fetch_and_store_messages(&self, channel_id: String) {
        if self.contains_channel(&channel_id) {
            return;
        }
        nsh_core::element::Owner::detached().run(|| {
            let message_store = *self;
            nsh_core::prelude::spawn(async move {
                match get_messages(&channel_id).await {
                    Ok(messages) => message_store.insert_all(channel_id, messages),
                    Err(_) => {}
                }
            });
        });
    }

    pub fn insert_all(&self, channel_id: String, new_messages: Vec<RawMessage>) {
        self.by_channel_id.update(|messages| {
            messages.insert(
                channel_id,
                Arc::new(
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
            if let Some(channel_messages) = messages.get_mut(channel_id) {
                Arc::make_mut(channel_messages).push(new_message);
            }
        });
    }

    pub fn send_message(&self, options: SendMessageOptions, account: &AccountStore) {
        let content = options.content.trim().to_string();
        if content.is_empty() {
            return;
        }

        static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

        let message_id = format!("temp-{}", NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed));

        let Some(user) = account.user().get() else {
            return;
        };

        let message = Message {
            channel_id: options.channel_id.clone(),
            id: message_id.clone(),
            content: Some(content.clone()),
            created_by: user,
            created_at: 0,
            local: Some(MessageLocal {
                temp_id: message_id.clone(),
                ..Default::default()
            }),
        };
        self.insert(&options.channel_id, message);

        let channel_id = options.channel_id.clone();
        let content = content.clone();

        let message_store = *self;
        let socket_id = account.socket_id().get().unwrap_or_default();

        nsh_core::element::Owner::detached().run(move || {
            nsh_core::prelude::spawn(async move {
                match post_message(PostMessageOptions {
                    channel_id: channel_id,
                    content: content,
                    socket_id,
                })
                .await
                {
                    Ok(sent_message) => {
                        message_store.by_channel_id.update(|channels| {
                            if let Some(messages) = channels.get_mut(&sent_message.channel_id) {
                                if let Some(index) = Arc::make_mut(messages)
                                    .iter()
                                    .position(|message| message.id == message_id)
                                {
                                    let mut updated: Message = sent_message.into();
                                    updated.local = Some(MessageLocal {
                                        state: MessageState::Sent,
                                        temp_id: message_id.clone(),
                                    });
                                    Arc::make_mut(messages)[index] = updated;
                                }
                            }
                        });
                    }
                    Err(err) => {
                        println!("Failed to send message {:?}", err)
                    }
                }
            });
        });
    }
}
