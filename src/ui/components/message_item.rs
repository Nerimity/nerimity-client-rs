use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::ui::components::gradient_text::gradient_text;
use crate::ui::hooks::current_server::CurrentServerHook;
use crate::ui::theme;
use crate::utils::time::friendly_timestamp;
use crate::{
    stores::messages::{Message, MessageState},
    ui::components::{avatar::avatar, markup::markup},
};

#[derive(Clone, PartialEq, Props)]
pub struct MessageItemProps {
    message: Prop<Message>,
    prev_message: Prop<Option<Message>>,
}
#[component]
pub fn MessageItem(props: MessageItemProps) -> impl IntoElement {
    let hovered = signal(false);
    let should_group = computed(move || {
        let message = props.message.get();
        let prev_message = props.prev_message.get();
        match prev_message {
            Some(prev_message) => {
                if prev_message.created_by.id == message.created_by.id {
                    return true;
                }
                return false;
            }
            None => false,
        }
    });

    view()
        .w_full()
        .px_1()
        .flex_row()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .gap_2()
        .mt(move || {
            if should_group.get() {
                px(0.0)
            } else {
                px(12.0)
            }
        })
        .bg(move || {
            if hovered.get() {
                theme::ITEM_HOVERED_COLOR
            } else {
                rgb(0)
            }
        })
        .child(
            when(
                move || !should_group.get(),
                move || {
                    avatar()
                        .size_10()
                        .avatar(move || props.message.get().created_by.avatar)
                        .hex_color(move || props.message.get().created_by.hex_color)
                        .hovered(move || hovered.get())
                        .cdn_size(40)
                },
            )
            .otherwise(|| view().w_10()),
        )
        .child(
            view()
                .flex_1()
                .w_full()
                .flex_col()
                .child(when(
                    move || !should_group.get(),
                    move || message_header().message(props.message),
                ))
                .child(
                    markup()
                        .content(move || props.message.get().content.unwrap_or_default())
                        .text_sm()
                        .opacity(0.8),
                ),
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

#[derive(Clone, PartialEq, Props)]
pub struct MessageHeaderProps {
    message: Prop<Message>,
}

#[component]
fn MessageHeader(props: MessageHeaderProps) -> impl IntoElement {
    let current_server_hook = use_context::<CurrentServerHook>().expect("Store context missing");

    let member = computed(move || {
        props
            .message
            .with(move |msg| current_server_hook.current_server_member_by_id(&msg.created_by.id))
    });

    view()
        .flex_row()
        .gap_2()
        .items_center()
        .child(
            gradient_text()
                .text(move || {
                    let user = props.message.get().created_by;
                    member
                        .get()
                        .and_then(|m| m.nickname)
                        .unwrap_or(user.username)
                })
                .color(move || member.get().and_then(|m| m.top_color(&current_server_hook))),
        )
        .child(
            text(move || {
                friendly_timestamp(props.message.get().created_at, false)
                    .unwrap_or("Invalid Date".to_string())
            })
            .opacity(0.6)
            .text_xs(),
        )
}
