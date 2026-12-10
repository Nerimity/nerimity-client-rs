use nsh_base::tooltip;
use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::avatar::avatar;
use crate::colors;
use crate::stores::store::Store;
#[component]
pub fn Sidebar() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let servers = store.servers.by_id();

    scroll().bg(colors::SIDEBAR).w_14().child(each(
        move || {
            let mut list = servers.get().into_values().collect::<Vec<_>>();
            list.sort_by(|a, b| a.created_at.cmp(&b.created_at)); // oldest first
            list
        },
        |server| server.id.clone(),
        |server, _index| {
            view()
                .child(avatar().avatar(server.get().avatar).size_10())
                .tooltip(
                    tooltip()
                        .placement(Placement::Right)
                        .rounded_md()
                        .bg(rgb(0x111827))
                        .px_2()
                        .py_1()
                        .child(text(server.get().name).text_color(white())),
                )
        },
    ))
}
