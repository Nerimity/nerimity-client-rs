use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct AvatarProps {
    avatar: Prop<Option<String>>,
    #[prop(default)]
    hovered: Prop<bool>,
    #[prop(default)]
    cdn_size: Option<u32>,
}

#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    let avatar = props.avatar;
    let hovered = props.hovered;
    let cdn_size = props.cdn_size;

    let image_url = computed(move || {
        let avatar = avatar.get();
        let Some(avatar) = avatar.as_deref() else {
            return String::new();
        };

        let is_animated = avatar.ends_with(".gif") || avatar.ends_with("#a");
        avatar_url(avatar, is_animated && !hovered.get(), cdn_size)
    });

    view().rounded_full().overflow_hidden().child(
        when(
            move || image_url.get().is_empty(),
            || view().w_10().h_10().into_element(),
        )
        .otherwise(move || {
            image(move || image_url.get())
                .w_full()
                .h_full()
                .into_element()
        }),
    )
}

fn avatar_url(avatar: &str, use_webp: bool, cdn_size: Option<u32>) -> String {
    let mut url = url::Url::parse(&format!("https://cdn.nerimity.com/{avatar}"))
        .expect("CDN avatar URL uses a fixed valid origin");

    if use_webp || cdn_size.is_some() {
        let mut query = url.query_pairs_mut();

        if use_webp {
            query.append_pair("type", "webp");
        }

        if let Some(size) = cdn_size {
            query.append_pair("size", &size.to_string());
        }
    }

    url.to_string()
}
