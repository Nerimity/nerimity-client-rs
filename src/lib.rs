pub mod avatar;
pub mod colors;
pub mod config;
pub mod http_client;
pub mod message_pane;
pub mod raw_structs;
pub mod server_channel_drawer;
pub mod services;
pub mod sidebar;
pub mod socket;
pub mod stores;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

use crate::config::TOKEN;
use crate::http_client::http_client;
use crate::socket::Socket;
use crate::stores::store::Store;

#[native_module("nerimity-client-rs/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let store = Store::new();

    let channels = store.channels;

    provide_context(store.clone());
    let mut socket = Socket::new();
    let client = http_client();
    client.set_token(TOKEN.to_string());
    socket.connect(TOKEN.to_string(), store);

    let content = move || {
        view()
            .text_color(colors::TEXT_COLOR)
            .flex_1()
            .bg(colors::BACKGROUND)
            .flex_row()
            .child(sidebar::sidebar())
            .child(server_channel_drawer::server_channel_drawer())
            .child(when(
                move || channels.selected_id().get().is_some(),
                || message_pane::message_pane(),
            ))
    };
    app_window().id("main").content(content)
}
