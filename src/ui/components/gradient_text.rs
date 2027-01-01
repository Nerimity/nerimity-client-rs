use nsh_core::element::{IntoElement, component, text as text_element};
use nsh_core::prelude::*;

use crate::ui::theme;

#[derive(Clone, PartialEq, Props)]
pub struct GradientTextProps {
    text: Prop<String>,
    color: Prop<Option<String>>,
}

#[derive(Clone, Debug)]
pub struct Gradient {
    pub angle: f32,
    pub stops: Vec<(f32, Hsla)>,
    pub colors: Vec<Hsla>,
}

pub enum ResolvedColor {
    Solid(Hsla),
    Gradient(Gradient),
}

#[component]
pub fn GradientText(props: GradientTextProps) -> impl IntoElement {
    let text = props.text;
    let color = props.color;
    text_element(move || text.get())
        .text_color(move || match color.get().as_deref() {
            Some(value) => match resolve_color(value) {
                Ok(ResolvedColor::Solid(color)) => color,
                Ok(ResolvedColor::Gradient(_)) => rgba(0x00000000).into(),
                Err(error) => {
                    eprintln!("Could not resolve GradientText color {value:?}: {error}");
                    theme::TEXT_COLOR
                }
            },
            None => theme::TEXT_COLOR,
        })
        .bg_clip_text()
        .app_class(move || {
            color
                .get()
                .and_then(|value| gradient_class(&value).ok())
                .map(Into::into)
        })
        .label(move || text.get())
}

pub fn parse_gradient_shorthand(value: &str) -> Result<Gradient, &'static str> {
    let parts: Vec<_> = value.split_whitespace().collect();
    if !(3..=5).contains(&parts.len()) {
        return Err("gradient shorthand must contain 2-4 colors");
    }

    let first = parts[0]
        .strip_prefix("lg")
        .ok_or("gradient shorthand must start with `lg`")?;
    let color_start = first
        .find('#')
        .ok_or("gradient shorthand is missing its first color")?;
    let angle = parse_decimal(&first[..color_start]).ok_or("gradient angle is invalid")? as f32;
    let first_color =
        parse_hex_color(&first[color_start..]).ok_or("gradient start color is invalid")?;

    let mut colors = vec![first_color];
    let mut positions = Vec::with_capacity(parts.len() - 1);
    for part in &parts[1..parts.len() - 1] {
        let color_start = part.find('#').ok_or("gradient stop is missing a color")?;
        let position =
            parse_decimal(&part[..color_start]).ok_or("gradient stop position is invalid")? as f32;
        let color =
            parse_hex_color(&part[color_start..]).ok_or("gradient stop color is invalid")?;
        positions.push(position);
        colors.push(color);
    }

    let end_position =
        parse_decimal(parts[parts.len() - 1]).ok_or("gradient end position is invalid")? as f32;
    positions.push(end_position);

    let stops = positions.into_iter().zip(colors.iter().copied()).collect();

    Ok(Gradient {
        angle,
        stops,
        colors,
    })
}

fn resolve_color(value: &str) -> Result<ResolvedColor, &'static str> {
    if value.starts_with("lg") {
        return parse_gradient_shorthand(value).map(ResolvedColor::Gradient);
    }

    parse_hex_color(value)
        .map(ResolvedColor::Solid)
        .ok_or("expected a hex color or gradient shorthand")
}

fn gradient_class(value: &str) -> Result<String, &'static str> {
    let gradient = parse_gradient_shorthand(value)?;
    let parts: Vec<_> = value.split_whitespace().collect();
    let first = parts[0];
    let color_start = first
        .find('#')
        .ok_or("gradient shorthand is missing its first color")?;
    let mut colors = vec![&first[color_start..]];
    let mut positions = Vec::with_capacity(parts.len() - 1);

    for part in &parts[1..parts.len() - 1] {
        let color_start = part.find('#').ok_or("gradient stop is missing a color")?;
        let position =
            parse_decimal(&part[..color_start]).ok_or("gradient stop position is invalid")?;
        positions.push(position);
        colors.push(&part[color_start..]);
    }

    let end_position =
        parse_decimal(parts[parts.len() - 1]).ok_or("gradient end position is invalid")?;
    positions.push(end_position);

    let stops = positions
        .into_iter()
        .zip(colors)
        .map(|(position, color)| format!("{color}_{position}%"))
        .collect::<Vec<_>>()
        .join(",");

    Ok(format!(
        "bg-[linear-gradient({}deg,{stops})]",
        gradient.angle
    ))
}

fn parse_decimal(value: &str) -> Option<u32> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn parse_hex_color(value: &str) -> Option<Hsla> {
    let hex = value.strip_prefix('#')?;
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let (red, green, blue, alpha) = match hex.len() {
        3 => {
            let mut chars = hex.chars();
            let red = chars.next()?.to_digit(16)? as u8 * 17;
            let green = chars.next()?.to_digit(16)? as u8 * 17;
            let blue = chars.next()?.to_digit(16)? as u8 * 17;
            (red, green, blue, 255)
        }
        6 | 8 => {
            let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let alpha = if hex.len() == 8 {
                u8::from_str_radix(&hex[6..8], 16).ok()?
            } else {
                255
            };
            (red, green, blue, alpha)
        }
        _ => return None,
    };

    let packed = u32::from_be_bytes([red, green, blue, alpha]);
    Some(rgba(packed).into())
}
