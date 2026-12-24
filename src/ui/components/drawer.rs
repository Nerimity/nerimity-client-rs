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
    let current_page = signal(DrawerPage::Content);
    let gesture_generation = signal(0_u32);

    #[cfg(target_arch = "wasm32")]
    let content_motion = motion();

    let drawer_width = signal(0.0_f32);
    let limit = animated_value(1.0);

    let is_wide = signal(false);
    let sliding = animated_value(1.0);

    let normalized_x = x.div(&limit);
    let translate = normalized_x
        .interpolate(&[-1.0, 1.0], &[-1.0, 1.0])
        .mul(&limit)
        .mul(&sliding);
    let left_drawer_opacity = normalized_x.interpolate(&[-0.01, 0.0], &[0.0, 1.0]);
    let right_drawer_opacity = normalized_x.interpolate(&[0.0, 0.01], &[1.0, 0.0]);

    let root = view().on_layout(move |bounds: &Bounds<Points>| {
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
            gesture_generation.update(|generation| *generation = generation.wrapping_add(1));
            #[cfg(target_arch = "wasm32")]
            {
                content_motion.stop();
                content_motion.reset();
            }
            x.set(0.0);
            current_page.set(DrawerPage::Content);
        }
    });

    #[cfg(target_arch = "wasm32")]
    let root = root.on_pan_start(move |_: &PanEvent| {
        gesture_generation.update(|generation| *generation = generation.wrapping_add(1));
        content_motion.stop();
    });

    let root = root
        .pan_enabled(move || !is_wide.get())
        .pan_values(Some(&x), None)
        .on_pan_end(move |e: &PanEvent| {
            if is_wide.get_untracked() {
                #[cfg(target_arch = "wasm32")]
                {
                    content_motion.stop();
                    content_motion.reset();
                }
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
            let velocity = e.velocity_x;

            #[cfg(target_arch = "wasm32")]
            {
                let generation = gesture_generation.get_untracked();
                let content_value = content_motion.value(MotionChannel::TranslateX).value();

                spawn(async move {
                    let content_offset = content_value.await;
                    if gesture_generation.get_untracked() != generation {
                        return;
                    }
                    let visual_pos = (pos + content_offset).clamp(min, max);
                    let projected = (visual_pos + velocity * 0.2).clamp(min, max);

                    let (target, page) = if projected > width / 2.0 {
                        (width, DrawerPage::Left)
                    } else if projected < -width / 2.0 {
                        (-width, DrawerPage::Right)
                    } else {
                        (0.0, DrawerPage::Content)
                    };

                    let content_delta = visual_pos - target;
                    let duration = (4000.0 * content_delta.abs() / velocity.abs().max(1.0))
                        .clamp(150.0, 350.0);
                    let timing =
                        KeyframeTiming::new(duration).easing(Easing::Bezier(0.2, 0.8, 0.2, 1.0));

                    x.set(target);
                    current_page.set(page);
                    let _ = content_motion.play(
                        MotionSpec::new(timing)
                            .values(MotionChannel::TranslateX, [content_delta, 0.0]),
                    );
                });
            }

            #[cfg(not(target_arch = "wasm32"))]
            {
                let projected = (pos + velocity * 0.2).clamp(min, max);

                let (target, page) = if projected > width / 2.0 {
                    (width, DrawerPage::Left)
                } else if projected < -width / 2.0 {
                    (-width, DrawerPage::Right)
                } else {
                    (0.0, DrawerPage::Content)
                };

                let stiffness = (170.0 + velocity.abs() * 0.2).min(700.0);
                let damping = 2.0 * stiffness.sqrt();

                let max_speed = (target - pos).abs() * stiffness.sqrt();
                let velocity = velocity.clamp(-max_speed, max_speed);

                x.set(pos);
                x.spring(
                    target,
                    Spring {
                        stiffness,
                        damping,
                        velocity: Some(velocity),
                        ..Spring::default()
                    },
                );
                current_page.set(page);
            }
        })
        .text_color(WHITE)
        .flex_row()
        .flex_1();

    let left_drawer = view()
        .absolute()
        .left_0()
        .bottom_0()
        .top_0()
        .w(move || px(drawer_width.get()))
        .bind_opacity(&left_drawer_opacity)
        .z_index(move || {
            if current_page.get() == DrawerPage::Left {
                2
            } else {
                1
            }
        })
        .pointer_events(move || {
            if current_page.get() == DrawerPage::Right {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .child(props.left_drawer.place(|slot| slot.flex_1()));

    let right_drawer = view()
        .absolute()
        .right_0()
        .bottom_0()
        .top_0()
        .w(move || px(drawer_width.get()))
        .bind_opacity(&right_drawer_opacity)
        .z_index(move || {
            if current_page.get() == DrawerPage::Right {
                2
            } else {
                1
            }
        })
        .pointer_events(move || {
            if current_page.get() == DrawerPage::Left {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .child(props.right_drawer.place(|slot| slot.flex_1()));

    #[cfg(target_arch = "wasm32")]
    let content = view()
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
        );

    #[cfg(not(target_arch = "wasm32"))]
    let content = view()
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
        .child(props.content.place(|slot| slot))
        .z_index(1111111111)
        .bind_translate_x(&translate);

    root.child(left_drawer).child(right_drawer).child(content)
}
