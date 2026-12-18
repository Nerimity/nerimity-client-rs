use nsh_core::element::{IntoElement, component, provide_context};
use nsh_core::prelude::*;

use crate::api::socket::Socket;
use crate::ui::hooks::current_server::CurrentServerHook;
use crate::ui::theme;
use crate::ui::views::message_pane::message_pane;
use crate::ui::views::server_channel_drawer::server_channel_drawer;
use crate::ui::views::server_right_drawer::server_right_drawer;
use crate::ui::views::sidebar::sidebar;
use crate::utils::local_storage::{UserToken, get_local_storage_item};
use crate::{api::http_client::http_client, stores::store::Store};

#[component]
pub fn AppPage() -> impl IntoElement {
    let store = Store::new();

    let channels = store.channels;

    let token = get_local_storage_item::<UserToken>().unwrap_or_default();

    let current_server = CurrentServerHook::new(store);

    provide_context(store.clone());
    provide_context(current_server);
    let mut socket = Socket::new();
    let client = http_client();
    client.set_token(token.clone());
    socket.connect(token, store);

    let lazy_server = computed(move || {
        let id = store.servers.selected_id().get()?;
        store.servers.by_id().with(|servers| {
            servers
                .get(&id)
                .filter(|server| server.lazy)
                .map(|server| (server.id.clone(), server.name.clone()))
        })
    });

    effect(move || {
        let Some((id, name)) = lazy_server.get() else {
            return;
        };
        println!("fetching members from server {name}");
        if let Err(error) = socket.request_server_members(&id) {
            eprintln!("Could not request server members: {error}");
        }
    });
    let content = move || {
        view()
            .text_color(theme::TEXT_COLOR)
            .flex_1()
            .bg(theme::BACKGROUND)
            .flex_row()
            .child(sidebar())
            .child(server_channel_drawer())
            .child(when(
                move || channels.selected_id().get().is_some(),
                || message_pane(),
            ))
            .child(server_right_drawer())
    };
    content().into_element()
}
