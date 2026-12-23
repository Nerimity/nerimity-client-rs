use nsh_core::element::palette::WHITE;
use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct DrawerProps {
    left_drawer: Prop<Option<Slot>>,
    right_drawer: Prop<Option<Slot>>,
    content: Prop<Option<Slot>>,
}
#[component]
pub fn Drawer(props: DrawerProps) -> impl IntoElement {
    let x = animated_value(0.0);

    effect(move || println!("{:?}", x.value()));

    view()
        .pan_values(Some(&x), None)
        .text_color(WHITE)
        .flex_row()
        .flex_1()
        .child(
            props
                .left_drawer
                .place(|slot| slot.absolute().left_0().bottom_0().top_0()),
        )
        .child(
            props
                .right_drawer
                .place(|slot| slot.absolute().right_0().bottom_0().top_0()),
        )
        .child(
            view()
                .flex_1()
                .child(props.content.place(|slot| slot))
                .bind_translate_x(&x),
        )
}
