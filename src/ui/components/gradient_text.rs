use nsh_core::canvas::{CanvasGradient, CanvasTextBaseline};
use nsh_core::element::{IntoElement, canvas, component};
use nsh_core::prelude::*;

use crate::ui::theme;

#[derive(Clone, PartialEq, Props)]
pub struct GradientTextProps {
    text: Prop<String>,
    color: Prop<Option<String>>,
    #[prop(default)]
    font: Prop<String>,
}

#[derive(Clone, PartialEq)]
enum ResolvedColor {
    Solid(Hsla),
    Gradient { angle: f32, stops: Vec<(f32, Hsla)> },
}

#[component]
pub fn GradientText(props: GradientTextProps) -> impl IntoElement {
    let text = props.text;
    let color = props.color;
    let font = props.font;

    let metrics = computed(move || {
        let text = text.get();
        let font = resolved_font(&font.get());
        text_metrics(&font, &text)
    });

    canvas(move || {
        let text = text.get();
        let font = resolved_font(&font.get());
        let text_metrics = text_metrics(&font, &text);
        let painter = Painter::new().font(&font);
        let painter =
            match color.get().as_deref() {
                Some(value) => match resolve_color(value) {
                    Ok(ResolvedColor::Solid(color)) => painter.fill_style(color),
                    Ok(ResolvedColor::Gradient { angle, stops }) => painter.fill_style(
                        gradient_paint(angle, stops, text_metrics.width, text_metrics.height),
                    ),
                    Err(error) => {
                        eprintln!("Could not resolve GradientText color {value:?}: {error}");
                        painter.fill_style(theme::TEXT_COLOR)
                    }
                },
                None => painter.fill_style(theme::TEXT_COLOR),
            };

        painter
            .text_baseline(CanvasTextBaseline::Top)
            .fill_text(&text, 0.0, 0.0)
    })
    .w(move || metrics.get().width)
    .h(move || metrics.get().height)
    .label(move || text.get())
}

fn resolved_font(font: &str) -> String {
    if font.is_empty() {
        "14px sans-serif".to_owned()
    } else {
        font.to_owned()
    }
}

fn resolve_color(value: &str) -> Result<ResolvedColor, &'static str> {
    if value.starts_with("lg") {
        return parse_gradient_shorthand(value);
    }

    parse_hex_color(value)
        .map(ResolvedColor::Solid)
        .ok_or("expected a hex color or gradient shorthand")
}

fn parse_gradient_shorthand(value: &str) -> Result<ResolvedColor, &'static str> {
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

    let stops = positions.into_iter().zip(colors).collect();
    Ok(ResolvedColor::Gradient { angle, stops })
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

fn gradient_paint(
    angle: f32,
    stops: Vec<(f32, Hsla)>,
    width: Points,
    height: Points,
) -> CanvasGradient {
    let radians = angle.to_radians();
    let direction_x = radians.sin();
    let direction_y = -radians.cos();
    let extent = width.0 * direction_x.abs() + height.0 * direction_y.abs();
    let center_x = width.0 / 2.0;
    let center_y = height.0 / 2.0;
    let half_extent = extent / 2.0;
    let mut gradient = CanvasGradient::linear(
        Point::new(
            Points(center_x - direction_x * half_extent),
            Points(center_y - direction_y * half_extent),
        ),
        Point::new(
            Points(center_x + direction_x * half_extent),
            Points(center_y + direction_y * half_extent),
        ),
    );

    for (position, color) in stops {
        gradient = gradient.add_color_stop(Percentage(position / 100.0), color);
    }
    gradient
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_role_gradient_shorthand() {
        let ResolvedColor::Gradient { angle, stops, .. } =
            resolve_color("lg90#ff0000 50#00ff00 100#0000ff 100").unwrap()
        else {
            panic!("expected gradient");
        };

        assert_eq!(angle, 90.0);
        assert_eq!(stops.len(), 3);
        assert_eq!(stops[0].0, 50.0);
        assert_eq!(stops[1].0, 100.0);
        assert_eq!(stops[2].0, 100.0);
    }

    #[test]
    fn resolves_solid_role_color() {
        assert!(matches!(resolve_color("#abc"), Ok(ResolvedColor::Solid(_))));
    }
}
