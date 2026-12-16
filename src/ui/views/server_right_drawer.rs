use nsh_core::element::{IntoElement, ParentElement, component};
use nsh_core::prelude::*;

use crate::stores::app_state::AppState;
use crate::stores::server_members::ServerMember;
use crate::theme;
use crate::ui::components::avatar::avatar;
use crate::ui::components::basic_item::basic_item;
#[component]
pub fn ServerRightDrawer() -> impl IntoElement {
    let store = use_context::<AppState>().expect("Store context missing");
    let servers_store = store.servers;
    let members_store = store.server_members;

    let server_id = servers_store.selected_id();

    let members = computed(move || {
        server_id
            .get()
            .map(|id| members_store.server_members_vec(&id))
            .unwrap_or_default()
    });

    list(
        move || members.with(|items| items.len()),
        move |at| {
            member_item().member(move || {
                members.with(|items| items.get(at.index()).cloned().unwrap_or_default())
            })
        },
    )
    .keys(move || {
        members.with(|items| {
            items
                .iter()
                .map(|member| member.id.clone())
                .collect::<Vec<_>>()
        })
    })
    .bg(theme::DRAWER_BG)
    .w_48()
}

#[derive(Clone, PartialEq, Props)]
struct MemberItemProps {
    member: Prop<ServerMember>,
}
#[component]
fn MemberItem(props: MemberItemProps) -> impl IntoElement {
    let store = use_context::<AppState>().expect("Store context missing");

    basic_item()
        .px_1()
        .py_1()
        .flex_1()
        .gap_2()
        .items_center()
        .flex_row()
        .child(
            avatar()
                .avatar(move || props.member.get().user(store).unwrap_or_default().avatar)
                .hex_color(move || props.member.get().user(store).unwrap_or_default().hex_color)
                .size_8()
                .cdn_size(40),
        )
        .child(text(move || props.member.get().user(store).unwrap_or_default().username).text_sm())
}
