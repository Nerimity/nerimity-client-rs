use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

use crate::ui::theme;
use crate::utils::router::spa_link;

#[derive(Clone, PartialEq, Props)]
pub struct BasicItemProps {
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

#[component]
pub fn BasicItem(props: BasicItemProps, cx: Scope<ItemEvent>) -> impl IntoElement {
    let hovered = signal(false);
    let href = props.href;
    let selected = props.selected;
    let children = props.children;

    effect(move || {
        cx.emit(ItemEvent::Hover(hovered.get()));
    });

    view()
        .rounded_md()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move || {
            if href.get_untracked().is_none() {
                cx.emit(ItemEvent::Press);
            }
        })
        .bg(move || {
            let hovered = hovered.get();
            let selected = selected.get();

            if selected {
                return theme::ITEM_SELECTED_COLOR;
            }
            if hovered {
                return theme::ITEM_HOVERED_COLOR;
            }
            rgba(0)
        })
        .child(children)
        .child(when(
            move || href.get().is_some(),
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .z_index(1)
                    .child(
                        spa_link()
                            .href(move || href.get().unwrap_or_default())
                            .on_press(move || cx.emit(ItemEvent::Press))
                            .flex()
                            .size_full()
                            .child(view().size_full()),
                    )
            },
        ))
}
