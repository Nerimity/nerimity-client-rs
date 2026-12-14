use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

use crate::ui::theme;

#[derive(Clone, PartialEq, Props)]
pub struct BasicItemProps {
    selected: Prop<bool>,
    children: Prop<Children>,
}

#[derive(Event)]
pub enum ItemEvent {
    Press,
    Hover(bool),
}

#[component]
pub fn BasicItem(props: BasicItemProps, cx: Scope<ItemEvent>) -> impl IntoElement {
    let hovered = signal(false);

    effect(move || {
        cx.emit(ItemEvent::Hover(hovered.get()));
    });

    view()
        .rounded_md()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move || {
            cx.emit(ItemEvent::Press);
        })
        .bg(move || {
            let hovered = hovered.get();
            let selected = props.selected.get();

            if selected {
                return theme::ITEM_SELECTED_COLOR;
            }
            if hovered {
                return theme::ITEM_HOVERED_COLOR;
            }
            rgba(0)
        })
        .child(props.children)
}
