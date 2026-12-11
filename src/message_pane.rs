use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::colors;
use crate::stores::store::Store;
#[component]
pub fn MessagePane() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let channels = store.channels;
    let servers = store.servers;
    let messages = store.messages;

    let selected_channel_id = channels.selected_id();

    effect(move || {
        if let Some(channel_id) = selected_channel_id.get() {
            messages.fetch_messages(channel_id);
        }
    });

    scroll()
        .bg(colors::SIDEBAR)
        .flex_1()
        .child(view().gap_1().w_full().flex_col().child(each(
            move || {
                selected_channel_id
                    .get()
                    .and_then(|channel_id| messages.by_id(channel_id))
                    .map(|message_signal| message_signal.get())
                    .unwrap_or_default()
            },
            |message| message.id.clone(),
            |message, _index| {
                let message = message.get();

                message_item()
                    .id(message.id)
                    .content(message.content.unwrap_or("".to_string()))
            },
        )))
}

#[derive(Clone, PartialEq, Props)]
struct MessageItemProps {
    id: String,
    content: String,
}
#[component]
fn MessageItem(props: MessageItemProps) -> impl IntoElement {
    view().px_1().child(text(props.content))
}
