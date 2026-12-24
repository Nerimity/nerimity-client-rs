use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

use crate::config::CDN_BASE;

#[derive(Clone, PartialEq, Props)]
pub struct AvatarProps {
    avatar: Prop<Option<String>>,
    hex_color: Prop<String>,
    #[prop(default)]
    hovered: Prop<bool>,
    #[prop(default)]
    cdn_size: Option<u32>,
}

#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    let avatar = props.avatar;
    let hovered = props.hovered;
    let hex_color = props.hex_color;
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
            move || {
                view()
                    .bg(move || {
                        parse_hex_color(&hex_color.get()).unwrap_or_else(|| rgba(0xffffffff))
                    })
                    .w_full()
                    .h_full()
                    .into_element()
            },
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
    let mut url = url::Url::parse(&format!("{CDN_BASE}/{avatar}"))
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

fn parse_hex_color(input: &str) -> Option<Rgba> {
    let hex = input.strip_prefix('#')?.trim();

    let (r, g, b, a) = match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            (r, g, b, 0xff)
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            (r, g, b, 0xff)
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            (r, g, b, a)
        }
        _ => return None,
    };

    let packed = u32::from_be_bytes([r, g, b, a]);
    Some(rgba(packed))
}
