use nsh_core::element::{IntoElement, component};
use nsh_core::prelude::*;

use crate::Router;
use crate::services::auth_service::{LoginOptions, login_request};
use crate::ui::components::button::button;
use crate::ui::components::custom_input::custom_input;
use crate::ui::theme;
use crate::utils::local_storage::{UserToken, get_local_storage_item, set_local_storage_item};
use crate::utils::router::NavigationMode;

#[component]
pub fn LoginPage() -> impl IntoElement {
    let router = use_context::<Router>().expect("could not get router context");

    let token = get_local_storage_item::<UserToken>();
    if token.is_some() {
        router.navigate("/app", NavigationMode::Replace).unwrap();
        return view().into_element();
    }

    let email = signal(String::new());
    let password = signal(String::new());

    let content =
        move || {
            let router = router.clone();
            view()
                .text_color(theme::TEXT_COLOR)
                .flex_1()
                .items_center()
                .justify_center()
                .child(
                    view()
                        .w_64()
                        .gap_3()
                        .child(
                            text("Login to Continue")
                                .text_color(theme::PRIMARY)
                                .text_xl()
                                .font_weight(FontWeight::BOLD),
                        )
                        .child(custom_input().placeholder("Email").on_change(
                            move |val: &String| {
                                email.set(val.clone());
                            },
                        ))
                        .child(
                            custom_input()
                                .placeholder("Password")
                                .password(true)
                                .on_change(move |val: &String| {
                                    password.set(val.clone());
                                }),
                        )
                        .child(button().label("Login").primary(true).on_press(move || {
                            let router = router.clone();
                            nsh_core::prelude::spawn(async move {
                                let res = login_request(LoginOptions {
                                    email: email.get(),
                                    password: password.get(),
                                })
                                .await
                                .unwrap();
                                println!("Login successful");
                                set_local_storage_item::<UserToken>(&res.token).unwrap();
                                router.navigate("/app", NavigationMode::Replace).unwrap();
                            });
                        })),
                )
        };
    content().into_element()
}
