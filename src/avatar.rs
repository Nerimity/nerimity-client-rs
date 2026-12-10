use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct AvatarProps {
    avatar: Option<String>,
}

#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    view()
        .rounded_full()
        .overflow_hidden()
        .child(match props.avatar {
            Some(avatar) => image(format!("https://cdn.nerimity.com/{avatar}"))
                .w_full()
                .h_full()
                .into_element(),
            None => view().w_10().h_10().into_element(),
        })
}
