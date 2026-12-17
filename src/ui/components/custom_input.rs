use nsh_core::element::{IntoElement, ParentElement, component, input, view};
use nsh_core::prelude::*;

use crate::ui::theme;

#[derive(Clone, PartialEq, Props)]
pub struct CustomInputProps {
    #[prop(default)]
    placeholder: Prop<String>,
    value: Prop<String>,
    multiline: Prop<bool>,
    password: Prop<bool>,
}

#[derive(Event)]
pub enum InputEvent {
    Submit(String),
    Change(String),
}

#[component]
pub fn CustomInput(props: CustomInputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let focused = signal(false);
    view()
        .child(
            input()
                .max_h_60()
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .multiline(props.multiline)
                .placeholder(props.placeholder)
                .submit_behavior(SubmitBehavior::Submit)
                .masked(props.password)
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
