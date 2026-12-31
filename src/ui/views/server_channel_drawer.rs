use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::api::api_types::ChannelType;
use crate::stores::channels::Channel;
use crate::stores::store::Store;
use crate::ui::components::basic_item::basic_item;
use crate::ui::components::cdn_icon::cdn_icon;
use crate::ui::hooks::current_server::CurrentServerHook;
use crate::utils::router::NavigationMode;
use crate::{Router, theme};
#[component]
pub fn ServerChannelDrawer() -> impl IntoElement {
    let store = use_context::<Store>().unwrap();
    let current_server = use_context::<CurrentServerHook>().unwrap();
    let channels = store.channels;
    let servers = store.servers;

    scroll()
        .bg(theme::DRAWER_BG)
        .flex_1()
        .child(view().gap_1().flex_1().flex_col().child(each(
            move || {
                current_server
                    .server()
                    .get()
                    .map(|s| s.sorted_channels(&channels))
                    .unwrap_or_default()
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

    let is_category = computed(move || {
        let kind = props
            .channel
            .get()
            .r#type
            .and_then(|t| ChannelType::try_from(t).ok());
        matches!(kind, Some(ChannelType::Category))
    });
    let selected = computed(move || selected_id.get().as_deref() == Some(channel_id.as_str()));

    basic_item()
        .px_1()
        .pointer_events(move || {
            if is_category.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .py_1()
        .selected(selected)
        .on_press(move || {
            let channel = props.channel.get();
            let path = format!("/app/servers/{}/{}", channel.server_id.unwrap(), channel.id);
            if let Err(err) = router.navigate(&path, NavigationMode::Push) {
                eprintln!("failed to navigate to {path}: {err}");
            }
        })
        .flex_row()
        .gap_2()
        .items_center()
        .child(when(
            move || props.channel.get().icon.is_some(),
            move || {
                cdn_icon()
                    .icon(move || props.channel.get().icon.unwrap())
                    .size_4()
            },
        ))
        .child(when(
            move || is_category.get(),
            move || {
                text(move || props.channel.get().name.unwrap_or_default())
                    .font_weight(FontWeight::BOLD)
            },
        ))
        .child(when(
            move || !is_category.get(),
            move || {
                text(move || props.channel.get().name.unwrap_or_default())
                    .opacity(move || if selected.get() { 1.0_f32 } else { 0.6 })
                    .font_weight(FontWeight::NORMAL)
            },
        ))
}
