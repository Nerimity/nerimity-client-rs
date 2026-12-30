use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::stores::channels::Channel;
use crate::stores::store::Store;
use crate::ui::components::basic_item::basic_item;
use crate::utils::router::NavigationMode;
use crate::{Router, theme};
#[component]
pub fn ServerChannelDrawer() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let channels = store.channels;
    let servers = store.servers;

    scroll()
        .bg(theme::DRAWER_BG)
        .flex_1()
        .child(view().gap_1().flex_1().flex_col().child(each(
            move || {
                let selected = servers.selected_id().get().unwrap_or("".to_string());
                let list = channels.channels_by_server_id(&selected);
                list
            },
            |channel| channel.id.clone(),
            |channel, _index| {
                let channel = channel.get();

                channel_item().channel(channel)
            },
        )))
}

#[derive(Clone, PartialEq, Props)]
struct ChannelItemProps {
    channel: Prop<Channel>,
}

#[component]
fn ChannelItem(props: ChannelItemProps) -> impl IntoElement {
    let store: Store = use_context::<Store>().expect("Store context missing");
    let router = use_context::<Router>().expect("could not get router context");

    let selected_id = store.channels.selected_id();
    let channel_id = props.channel.get().id.clone();

    basic_item()
        .px_1()
        .py_1()
        .selected(move || selected_id.get().as_deref() == Some(channel_id.as_str()))
        .on_press(move || {
            let channel = props.channel.get();
            let path = format!("/app/servers/{}/{}", channel.server_id.unwrap(), channel.id);
            if let Err(err) = router.navigate(&path, NavigationMode::Push) {
                eprintln!("failed to navigate to {path}: {err}");
            }
        })
        .child(text(move || props.channel.get().name.unwrap()))
}
