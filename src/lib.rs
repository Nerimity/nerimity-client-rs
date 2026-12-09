pub mod colors;
pub mod config;
pub mod sidebar;
pub mod socket;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

use crate::config::TOKEN;
use crate::socket::Socket;

#[native_module("nerimity-client-rs/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let mut socket = Socket::new();
    socket.connect(TOKEN.to_string());

    let content = move || {
        view()
            .text_color(colors::TEXT_COLOR)
            .flex_1()
            .bg(colors::BACKGROUND)
            .flex_row()
            .child(sidebar::sidebar())
    };
    app_window().id("main").content(content)
}
