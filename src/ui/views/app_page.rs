use nsh_core::element::{IntoElement, component, provide_context};
use nsh_core::prelude::*;

use crate::Router;
use crate::api::socket::Socket;
use crate::ui::components::drawer::drawer;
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
    let router = use_context::<Router>().expect("could not get router context");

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

    let server_matcher = router
        .matcher("/app/servers/{server_id}/{channel_id}")
        .expect("invalid route pattern");

    effect(move || {
        let params = server_matcher();
        let server_id = params.as_ref().and_then(|p| p.get("server_id").cloned());
        let channel_id = params.as_ref().and_then(|p| p.get("channel_id").cloned());
        store.servers.selected_id().set(server_id);
        store.channels.selected_id().set(channel_id);
    });

    let left_drawer = move || {
        view()
            .flex_row()
            .child(sidebar())
            .child(server_channel_drawer())
            .bg(theme::DRAWER_BG)
            .flex_1()
    };
    let right_drawer = move || {
        view()
            .child(server_right_drawer())
            .bg(theme::DRAWER_BG)
            .flex_1()
    };
    let main_content = move || {
        view()
            .child(when(
                move || channels.selected_id().get().is_some(),
                || message_pane(),
            ))
            .bg(theme::BACKGROUND)
            .flex_1()
    };

    let content = move || {
        drawer()
            .left_drawer(left_drawer())
            .right_drawer(right_drawer())
            .content(main_content())
    };

    content().into_element()
}
