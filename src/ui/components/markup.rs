use nsh_core::element::{IntoElement, ParentElement, Text, component, text};
use nsh_core::prelude::*;

use super::nevula::{Entity, EntityParams, EntityType, Span, add_text_spans, parse_markup};

#[derive(Clone, PartialEq, Props)]
pub struct MarkupProps {
    pub content: Prop<String>,
}

#[component]
pub fn Markup(props: MarkupProps) -> impl IntoElement {
    dynamic(move || {
        let content = props.content.get();
        let parsed = add_text_spans(&parse_markup(&content));
        render_entity(&parsed, &content)
    })
}

fn byte_offset(text: &str, utf16_offset: usize) -> usize {
    let mut units = 0;
    for (byte_offset, character) in text.char_indices() {
        if units >= utf16_offset {
            return byte_offset;
        }
        units += character.len_utf16();
        if units >= utf16_offset {
            return byte_offset + character.len_utf8();
        }
    }
    text.len()
}

fn span_text<'a>(source: &'a str, span: Span) -> &'a str {
    let start = byte_offset(source, span.start);
    let end = byte_offset(source, span.end);
    &source[start.min(end)..end]
}

fn render_entity(entity: &Entity, source: &str) -> Text {
    if entity.entity_type == EntityType::Custom {
        let custom_type = match &entity.params {
            EntityParams::Custom { custom_type } => custom_type.as_str(),
            _ => "unknown",
        };
        eprintln!("Invalid custom entity: {custom_type}");
        return text(span_text(source, entity.outer_span).to_owned());
    }

    let mut node = text("");
    if entity.entities.is_empty() {
        let visible_text = match (&entity.entity_type, &entity.params) {
            (EntityType::NamedLink, EntityParams::NamedLink { name, .. }) => name.as_str(),
            (EntityType::Checkbox, EntityParams::Checkbox { checked: true }) => "☑",
            (EntityType::Checkbox, EntityParams::Checkbox { checked: false }) => "☐",
            _ => span_text(source, entity.inner_span),
        };
        node = text(visible_text.to_owned());
    } else {
        for child in &entity.entities {
            node = node.child(render_entity(child, source));
        }
    }

    node = match entity.entity_type {
        EntityType::Bold => node.font_weight(FontWeight::BOLD),
        EntityType::Italic => node.italic(),
        EntityType::Underline => node.underline(),
        EntityType::Strikethrough => node.line_through(),
        EntityType::Link | EntityType::NamedLink => node.underline(),
        EntityType::Code | EntityType::CodeBlock => node.font_family("monospace"),
        EntityType::Blockquote => node.border_l_1().pl_2(),
        EntityType::Heading => match entity.params {
            EntityParams::Heading { level: 1 } => node.text_2xl().font_weight(FontWeight::BOLD),
            EntityParams::Heading { level: 2 } => node.text_xl().font_weight(FontWeight::BOLD),
            EntityParams::Heading { level: 3 } => node.text_lg().font_weight(FontWeight::BOLD),
            EntityParams::Heading { level: 4 } => node.text_base().font_weight(FontWeight::BOLD),
            EntityParams::Heading { level: 5 } => node.text_sm().font_weight(FontWeight::BOLD),
            EntityParams::Heading { level: 6 } => node.text_xs().font_weight(FontWeight::BOLD),
            _ => node.font_weight(FontWeight::BOLD),
        },
        EntityType::Color => match &entity.params {
            EntityParams::Color { color } => {
                if let Some(color) = hex_color(color) {
                    node.text_color(rgb(color))
                } else {
                    node
                }
            }
            _ => node,
        },
        _ => node,
    };

    if matches!(
        entity.entity_type,
        EntityType::Heading | EntityType::Blockquote
    ) {
        node = node.child(text("\n"));
    }
    node
}

fn hex_color(color: &str) -> Option<u32> {
    let digits = color.strip_prefix('#')?;
    match digits.len() {
        3 => {
            let mut expanded = 0_u32;
            for digit in digits.chars() {
                let value = digit.to_digit(16)?;
                expanded = (expanded << 8) | (value << 4) | value;
            }
            Some(expanded)
        }
        6 => u32::from_str_radix(digits, 16).ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_utf16_spans_from_utf8_text() {
        assert_eq!(span_text("😀 bold", Span { start: 3, end: 7 }), "bold");
    }
}
