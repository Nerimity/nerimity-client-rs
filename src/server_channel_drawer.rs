use nsh_base::tooltip;
use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::avatar::avatar;
use crate::colors;
use crate::stores::store::Store;
#[component]
pub fn ServerChannelDrawer() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let channels = store.channels;
    let servers = store.servers;

    scroll().bg(colors::SIDEBAR).w_40().child(
        view()
            .gap_1()
            .w_full()
            .flex_col()
            .items_center()
            .child(each(
                move || {
                    let selected = servers.selected_id().get().unwrap_or("".to_string());
                    let list = channels.channels_by_server_id(&selected);
                    list
                },
                |channel| channel.id.clone(),
                |channel, _index| {
                    let channel = channel.get();

                    view().child(text(channel.name.unwrap_or("".to_string())))
                },
            )),
    )
}
