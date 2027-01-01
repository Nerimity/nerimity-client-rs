use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::api::api_types::ChannelType;
use crate::stores::channels::Channel;
use crate::stores::store::Store;
use crate::theme;
use crate::ui::components::channel_icon::channel_icon;
use crate::ui::components::item::item;
use crate::ui::hooks::current_server::CurrentServerHook;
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

    let selected_id = store.channels.selected_id();
    let channel_id = props.channel.get().id.clone();

    let is_category = computed(move || {
        let kind = ChannelType::try_from(props.channel.get().r#type).ok();
        matches!(kind, Some(ChannelType::Category))
    });
    let selected = computed(move || selected_id.get().as_deref() == Some(channel_id.as_str()));

    when(
        move || is_category.get(),
        move || {
            item()
                .px_1()
                .pl_2()
                .pointer_events(PointerEvents::None)
                .py_1()
                .selected(selected)
                .flex_row()
                .gap_2()
                .items_center()
                .child(
                    channel_icon()
                        .channel_type(
                            ChannelType::try_from(props.channel.get().r#type)
                                .unwrap_or(ChannelType::default()),
                        )
                        .icon(move || props.channel.get().icon)
                        .size_4(),
                )
                .child(
                    text(move || props.channel.get().name.unwrap_or_default())
                        .font_weight(FontWeight::NORMAL)
                        .opacity(1.0_f32)
                        .style_when(
                            move || is_category.get(),
                            |s| s.font_weight(FontWeight::BOLD),
                        ),
                )
        },
    )
    .otherwise(move || {
        item()
            .href(move || {
                let channel = props.channel.get();
                Some(format!(
                    "/app/servers/{}/{}",
                    channel.server_id.unwrap(),
                    channel.id
                ))
            })
            .px_1()
            .pl_2()
            .py_1()
            .selected(selected)
            .flex_row()
            .gap_2()
            .items_center()
            .child(
                channel_icon()
                    .channel_type(
                        ChannelType::try_from(props.channel.get().r#type)
                            .unwrap_or(ChannelType::default()),
                    )
                    .icon(move || props.channel.get().icon)
                    .size_4(),
            )
            .child(
                text(move || props.channel.get().name.unwrap_or_default())
                    .font_weight(FontWeight::NORMAL)
                    .opacity(move || if selected.get() { 1.0_f32 } else { 0.6 }),
            )
    })
}
