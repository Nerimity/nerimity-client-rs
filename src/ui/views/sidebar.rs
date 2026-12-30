use nsh_base::tooltip;
use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::stores::servers::Server;
use crate::stores::store::Store;
use crate::ui::components::avatar::avatar;
use crate::ui::components::basic_item::basic_item;
use crate::utils::router::NavigationMode;
use crate::{Router, theme};

const MONO_LOGO: ImageAsset = asset!("mono-logo.webp");

#[component]
pub fn Sidebar() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let servers = store.servers.by_id();

    scroll()
        .scrollbar(false)
        .bg(theme::SIDEBAR_BG)
        .w_16()
        .child(
            view()
                .mx_0p5()
                .gap_0p5()
                .flex_1()
                .flex_col()
                .items_center()
                .child(home_item())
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
    let router = use_context::<Router>().expect("could not get router context");

    let server = props.server.get();

    let selected_server_id = store.servers.selected_id();
    let selected_channel_id = store.channels.selected_id();
    let server_id = server.id.clone();
    let press_id = server_id.clone();
    let hovered = signal(false);

    sidebar_item()
        .selected(move || selected_server_id.get().as_deref() == Some(server_id.as_str()))
        .tooltip(move || Some(props.server.get().name))
        .on_hover(move |hover: &bool| {
            hovered.set(hover.clone());
        })
        .on_press(move || {
            let current = props.server.get();
            let path = format!("/app/servers/{}/{}", current.id, current.default_channel_id);
            if let Err(err) = router.navigate(&path, NavigationMode::Push) {
                eprintln!("failed to navigate to {path}: {err}");
            }
        })
        .child(
            avatar()
                .avatar(server.avatar)
                .hex_color(server.hex_color)
                .cdn_size(50)
                .hovered(hovered)
                .size_10(),
        )
}

#[component]
fn HomeItem() -> impl IntoElement {
    let router = use_context::<Router>().expect("could not get router context");

    let matcher = router.matcher("/app").expect("Invalid route.");

    let selected = computed(move || return matcher().is_some());

    sidebar_item()
        .on_press(move || router.navigate("/app", NavigationMode::Push).unwrap())
        .selected(selected)
        .child(
            image(MONO_LOGO)
                .w_10()
                .h_10()
                .rounded_xl()
                .border_curve(BorderCurve::Continuous)
                .bg(move || {
                    if selected.get() {
                        theme::PRIMARY
                    } else {
                        theme::ITEM_HOVERED_COLOR
                    }
                }),
        )
}

#[derive(Clone, PartialEq, Props)]
struct SidebarItemProps {
    children: Prop<Children>,
    tooltip: Prop<Option<String>>,
    selected: Prop<bool>,
}
#[derive(Event)]
pub enum SidebarItemEvent {
    Press,
    Hover(bool),
}

#[component]
fn SidebarItem(props: SidebarItemProps, cx: Scope<SidebarItemEvent>) -> impl IntoElement {
    basic_item()
        .aspect_ratio(1.0 / 0.768)
        .w_full()
        .rounded_xl()
        .items_center()
        .justify_center()
        .on_hover(move |hover: &bool| {
            cx.emit(SidebarItemEvent::Hover(hover.clone()));
        })
        .on_press(move || {
            cx.emit(SidebarItemEvent::Press);
        })
        .selected(props.selected)
        .child(props.children)
        .tooltip(
            tooltip()
                .placement(Placement::Right)
                .rounded_md()
                .bg(theme::TOOLTIP_BG)
                .px_2()
                .py_1()
                .child(when(
                    move || props.tooltip.get().is_some(),
                    move || {
                        text(move || props.tooltip.get().unwrap_or_default()).text_color(white())
                    },
                )),
        )
}
