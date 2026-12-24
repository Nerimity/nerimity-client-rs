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
    let drag_allow_pos = animated_value(1.0);
    let drag_allow_neg = animated_value(1.0);

    let drag_norm = drag_x.div(&limit);
    let drag_neg = drag_norm
        .interpolate(&[-1.0, 0.0], &[-1.0, 0.0])
        .mul(&drag_allow_neg);
    let drag_translate = drag_norm
        .interpolate(&[0.0, 1.0], &[0.0, 1.0])
        .mul(&drag_allow_pos)
        .add(&drag_neg)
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
                drag_allow_pos.set(1.0);
                drag_allow_neg.set(1.0);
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

            let before_page = current_page.get_untracked();
            let (min, max) = match before_page {
                DrawerPage::Left => (0.0, width),
                DrawerPage::Content => (-width, width),
                DrawerPage::Right => (-width, 0.0),
            };

            let drag = e.value_x.unwrap_or(0.0);
            let pos = (current_x.get_untracked() + drag).clamp(min, max);

            let mut page = if pos > width / 2.0 {
                DrawerPage::Left
            } else if pos < -width / 2.0 {
                DrawerPage::Right
            } else {
                DrawerPage::Content
            };

            let speed = e.velocity_x.abs();
            let moved = e.translation.x.0.abs();
            if speed >= 500.0 && moved <= speed * 0.15 {
                page = if e.velocity_x > 0.0 {
                    match before_page {
                        DrawerPage::Right => DrawerPage::Content,
                        DrawerPage::Content | DrawerPage::Left => DrawerPage::Left,
                    }
                } else {
                    match before_page {
                        DrawerPage::Left => DrawerPage::Content,
                        DrawerPage::Content | DrawerPage::Right => DrawerPage::Right,
                    }
                };
            }

            let target = match page {
                DrawerPage::Left => width,
                DrawerPage::Content => 0.0,
                DrawerPage::Right => -width,
            };

            drag_x.set(0.0);
            snap_x.set(pos);

            if (target - pos).abs() > 0.5 {
                snap_x.timing(target, 200.0, Easing::Bezier(0.25, 0.1, 0.25, 1.0));
            } else {
                snap_x.set(target);
            }
            current_x.set(target);
            current_page.set(page);
            match page {
                DrawerPage::Left => {
                    drag_allow_pos.set(0.0);
                    drag_allow_neg.set(1.0);
                }
                DrawerPage::Content => {
                    drag_allow_pos.set(1.0);
                    drag_allow_neg.set(1.0);
                }
                DrawerPage::Right => {
                    drag_allow_pos.set(1.0);
                    drag_allow_neg.set(0.0);
                }
            }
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
