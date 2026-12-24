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
    let x = animated_value(0.0);
    let content_motion = motion();
    let right_motion = motion();
    let current_page = signal(DrawerPage::Content);

    let drawer_width = signal(0.0_f32);
    let limit = animated_value(1.0);

    let is_wide = signal(false);
    let sliding = animated_value(1.0);

    let translate = x
        .div(&limit)
        .interpolate(&[-1.0, 1.0], &[-1.0, 1.0])
        .mul(&limit)
        .mul(&sliding);

    let right_shift = x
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
                x.set(0.0);
                current_page.set(DrawerPage::Content);
            }
        })
        .pan_values(Some(&x), None)
        .on_pan_start(move |_: &PanEvent| {
            content_motion.reset();
            right_motion.reset();
        })
        .on_pan_end(move |e: &PanEvent| {
            if is_wide.get_untracked() {
                x.set(0.0);
                return;
            }
            let width = drawer_width.get_untracked();

            let (min, max) = match current_page.get_untracked() {
                DrawerPage::Left => (0.0, width),
                DrawerPage::Content => (-width, width),
                DrawerPage::Right => (-width, 0.0),
            };

            let pos = e.value_x.unwrap_or(0.0).clamp(min, max);
            let projected = (pos + e.velocity_x * 0.2).clamp(min, max);

            let (target, page) = if projected > width / 2.0 {
                (width, DrawerPage::Left)
            } else if projected < -width / 2.0 {
                (-width, DrawerPage::Right)
            } else {
                (0.0, DrawerPage::Content)
            };

            let offset = pos - target;
            let duration =
                (4000.0 * offset.abs() / e.velocity_x.abs().max(1.0)).clamp(150.0, 350.0);

            x.set(target);
            let _ = content_motion.play(
                MotionSpec::new(
                    KeyframeTiming::new(duration)
                        .easing(Easing::Bezier(0.2, 0.8, 0.2, 1.0)),
                )
                .values(MotionChannel::TranslateX, [offset, 0.0]),
            );

            if target == 0.0 && pos < 0.0 {
                let _ = right_motion.play(
                    MotionSpec::new(KeyframeTiming::new(duration)).track(
                        MotionChannel::TranslateX,
                        [
                            Keyframe::at(0.0, -width),
                            Keyframe::at(0.999, -width),
                            Keyframe::at(1.0, 0.0),
                        ],
                    ),
                );
            }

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
                .bind_motion(&right_motion)
                .child(
                    view()
                        .flex_1()
                        .bind_translate_x(&right_shift)
                        .child(props.right_drawer.place(|slot| slot.flex_1())),
                ),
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
                .bind_motion(&content_motion)
                .child(
                    view()
                        .flex_1()
                        .bind_translate_x(&translate)
                        .child(props.content.place(|slot| slot)),
                ),
        )
}
