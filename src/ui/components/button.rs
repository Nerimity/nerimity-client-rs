use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::ui::theme;

#[derive(Clone, PartialEq, Props)]
pub struct CustomButtonProps {
    #[prop(default)]
    label: Prop<SharedString>,
    primary: Prop<bool>,
}

#[derive(Event)]
pub enum ButtonEvent {
    Press,
}

#[component]
pub fn Button(props: CustomButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    view()
        .child(
            text(props.label)
                .max_h_60()
                .p_2()
                .font_weight(FontWeight::BOLD),
        )
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .bg(move || {
            if props.primary.get() {
                theme::PRIMARY
            } else {
                rgba(0)
            }
        })
        .border_color(rgb(0x333333))
        .on_press(move || {
            cx.emit(ButtonEvent::Press);
        })
}
