use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

use crate::ui::components::basic_item::basic_item;
use crate::ui::theme;

#[derive(Clone, PartialEq, Props)]
pub struct ItemProps {
    selected: Prop<bool>,
    children: Prop<Children>,
    #[prop(default)]
    href: Prop<Option<String>>,
}

#[derive(Event)]
pub enum ItemEvent {
    Press,
    Hover(bool),
}

const PILL_GRAY: Rgba = rgba(0xffffff66);

#[component]
pub fn Item(props: ItemProps, cx: Scope<ItemEvent>) -> impl IntoElement {
    let hovered = signal(false);

    effect(move || {
        cx.emit(ItemEvent::Hover(hovered.get()));
    });

    basic_item()
        .href(props.href)
        .on_hover(move |cur_hovered: &bool| hovered.set(*cur_hovered))
        .on_press(move || cx.emit(ItemEvent::Press))
        .selected(props.selected)
        .child(
            view()
                .absolute()
                .left_0()
                .h(relative(0.5))
                .w_1()
                .rounded_full()
                .transition()
                .duration(150.0)
                .ease_out()
                .bg(move || {
                    if props.selected.get() {
                        theme::PRIMARY
                    } else {
                        PILL_GRAY
                    }
                })
                .opacity(move || {
                    if props.selected.get() || hovered.get() {
                        1.0
                    } else {
                        0.0_f32
                    }
                })
                .scale_y(move || {
                    if props.selected.get() {
                        1.0
                    } else if hovered.get() {
                        0.5
                    } else {
                        0.0_f32
                    }
                }),
        )
        .child(props.children)
}
