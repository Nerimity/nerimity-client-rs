pub mod api;
pub mod config;
pub mod services;
pub mod stores;
pub mod ui;
pub mod utils;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

use crate::api::http_client::http_client;
use crate::api::socket::Socket;
use crate::config::TOKEN;
use crate::stores::app_state::AppState;
use crate::ui::theme;
use crate::ui::views::message_pane::message_pane;
use crate::ui::views::server_channel_drawer::server_channel_drawer;
use crate::ui::views::server_right_drawer::server_right_drawer;
use crate::ui::views::sidebar::sidebar;

#[native_module("nerimity-client-rs/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let store = AppState::new();

    let channels = store.channels;

    provide_context(store.clone());
    let mut socket = Socket::new();
    let client = http_client();
    client.set_token(TOKEN.to_string());
    socket.connect(TOKEN.to_string(), store);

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
    app_window().id("main").content(content)
}
