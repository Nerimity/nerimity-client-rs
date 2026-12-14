use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::{
    stores::messages::{Message, MessageState},
    ui::components::avatar::avatar,
};

#[derive(Clone, PartialEq, Props)]
pub struct MessageItemProps {
    message: Prop<Message>,
    prev_message: Prop<Option<Message>>,
}
#[component]
pub fn MessageItem(props: MessageItemProps) -> impl IntoElement {
    let should_group = computed(move || {
        let message = props.message.get();
        let prev_message = props.prev_message.get();
        match prev_message {
            Some(prev_message) => {
                return true;
            }
            None => false,
        }
    });

    view()
        .flex_1()
        .w_full()
        .px_1()
        .flex_row()
        .gap_2()
        .child(
            avatar()
                .size_10()
                .avatar(move || props.message.get().created_by.avatar)
                .cdn_size(40),
        )
        .child(
            view()
                .flex_1()
                .w_full()
                .flex_col()
                .child(text(move || props.message.get().created_by.username))
                .child(text(move || {
                    props.message.get().content.unwrap_or_default()
                })),
        )
        .opacity(move || {
            let state = props.message.get().local.map(|l| l.state);
            let Some(state) = state else {
                return 1.0;
            };
            match state {
                MessageState::Sending => 0.5_f32,
                _ => 1.0,
            }
        })
}
