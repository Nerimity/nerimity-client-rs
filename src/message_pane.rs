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
                let selected = servers.selected_id().get().unwrap_or("".to_string());
                let list = channels.channels_by_server_id(&selected);
                list
            },
            |channel| channel.id.clone(),
            |channel, _index| {
                let channel = channel.get();

                channel_item()
                    .id(channel.id)
                    .name(channel.name.unwrap_or("".to_string()))
            },
        )))
}

#[derive(Clone, PartialEq, Props)]
struct ChannelItemProps {
    id: String,
    name: String,
}
#[component]
fn ChannelItem(props: ChannelItemProps) -> impl IntoElement {
    let store: Store = use_context::<Store>().expect("Store context missing");

    let selected_id = store.channels.selected_id();
    let channel_id = props.id.clone();
    let press_id = channel_id.clone();

    view()
        .px_1()
        .flex_1()
        .rounded_md()
        .bg(move || {
            if selected_id.get().as_deref() == Some(channel_id.as_str()) {
                rgba(0xffffff1f)
            } else {
                rgba(0)
            }
        })
        .on_press(move |_: &PressEvent| selected_id.set(Some(press_id.clone())))
        .child(text(props.name))
}
