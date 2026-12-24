use nsh_core::element::palette::WHITE;
use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum DrawerPage {
    Left,
    Content,
    Right,
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerProps {
    left_drawer: Prop<Option<Slot>>,
    right_drawer: Prop<Option<Slot>>,
    content: Prop<Option<Slot>>,
}

const DRAWER_WIDTH: f32 = 0.8;

const WIDE_BREAKPOINT: f32 = 900.0;
const WIDE_DRAWER_WIDTH: f32 = 280.0;

#[component]
pub fn Drawer(props: DrawerProps) -> impl IntoElement {
    let drag_x = animated_value(0.0);
    let snap_x = animated_value(0.0);
    let current_x = signal(0.0_f32);
    let drag_gen = signal(0_u32);
    let current_page = signal(DrawerPage::Content);

    let drawer_width = signal(0.0_f32);
    let limit = animated_value(1.0);

    let is_wide = signal(false);
    let sliding = animated_value(1.0);

    let drag_translate = drag_x
        .div(&limit)
        .interpolate(&[-1.0, 1.0], &[-1.0, 1.0])
        .mul(&limit)
        .mul(&sliding);

    let snap_translate = snap_x
        .div(&limit)
        .interpolate(&[-1.0, 1.0], &[-1.0, 1.0])
        .mul(&limit)
        .mul(&sliding);

    let right_shift = snap_x
        .add(&drag_x)
        .interpolate(&[-1.0, 0.0], &[0.0, 1.0])
        .mul(&limit)
        .mul(&sliding);

    view()
        .on_layout(move |bounds: &Bounds<Points>| {
            let full = bounds.size.width.0;
            let wide = full >= WIDE_BREAKPOINT;
            let width = if wide {
                WIDE_DRAWER_WIDTH
            } else {
                full * DRAWER_WIDTH
            };

            is_wide.set(wide);
            drawer_width.set(width);
            limit.set(width);
            sliding.set(if wide { 0.0 } else { 1.0 });

            if wide {
                drag_x.set(0.0);
                snap_x.set(0.0);
                current_x.set(0.0);
                current_page.set(DrawerPage::Content);
            }
        })
        .pan_values(Some(&drag_x), None)
        .on_pan_start(move |_e: &PanEvent| {
            snap_x.stop();
            let generation = drag_gen.get_untracked().wrapping_add(1);
            drag_gen.set(generation);
            let value = snap_x.value();
            spawn(async move {
                let v = value.await;
                if drag_gen.get_untracked() == generation {
                    current_x.set(v);
                }
            });
        })
        .on_pan_end(move |e: &PanEvent| {
            drag_gen.set(drag_gen.get_untracked().wrapping_add(1));
            if is_wide.get_untracked() {
                drag_x.set(0.0);
                snap_x.set(0.0);
                current_x.set(0.0);
                return;
            }
            let width = drawer_width.get_untracked();

            let (min, max) = match current_page.get_untracked() {
                DrawerPage::Left => (0.0, width),
                DrawerPage::Content => (-width, width),
                DrawerPage::Right => (-width, 0.0),
            };

            let drag = e.value_x.unwrap_or(0.0);
            let pos = (current_x.get_untracked() + drag).clamp(min, max);
            let projected = (pos + e.velocity_x * 0.2).clamp(min, max);

            let (target, page) = if projected > width / 2.0 {
                (width, DrawerPage::Left)
            } else if projected < -width / 2.0 {
                (-width, DrawerPage::Right)
            } else {
                (0.0, DrawerPage::Content)
            };

            drag_x.set(0.0);
            snap_x.set(pos);

            let dist = (target - pos).abs();
            if dist > 0.5 {
                let speed = e.velocity_x.abs().max(1.0);
                let ms = ((dist / speed) * 1000.0).clamp(150.0, 350.0);
                snap_x.timing(target, ms, Easing::EaseOut);
            } else {
                snap_x.set(target);
            }
            current_x.set(target);
            current_page.set(page);
        })
        .text_color(WHITE)
        .flex_row()
        .flex_1()
        .child(props.left_drawer.place(move |slot| {
            slot.absolute()
                .left_0()
                .bottom_0()
                .top_0()
                .w(move || px(drawer_width.get()))
        }))
        .child(
            view()
                .absolute()
                .right_0()
                .bottom_0()
                .top_0()
                .w(move || px(drawer_width.get()))
                .bind_translate_x(&right_shift)
                .child(props.right_drawer.place(|slot| slot.flex_1())),
        )
        .child(
            view()
                .flex_1()
                .ml(move || {
                    px(if is_wide.get() {
                        WIDE_DRAWER_WIDTH
                    } else {
                        0.0
                    })
                })
                .mr(move || {
                    px(if is_wide.get() {
                        WIDE_DRAWER_WIDTH
                    } else {
                        0.0
                    })
                })
                .z_index(1111111111)
                .pointer_events(PointerEvents::BoxNone)
                .bind_translate_x(&drag_translate)
                .child(
                    view()
                        .flex_1()
                        .bind_translate_x(&snap_translate)
                        .child(props.content.place(|slot| slot)),
                ),
        )
}
