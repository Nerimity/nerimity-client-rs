use nsh_core::element::{IntoElement, component, view};
use nsh_core::prelude::*;

use crate::api::api_types::ChannelType;
use crate::ui::components::cdn_icon::cdn_icon;
use supernsh_icons::icon;
use supernsh_icons_material_symbols as material;

#[derive(Clone, PartialEq, Props)]
pub struct ChannelIconProps {
    channel_type: Prop<ChannelType>,
    icon: Prop<Option<String>>,
    #[prop(default)]
    hovered: Prop<bool>,
    #[prop(default)]
    cdn_size: Option<u32>,
}

#[component]
pub fn ChannelIcon(props: ChannelIconProps) -> impl IntoElement {
    view().child(
        when(
            move || props.icon.get().is_some(),
            move || {
                cdn_icon()
                    .icon(move || props.icon.get().unwrap())
                    .cdn_size(props.cdn_size)
                    .hovered(props.hovered)
            },
        )
        .otherwise(move || {
            when(
                move || props.channel_type.get() == ChannelType::ServerText,
                || icon(material::TAG_ROUNDED),
            )
            .otherwise(|| icon(material::SEGMENT_ROUNDED))
        }),
    )
}
