use nsh_base::tooltip;
use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::stores::app_state::Store;
use crate::stores::servers::Server;
use crate::theme;
use crate::ui::components::avatar::avatar;
#[component]
pub fn Sidebar() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let servers = store.servers.by_id();

    scroll().bg(theme::SIDEBAR_BG).w_14().child(
        view()
            .gap_1()
            .w_full()
            .flex_col()
            .items_center()
            .child(each(
                move || {
                    let mut list = servers.get().into_values().collect::<Vec<_>>();
                    list.sort_by(|a, b| a.created_at.cmp(&b.created_at)); // oldest first
                    list
                },
                |server| server.id.clone(),
                |server, _index| server_item().server(move || server.get()),
            )),
    )
}

#[derive(Clone, PartialEq, Props)]
struct ServerItemProps {
    server: Prop<Server>,
}
#[component]
fn ServerItem(props: ServerItemProps) -> impl IntoElement {
    let store: Store = use_context::<Store>().expect("Store context missing");

    let server = props.server.get();

    let selected_server_id = store.servers.selected_id();
    let selected_channel_id = store.channels.selected_id();
    let server_id = server.id.clone();
    let press_id = server_id.clone();
    let hovered = signal(false);

    view()
        .px_1()
        .rounded_md()
        .bg(move || {
            if selected_server_id.get().as_deref() == Some(server_id.as_str()) {
                rgba(0xffffff1f)
            } else {
                rgba(0)
            }
        })
        .on_press(move |_: &PressEvent| {
            selected_server_id.set(Some(press_id.clone()));
            selected_channel_id.set(Some(props.server.get().default_channel_id));
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(
            avatar()
                .avatar(server.avatar)
                .cdn_size(50)
                .hovered(hovered)
                .size_10(),
        )
        .tooltip(
            tooltip()
                .placement(Placement::Right)
                .rounded_md()
                .bg(rgb(0x111827))
                .px_2()
                .py_1()
                .child(text(server.name).text_color(white())),
        )
}
