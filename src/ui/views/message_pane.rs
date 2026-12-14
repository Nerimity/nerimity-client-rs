use nsh_core::element::{IntoElement, ParentElement, component, input, view};
use nsh_core::prelude::*;

use crate::stores::app_state::Store;
use crate::stores::messages::{Message, MessageState, SendMessageOptions};
use crate::theme;
use crate::ui::components::avatar::avatar;

#[component]
pub fn MessagePane() -> impl IntoElement {
    view().flex_1().child(message_logs()).child(chat_bar())
}

#[component]
pub fn ChatBar() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let channels = store.channels;
    let messages = store.messages;
    let account = store.account;

    let selected_channel = computed(move || channels.selected());

    let value = signal(String::new());

    view()
        .child(
            custom_input()
                .on_change(move |new_value: &String| {
                    value.set(new_value.to_owned());
                })
                .on_submit(move |submitted: &String| {
                    let selected_channel = selected_channel.get();
                    if let Some(selected_channel) = selected_channel {
                        messages.send_message(
                            SendMessageOptions {
                                channel_id: selected_channel.id,
                                content: submitted.clone(),
                            },
                            &account,
                        );
                        value.set(String::new());
                    }
                })
                .value(move || value.get())
                .placeholder(move || {
                    let placeholder = selected_channel
                        .get()
                        .and_then(|channel: crate::stores::channels::Channel| channel.name)
                        .unwrap_or_default();
                    format!("Message in {placeholder}")
                }),
        )
        .m_3()
}

#[derive(Clone, PartialEq, Props)]
pub struct CustomInputProps {
    #[prop(default)]
    placeholder: Prop<String>,
    value: Prop<String>,
}
#[derive(Event)]
pub enum InputEvent {
    Submit(String),
    Change(String),
}

#[component]
fn CustomInput(props: CustomInputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let focused = signal(false);
    view()
        .child(
            input()
                .max_h_60()
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .multiline(true)
                .placeholder(props.placeholder)
                .submit_behavior(SubmitBehavior::Submit)
                .return_key_type(ReturnKeyType::Send)
                .on_submit(move |value: &str| {
                    cx.emit(InputEvent::Submit(value.to_owned()));
                })
                .on_change(move |value: &str| {
                    cx.emit(InputEvent::Change(value.to_owned()));
                })
                .value(props.value)
                .p_2(),
        )
        .rounded_md()
        .border_1()
        .border_color(rgb(0x333333))
        .border_b_color(move || {
            if focused.get() {
                theme::PRIMARY
            } else {
                rgb(0x333333)
            }
        })
}

#[component]
pub fn MessageLogs() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let channels = store.channels;
    let selected_channel_id = channels.selected_id();

    dynamic(move || {
        let channel_id = selected_channel_id.get();
        message_list()
    })
}

#[component]
pub fn MessageList() -> impl IntoElement {
    let store = use_context::<Store>().expect("Store context missing");
    let channels = store.channels;
    let servers = store.servers;
    let messages = store.messages;

    let selected_channel_id = channels.selected_id();

    effect(move || {
        if let Some(channel_id) = selected_channel_id.get() {
            messages.fetch_and_store_messages(channel_id);
        }
    });

    let messages = computed(move || {
        selected_channel_id
            .get()
            .and_then(|channel_id| messages.by_id(channel_id))
            .unwrap_or_default()
    });

    list(
        move || messages.with(Vec::len),
        move |at| {
            message_item().message(move || messages.with(|messages| messages[at.index()].clone()))
        },
    )
    .flex_1()
    .keys(move || {
        messages.with(|items| {
            items
                .iter()
                .enumerate()
                .map(|(_, m)| m.id.clone())
                .collect::<Vec<_>>()
        })
    })
    .alignment(ListAlignment::Bottom)
    .follow_end(px(40.0))
    .row_gap(px(4.0))
    .bg(theme::SIDEBAR_BG)
    .flex_1()
}

#[derive(Clone, PartialEq, Props)]
struct MessageItemProps {
    message: Prop<Message>,
}
#[component]
fn MessageItem(props: MessageItemProps) -> impl IntoElement {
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
