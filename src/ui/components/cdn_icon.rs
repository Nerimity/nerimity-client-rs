use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

use crate::config::CDN_BASE;
use crate::utils::emojis::unicode_to_twemoji_url;

#[derive(Clone, PartialEq, Props)]
pub struct CdnIconProps {
    icon: Prop<String>,
    #[prop(default)]
    hovered: Prop<bool>,
    #[prop(default)]
    cdn_size: Option<u32>,
}

#[component]
pub fn CdnIcon(props: CdnIconProps) -> impl IntoElement {
    let icon = props.icon;
    let hovered = props.hovered;
    let cdn_size = props.cdn_size;

    let image_url = computed(move || {
        let icon = icon.get();

        let is_animated = icon.ends_with(".gif") || icon.ends_with("#a");
        build_url(&icon, is_animated && !hovered.get(), cdn_size)
    });

    view().child(
        image(move || image_url.get())
            .w_full()
            .h_full()
            .into_element(),
    )
}

fn build_url(avatar: &str, use_webp: bool, cdn_size: Option<u32>) -> String {
    if !avatar.contains('.') {
        return unicode_to_twemoji_url(avatar);
    }

    let mut url = url::Url::parse(&format!("{CDN_BASE}/emojis/{avatar}"))
        .expect("CDN avatar URL uses a fixed valid origin");

    {
        let mut query = url.query_pairs_mut();

        if let Some(size) = cdn_size {
            query.append_pair("size", &(size + 8).to_string());
        }

        if use_webp {
            query.append_pair("type", "webp");
        }
    }

    if url.query() == Some("") {
        url.set_query(None);
    }

    url.to_string()
}
