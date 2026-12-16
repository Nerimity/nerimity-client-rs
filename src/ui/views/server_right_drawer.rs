use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::stores::app_state::AppState;
use crate::stores::users::User;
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

    scroll()
        .bg(theme::DRAWER_BG)
        .w_48()
        .child(view().gap_1().w_full().flex_col().child(each(
            move || members.get(),
            |member| member.id.clone(),
            move |member, _index| member_item().user(move || member.get().user(store).unwrap()),
        )))
}

#[derive(Clone, PartialEq, Props)]
struct ChannelItemProps {
    user: Prop<User>,
}
#[component]
fn MemberItem(props: ChannelItemProps) -> impl IntoElement {
    basic_item()
        .px_1()
        .py_1()
        .flex_1()
        .gap_2()
        .items_center()
        .flex_row()
        .child(
            avatar()
                .avatar(move || props.user.get().avatar)
                .size_8()
                .cdn_size(40),
        )
        .child(text(props.user.get().username).text_sm())
}
