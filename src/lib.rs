pub mod api;
pub mod config;
pub mod services;
pub mod stores;
pub mod ui;
pub mod utils;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

use crate::ui::theme;
use crate::ui::views::app_page::app_page;
use crate::ui::views::login_page::login_page;
use crate::utils::router::SpaRouter;

#[native_module("nerimity-client-rs/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    LoginPage,
    AppPage,
}

pub type Router = SpaRouter<Page>;

#[component]
pub fn App() -> impl IntoElement {
    let router = SpaRouter::new().expect("could not initialize router");

    router
        .add_route("/", Page::LoginPage)
        .expect("invalid route");
    router
        .add_route("/app", Page::AppPage)
        .expect("invalid route");
    router
        .add_route("/app/{*rest}", Page::AppPage)
        .expect("invalid route");

    provide_context(router.clone());

    let content = move || {
        view()
            .bg(theme::BACKGROUND)
            .p_safe_area()
            .flex_1()
            .child(when(router.route_is(Page::AppPage), || app_page()))
            .child(when(router.route_is(Page::LoginPage), || login_page()))
    };

    app_window().id("main").content(content)
}
