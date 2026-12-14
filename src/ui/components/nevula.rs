use std::sync::OnceLock;

use fancy_regex::Regex;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityType {
    Text,
    Link,
    NamedLink,
    Bold,
    Italic,
    Spoiler,
    Underline,
    Strikethrough,
    Code,
    Emoji,
    EmojiName,
    CodeBlock,
    Heading,
    Blockquote,
    Color,
    Checkbox,
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum EntityParams {
    #[default]
    None,
    NamedLink {
        url: String,
        name: String,
    },
    CodeBlock {
        lang: Option<String>,
    },
    Heading {
        level: u8,
    },
    Blockquote {
        border_color: Option<String>,
    },
    Color {
        color: String,
    },
    Checkbox {
        checked: bool,
    },
    Custom {
        custom_type: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub entity_type: EntityType,
    pub inner_span: Span,
    pub outer_span: Span,
    pub entities: Vec<Entity>,
    pub params: EntityParams,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marker {
    pub entity_type: EntityType,
    pub span: Span,
    pub data: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreachableCaseError(pub String);

impl std::fmt::Display for UnreachableCaseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Unreachable case: {}", self.0)
    }
}

impl std::error::Error for UnreachableCaseError {}

pub fn contains_span(large_span: Span, small_span: Span) -> bool {
    large_span.start <= small_span.start && small_span.end <= large_span.end
}

pub fn partition<T>(list: Vec<T>, mut filter: impl FnMut(&T) -> bool) -> (Vec<T>, Vec<T>) {
    let mut matching = Vec::new();
    let mut remaining = Vec::new();
    for item in list {
        if filter(&item) {
            matching.push(item);
        } else {
            remaining.push(item);
        }
    }
    (matching, remaining)
}

pub fn find_last_index<T>(list: &[T], mut predicate: impl FnMut(&T) -> bool) -> isize {
    list.iter()
        .rposition(|item| predicate(item))
        .map_or(-1, |index| index as isize)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenType {
    Escape,
    Bold,
    Underline,
    Italic,
    Strikethrough,
    CodeBlock,
    Code,
    Spoiler,
    Checkbox,
    NamedLink,
    Link,
    LinkContained,
    Emoji,
    Color,
    CustomStart,
    CustomEnd,
    EmojiName,
    Newline,
    Egg,
}

#[derive(Clone, Debug)]
struct Token {
    token_type: TokenType,
    text: String,
    span: Span,
}

const EMOJI: &str = r"(?:(?:(?:(?:(?:\p{Emoji})(?:\u{FE0F}))|(?:(?:\p{Emoji_Modifier_Base})(?:\p{Emoji_Modifier}))|(?:\p{Emoji}))(?:[\u{E0020}-\u{E007E}]+)(?:\u{E007F}))|(?:(?:(?:(?:\p{Emoji_Modifier_Base})(?:\p{Emoji_Modifier}))|(?:(?:\p{Emoji})(?:\u{FE0F}))|(?:\p{Emoji}))(?:(?:\u{200d})(?:(?:(?:\p{Emoji_Modifier_Base})(?:\p{Emoji_Modifier}))|(?:(?:\p{Emoji})(?:\u{FE0F}))|(?:\p{Emoji})))+)|(?:(?:(?:\p{Regional_Indicator})(?:\p{Regional_Indicator}))|(?:(?:\p{Emoji_Modifier_Base})(?:\p{Emoji_Modifier}))|(?:[0-9#*]\u{FE0F}\u{20E3})|(?:(?:\p{Emoji})(?:\u{FE0F}))))|\p{Emoji_Presentation}|\p{Extended_Pictographic}";

fn token_regex() -> &'static Regex {
    static TOKENS: OnceLock<Regex> = OnceLock::new();
    TOKENS.get_or_init(|| {
        Regex::new(&format!(
            concat!(
                r"(?P<escape>\\[\\*/_~`\[\]])|",
                r"(?P<bold>\*\*)|",
                r"(?P<underline>__)|",
                r"(?P<italic>(?:\*|//|(?<!\w)_|_(?!\w)))|",
                r"(?P<strikethrough>~~)|",
                r"(?P<codeblock>```)|",
                r"(?P<code>`{{1,2}})|",
                r"(?P<spoiler>\|\|)|",
                r"(?P<checkbox>-\[(?:x| )\])|",
                r"(?P<named_link>\[(?:(?!\]\s)[\s\S])+?\]\(https?://\S+\.[\p{{Alphabetic}}\d/\\#?=+&%@!;:._~-]+\))|",
                r"(?P<link>https?://\S+\.[\p{{Alphabetic}}\d/\\#?=+&%@!;:._~-]+)|",
                r"(?P<link_contained><https?://\S+\.[\p{{Alphabetic}}\d/\\#?=+&%@!;:._~-]+>)|",
                r"(?P<emoji>{})|",
                r"(?P<color>\[#[\p{{Hex_Digit}}]{{3}}(?:[\p{{Hex_Digit}}]{{3}})?\]|\[#reset\])|",
                r"(?P<custom_start>\[(?:.|[\p{{L}}\p{{N}}\u{{21}}-\u{{2F}}_]+):)|",
                r"(?P<custom_end>\])|",
                r"(?P<emoji_name>:\w+:)|",
                r"(?P<newline>\r?\n)|",
                r"(?P<egg>§[0-9a-fr])"
            ),
            EMOJI
        ))
        .expect("the Nevula token pattern must compile")
    })
}

fn tokenize(text: &str) -> Vec<Token> {
    token_regex()
        .captures_iter(text)
        .map(|result| {
            let captures = result.expect("the Nevula token pattern must match safely");
            let found = [
                ("escape", TokenType::Escape),
                ("bold", TokenType::Bold),
                ("underline", TokenType::Underline),
                ("italic", TokenType::Italic),
                ("strikethrough", TokenType::Strikethrough),
                ("codeblock", TokenType::CodeBlock),
                ("code", TokenType::Code),
                ("spoiler", TokenType::Spoiler),
                ("checkbox", TokenType::Checkbox),
                ("named_link", TokenType::NamedLink),
                ("link", TokenType::Link),
                ("link_contained", TokenType::LinkContained),
                ("emoji", TokenType::Emoji),
                ("color", TokenType::Color),
                ("custom_start", TokenType::CustomStart),
                ("custom_end", TokenType::CustomEnd),
                ("emoji_name", TokenType::EmojiName),
                ("newline", TokenType::Newline),
                ("egg", TokenType::Egg),
            ];
            let (token_type, token_match) = found
                .iter()
                .find_map(|(name, token_type)| {
                    captures.name(name).map(|matched| (*token_type, matched))
                })
                .expect("a token match must belong to a token type");
            Token {
                token_type,
                text: token_match.as_str().to_owned(),
                span: Span {
                    start: token_match.start(),
                    end: token_match.end(),
                },
            }
        })
        .collect()
}

fn utf16_offset(text: &str, byte_offset: usize) -> usize {
    text.get(..byte_offset)
        .expect("span boundaries are UTF-8 character boundaries")
        .encode_utf16()
        .count()
}

fn map_spans_to_utf16(entity: &mut Entity, text: &str) {
    entity.inner_span = Span {
        start: utf16_offset(text, entity.inner_span.start),
        end: utf16_offset(text, entity.inner_span.end),
    };
    entity.outer_span = Span {
        start: utf16_offset(text, entity.outer_span.start),
        end: utf16_offset(text, entity.outer_span.end),
    };
    for child in &mut entity.entities {
        map_spans_to_utf16(child, text);
    }
}

fn make_entity(
    entity_type: EntityType,
    inner_span: Span,
    outer_span: Span,
    entities: Vec<Entity>,
    params: EntityParams,
) -> Entity {
    Entity {
        entity_type,
        inner_span,
        outer_span,
        entities,
        params,
    }
}

fn parse_heading_prefix(text: &str) -> Option<(u8, usize)> {
    let hashes = text.bytes().take_while(|byte| *byte == b'#').count();
    if (1..=6).contains(&hashes) && text.as_bytes().get(hashes) == Some(&b' ') {
        Some((hashes as u8, hashes + 1))
    } else {
        None
    }
}

pub fn parse_markup(text: &str) -> Entity {
    let tokens = tokenize(text);
    let mut markers = Vec::<Marker>::new();
    let mut entities = Vec::<Entity>::new();

    fn check_color(entities: &mut Vec<Entity>, markers: &mut Vec<Marker>, span: Span) -> bool {
        let marker_index = find_last_index(markers, |marker| {
            marker.entity_type == EntityType::Color
                && marker.span.start >= span.start
                && span.end >= marker.span.end
        });
        if marker_index < 0 {
            return false;
        }
        let marker = markers[marker_index as usize].clone();
        let inner_span = Span {
            start: marker.span.end,
            end: span.end,
        };
        let outer_span = Span {
            start: marker.span.start,
            end: span.end,
        };
        let (inner_entities, remaining_entities) = partition(std::mem::take(entities), |entity| {
            contains_span(outer_span, entity.inner_span)
        });
        *entities = remaining_entities;
        markers.truncate(marker_index as usize);
        check_color(
            entities,
            markers,
            Span {
                start: span.start,
                end: outer_span.start,
            },
        );
        entities.push(make_entity(
            EntityType::Color,
            inner_span,
            outer_span,
            inner_entities,
            EntityParams::Color {
                color: marker.data.unwrap_or_default(),
            },
        ));
        true
    }

    fn parse_line(text: &str, indice: Span, markers: &mut Vec<Marker>, entities: &mut Vec<Entity>) {
        let blockquote_index = markers
            .iter()
            .position(|marker| marker.entity_type == EntityType::Blockquote);
        if let Some(marker_index) = blockquote_index {
            let marker = markers[marker_index].clone();
            let inner_span = Span {
                start: marker.span.end,
                end: indice.start,
            };
            let outer_span = Span {
                start: marker.span.start,
                end: indice.end,
            };
            check_color(entities, markers, inner_span);
            let (inner_entities, remaining_entities) =
                partition(std::mem::take(entities), |entity| {
                    contains_span(outer_span, entity.outer_span)
                });
            markers.truncate(marker_index);
            *entities = remaining_entities;
            entities.push(make_entity(
                EntityType::Blockquote,
                inner_span,
                outer_span,
                inner_entities,
                EntityParams::Blockquote { border_color: None },
            ));
        }

        let heading_index = markers
            .iter()
            .position(|marker| marker.entity_type == EntityType::Heading);
        if let Some(marker_index) = heading_index {
            let marker = markers[marker_index].clone();
            let inner_span = Span {
                start: marker.span.end,
                end: indice.start,
            };
            let outer_span = Span {
                start: marker.span.start,
                end: indice.end,
            };
            check_color(entities, markers, inner_span);
            let (inner_entities, remaining_entities) =
                partition(std::mem::take(entities), |entity| {
                    contains_span(outer_span, entity.outer_span)
                });
            markers.truncate(marker_index);
            *entities = remaining_entities;
            let level = marker
                .data
                .as_deref()
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(1);
            entities.push(make_entity(
                EntityType::Heading,
                inner_span,
                outer_span,
                inner_entities,
                EntityParams::Heading { level },
            ));
        }

        if text
            .get(indice.end..)
            .is_some_and(|rest| rest.starts_with("> "))
        {
            let start = entities.last().map_or(0, |entity| entity.outer_span.end);
            check_color(
                entities,
                markers,
                Span {
                    start,
                    end: indice.end.saturating_sub(1),
                },
            );
            markers.push(Marker {
                entity_type: EntityType::Blockquote,
                span: Span {
                    start: indice.start,
                    end: indice.end + 2,
                },
                data: None,
            });
        }

        if let Some((level, prefix_len)) = text.get(indice.end..).and_then(parse_heading_prefix) {
            let start = entities.last().map_or(0, |entity| entity.outer_span.end);
            check_color(
                entities,
                markers,
                Span {
                    start,
                    end: indice.end.saturating_sub(1),
                },
            );
            markers.push(Marker {
                entity_type: EntityType::Heading,
                span: Span {
                    start: indice.start,
                    end: indice.end + prefix_len,
                },
                data: Some(level.to_string()),
            });
        }
    }

    parse_line(text, Span { start: 0, end: 0 }, &mut markers, &mut entities);

    let mut position = 0;
    while position < tokens.len() {
        let token = &tokens[position];
        let mut skip_to = None;
        let indice = token.span;
        let next_token = |token_type: TokenType, same_text: bool| {
            tokens
                .iter()
                .enumerate()
                .skip(position + 1)
                .find(|(_, candidate)| {
                    candidate.token_type == token_type
                        && (!same_text || candidate.text == token.text)
                })
        };

        match token.token_type {
            TokenType::Newline => parse_line(text, indice, &mut markers, &mut entities),
            TokenType::EmojiName => entities.push(make_entity(
                EntityType::EmojiName,
                Span {
                    start: indice.start + 1,
                    end: indice.end - 1,
                },
                indice,
                Vec::new(),
                EntityParams::None,
            )),
            TokenType::Emoji => entities.push(make_entity(
                EntityType::Emoji,
                indice,
                indice,
                Vec::new(),
                EntityParams::None,
            )),
            TokenType::Bold
            | TokenType::Italic
            | TokenType::Spoiler
            | TokenType::Underline
            | TokenType::Strikethrough => {
                let entity_type = match token.token_type {
                    TokenType::Bold => EntityType::Bold,
                    TokenType::Italic => EntityType::Italic,
                    TokenType::Spoiler => EntityType::Spoiler,
                    TokenType::Underline => EntityType::Underline,
                    _ => EntityType::Strikethrough,
                };
                if let Some(marker_index) = markers.iter().position(|marker| {
                    marker.entity_type == entity_type && marker.data.as_deref() == Some(&token.text)
                }) {
                    let marker = markers[marker_index].clone();
                    let inner_span = Span {
                        start: marker.span.end,
                        end: indice.start,
                    };
                    let outer_span = Span {
                        start: marker.span.start,
                        end: indice.end,
                    };
                    check_color(&mut entities, &mut markers, inner_span);
                    let (inner_entities, remaining_entities) =
                        partition(std::mem::take(&mut entities), |entity| {
                            contains_span(outer_span, entity.inner_span)
                        });
                    markers.truncate(marker_index);
                    entities = remaining_entities;
                    entities.push(make_entity(
                        entity_type,
                        inner_span,
                        outer_span,
                        inner_entities,
                        EntityParams::None,
                    ));
                } else {
                    markers.push(Marker {
                        entity_type,
                        span: indice,
                        data: Some(token.text.clone()),
                    });
                }
            }
            TokenType::Code | TokenType::CodeBlock => {
                let matching_type = token.token_type;
                if let Some((end_index, end_token)) =
                    next_token(matching_type, matching_type == TokenType::Code)
                {
                    let escapes = tokens[position..end_index]
                        .iter()
                        .filter(|candidate| candidate.token_type == TokenType::Escape)
                        .map(|escape| {
                            make_entity(
                                EntityType::Text,
                                Span {
                                    start: escape.span.start + 1,
                                    end: escape.span.end,
                                },
                                escape.span,
                                Vec::new(),
                                EntityParams::None,
                            )
                        })
                        .collect::<Vec<_>>();
                    let end_span = end_token.span;
                    let (inner_start, lang) = if matching_type == TokenType::CodeBlock {
                        let rest = &text[indice.end..];
                        let language_length = rest
                            .bytes()
                            .take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
                            .count();
                        let after_language = &rest[language_length..];
                        let line_ending_length = if after_language.starts_with("\r\n") {
                            2
                        } else if after_language.starts_with('\n') {
                            1
                        } else {
                            0
                        };
                        if line_ending_length == 0 {
                            (indice.end, None)
                        } else {
                            (
                                indice.end + language_length + line_ending_length,
                                Some(rest[..language_length].to_owned()),
                            )
                        }
                    } else {
                        (indice.end, None)
                    };
                    let color_span = if matching_type == TokenType::Code {
                        Span {
                            start: indice.start,
                            end: indice.start,
                        }
                    } else {
                        Span {
                            start: entities.last().map_or(0, |entity| entity.outer_span.end),
                            end: indice.start,
                        }
                    };
                    check_color(&mut entities, &mut markers, color_span);
                    entities.push(make_entity(
                        if matching_type == TokenType::Code {
                            EntityType::Code
                        } else {
                            EntityType::CodeBlock
                        },
                        Span {
                            start: inner_start,
                            end: end_span.start,
                        },
                        Span {
                            start: indice.start,
                            end: end_span.end,
                        },
                        escapes,
                        if matching_type == TokenType::CodeBlock {
                            EntityParams::CodeBlock { lang }
                        } else {
                            EntityParams::None
                        },
                    ));
                    skip_to = Some(end_index + 1);
                }
            }
            TokenType::Checkbox => {
                let checked = token.text == "-[x]";
                entities.push(make_entity(
                    EntityType::Checkbox,
                    Span {
                        start: indice.start,
                        end: indice.start,
                    },
                    indice,
                    Vec::new(),
                    EntityParams::Checkbox { checked },
                ));
            }
            TokenType::Color | TokenType::Egg => {
                let color = if token.token_type == TokenType::Color {
                    token.text[1..token.text.len() - 1].to_owned()
                } else {
                    match token.text.as_str() {
                        "§0" => "#000",
                        "§1" => "#00A",
                        "§2" => "#0A0",
                        "§3" => "#0AA",
                        "§4" => "#A00",
                        "§5" => "#A0A",
                        "§6" => "#FA0",
                        "§7" => "#AAA",
                        "§8" => "#555",
                        "§9" => "#55F",
                        "§a" => "#5F5",
                        "§b" => "#5FF",
                        "§c" => "#F55",
                        "§d" => "#F5F",
                        "§e" => "#FF5",
                        "§f" => "#FFF",
                        "§r" => "#reset",
                        _ => unreachable!("matched egg tokens use the supported color codes"),
                    }
                    .to_owned()
                };
                let color = if color == "#reset" {
                    check_color(&mut entities, &mut markers, indice);
                    "reset".to_owned()
                } else {
                    color
                };
                markers.push(Marker {
                    entity_type: EntityType::Color,
                    span: indice,
                    data: Some(color),
                });
            }
            TokenType::CustomStart => {
                if let Some((end_index, end_token)) = next_token(TokenType::CustomEnd, false) {
                    let escapes = tokens[position..end_index]
                        .iter()
                        .filter(|candidate| candidate.token_type == TokenType::Escape)
                        .map(|escape| {
                            make_entity(
                                EntityType::Text,
                                Span {
                                    start: escape.span.start + 1,
                                    end: escape.span.end,
                                },
                                escape.span,
                                Vec::new(),
                                EntityParams::None,
                            )
                        })
                        .collect();
                    let color_start = entities.last().map_or(0, |entity| entity.outer_span.end);
                    check_color(
                        &mut entities,
                        &mut markers,
                        Span {
                            start: color_start,
                            end: indice.start,
                        },
                    );
                    entities.push(make_entity(
                        EntityType::Custom,
                        Span {
                            start: indice.end,
                            end: end_token.span.start,
                        },
                        Span {
                            start: indice.start,
                            end: end_token.span.end,
                        },
                        escapes,
                        EntityParams::Custom {
                            custom_type: token.text[1..token.text.len() - 1].to_owned(),
                        },
                    ));
                    skip_to = Some(end_index + 1);
                }
            }
            TokenType::LinkContained => entities.push(make_entity(
                EntityType::Link,
                Span {
                    start: indice.start + 1,
                    end: indice.end - 1,
                },
                indice,
                Vec::new(),
                EntityParams::None,
            )),
            TokenType::NamedLink => {
                let open_paren = token
                    .text
                    .find("](")
                    .expect("named link has an opening URL");
                let name = token.text[1..open_paren].to_owned();
                let url = token.text[open_paren + 2..token.text.len() - 1].to_owned();
                entities.push(make_entity(
                    EntityType::NamedLink,
                    indice,
                    indice,
                    Vec::new(),
                    EntityParams::NamedLink { url, name },
                ));
            }
            TokenType::Link => entities.push(make_entity(
                EntityType::Link,
                indice,
                indice,
                Vec::new(),
                EntityParams::None,
            )),
            TokenType::Escape => entities.push(make_entity(
                EntityType::Text,
                Span {
                    start: indice.start + 1,
                    end: indice.end,
                },
                indice,
                Vec::new(),
                EntityParams::None,
            )),
            TokenType::CustomEnd => {}
        }

        position = skip_to.unwrap_or(position + 1);
    }

    parse_line(
        text,
        Span {
            start: text.len(),
            end: text.len(),
        },
        &mut markers,
        &mut entities,
    );
    let remaining_start = entities.last().map_or(0, |entity| entity.outer_span.end);
    check_color(
        &mut entities,
        &mut markers,
        Span {
            start: remaining_start,
            end: text.len(),
        },
    );
    if !entities.is_empty() {
        check_color(
            &mut entities,
            &mut markers,
            Span {
                start: 0,
                end: text.len(),
            },
        );
    }

    let mut root = make_entity(
        EntityType::Text,
        Span {
            start: 0,
            end: text.len(),
        },
        Span {
            start: 0,
            end: text.len(),
        },
        entities,
        EntityParams::None,
    );
    map_spans_to_utf16(&mut root, text);
    root
}

pub fn add_text_spans(entity: &Entity) -> Entity {
    if entity.entity_type == EntityType::Text && entity.entities.is_empty() {
        return entity.clone();
    }

    let mut entities = Vec::new();
    for child in &entity.entities {
        let start = entities
            .last()
            .map_or(entity.inner_span.start, |last: &Entity| last.outer_span.end);
        let text_span = Span {
            start,
            end: child.outer_span.start,
        };
        if text_span.end > text_span.start {
            entities.push(make_entity(
                EntityType::Text,
                text_span,
                text_span,
                Vec::new(),
                EntityParams::None,
            ));
        }
        entities.push(add_text_spans(child));
    }
    let ending_start = entities
        .last()
        .map_or(entity.inner_span.start, |last| last.outer_span.end);
    let ending_text_span = Span {
        start: ending_start,
        end: entity.inner_span.end,
    };
    if ending_text_span.end > ending_text_span.start {
        entities.push(make_entity(
            EntityType::Text,
            ending_text_span,
            ending_text_span,
            Vec::new(),
            EntityParams::None,
        ));
    }
    Entity {
        entities,
        ..entity.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn byte_offset_for_utf16(text: &str, offset: usize) -> usize {
        let mut units = 0;
        for (byte_offset, character) in text.char_indices() {
            if units >= offset {
                return byte_offset;
            }
            units += character.len_utf16();
            if units >= offset {
                return byte_offset + character.len_utf8();
            }
        }
        text.len()
    }

    fn collect_text_slices(entity: &Entity, text: &str, found: &mut Vec<String>) {
        if entity.entity_type == EntityType::Text && entity.entities.is_empty() {
            let start = byte_offset_for_utf16(text, entity.inner_span.start);
            let end = byte_offset_for_utf16(text, entity.inner_span.end);
            found.push(text[start..end].to_owned());
            return;
        }
        for child in &entity.entities {
            collect_text_slices(child, text, found);
        }
    }

    fn collect_entity_types(entity: &Entity, found: &mut Vec<EntityType>) {
        if entity.entity_type != EntityType::Text {
            found.push(entity.entity_type);
        }
        for child in &entity.entities {
            collect_entity_types(child, found);
        }
    }

    fn assert_markup_shape(
        text: &str,
        expected_types: &[EntityType],
        expected_text: &[&str],
    ) -> Entity {
        let parsed = add_text_spans(&parse_markup(text));
        let mut entity_types = Vec::new();
        let mut text_slices = Vec::new();
        collect_entity_types(&parsed, &mut entity_types);
        collect_text_slices(&parsed, text, &mut text_slices);
        assert_eq!(entity_types, expected_types, "markup: {text:?}");
        assert_eq!(text_slices, expected_text, "markup: {text:?}");
        parsed
    }

    fn color_values(entity: &Entity, found: &mut Vec<String>) {
        if let EntityParams::Color { color } = &entity.params {
            found.push(color.clone());
        }
        for child in &entity.entities {
            color_values(child, found);
        }
    }

    fn entities_of_type(entity: &Entity, entity_type: EntityType, found: &mut Vec<Entity>) {
        if entity.entity_type == entity_type {
            found.push(entity.clone());
        }
        for child in &entity.entities {
            entities_of_type(child, entity_type, found);
        }
    }

    #[test]
    fn parses_inline_markup_and_named_links() {
        let parsed = parse_markup("**bold** and [read](https://example.com)");
        let mut bold = Vec::new();
        let mut links = Vec::new();
        entities_of_type(&parsed, EntityType::Bold, &mut bold);
        entities_of_type(&parsed, EntityType::NamedLink, &mut links);

        assert_eq!(bold.len(), 1);
        assert_eq!(links.len(), 1);
        assert_eq!(
            links[0].params,
            EntityParams::NamedLink {
                url: "https://example.com".to_owned(),
                name: "read".to_owned()
            }
        );
    }

    #[test]
    fn spans_use_javascript_utf16_offsets() {
        let parsed = parse_markup("😀 **bold**");
        let bold = parsed
            .entities
            .iter()
            .find(|entity| entity.entity_type == EntityType::Bold)
            .expect("bold entity");
        assert_eq!(bold.outer_span, Span { start: 3, end: 11 });
    }

    #[test]
    fn parses_heading_quote_checkbox_and_legacy_colors() {
        let parsed = parse_markup("# title\n> quote\n-[x] §a green");
        assert!(
            parsed
                .entities
                .iter()
                .any(|entity| entity.entity_type == EntityType::Heading)
        );
        assert!(
            parsed
                .entities
                .iter()
                .any(|entity| entity.entity_type == EntityType::Blockquote)
        );
        let mut checkboxes = Vec::new();
        let mut colors = Vec::new();
        entities_of_type(&parsed, EntityType::Checkbox, &mut checkboxes);
        entities_of_type(&parsed, EntityType::Color, &mut colors);
        assert_eq!(
            checkboxes[0].params,
            EntityParams::Checkbox { checked: true }
        );
        assert!(colors.iter().any(|entity| {
            entity.params
                == EntityParams::Color {
                    color: "#5F5".to_owned(),
                }
        }));
    }

    #[test]
    fn add_text_spans_fills_gaps_between_entities() {
        let parsed = parse_markup("before **inside** after");
        let with_text = add_text_spans(&parsed);
        assert_eq!(with_text.entities.len(), 3);
        assert_eq!(with_text.entities[0].entity_type, EntityType::Text);
        assert_eq!(with_text.entities[1].entity_type, EntityType::Bold);
        assert_eq!(with_text.entities[2].entity_type, EntityType::Text);
    }

    #[test]
    fn parses_code_custom_and_emoji_tokens() {
        let parsed = parse_markup("`inline` ```rs\nlet x = 1;\n``` [tag:value] 😀");
        let mut code = Vec::new();
        let mut code_blocks = Vec::new();
        let mut custom = Vec::new();
        let mut emoji = Vec::new();
        entities_of_type(&parsed, EntityType::Code, &mut code);
        entities_of_type(&parsed, EntityType::CodeBlock, &mut code_blocks);
        entities_of_type(&parsed, EntityType::Custom, &mut custom);
        entities_of_type(&parsed, EntityType::Emoji, &mut emoji);

        assert_eq!(code.len(), 1);
        assert_eq!(code_blocks.len(), 1);
        assert_eq!(
            code_blocks[0].params,
            EntityParams::CodeBlock {
                lang: Some("rs".to_owned())
            }
        );
        assert_eq!(
            custom[0].params,
            EntityParams::Custom {
                custom_type: "tag".to_owned()
            }
        );
        assert_eq!(emoji.len(), 1);
    }

    #[test]
    fn parses_escaped_markup_and_spoilers() {
        let parsed = parse_markup(r"\*literal\* ||hidden||");
        let mut spoilers = Vec::new();
        entities_of_type(&parsed, EntityType::Spoiler, &mut spoilers);
        assert_eq!(spoilers.len(), 1);
        assert_eq!(spoilers[0].inner_span, Span { start: 14, end: 20 });
        assert_eq!(parsed.entities[0].inner_span, Span { start: 1, end: 2 });
    }

    #[test]
    fn parses_remaining_inline_tokens_and_color_reset() {
        let parsed = parse_markup(
            "~~gone~~ __under__ //italic// <https://example.com> :smile: [#f00]red[#reset]",
        );
        for entity_type in [
            EntityType::Strikethrough,
            EntityType::Underline,
            EntityType::Italic,
            EntityType::Link,
            EntityType::EmojiName,
        ] {
            let mut found = Vec::new();
            entities_of_type(&parsed, entity_type, &mut found);
            assert_eq!(found.len(), 1, "expected one {entity_type:?} entity");
        }
        let mut colors = Vec::new();
        entities_of_type(&parsed, EntityType::Color, &mut colors);
        assert_eq!(colors.len(), 2);
        assert_eq!(
            colors[1].params,
            EntityParams::Color {
                color: "reset".to_owned()
            }
        );
    }

    #[test]
    fn matches_typescript_nested_and_block_markup_cases() {
        let nested = "__~~**//italic bold  ``code`` strikethrough underline//**~~__";
        assert_markup_shape(
            nested,
            &[
                EntityType::Underline,
                EntityType::Strikethrough,
                EntityType::Bold,
                EntityType::Italic,
                EntityType::Code,
            ],
            &["italic bold  ", "code", " strikethrough underline"],
        );

        let complex = "> blockquote **bold //italic bold// bold** __underline__ ** <- unmatched marker should be safely ignored ``code//not italic because code//`` trailing text";
        assert_markup_shape(
            complex,
            &[
                EntityType::Blockquote,
                EntityType::Bold,
                EntityType::Italic,
                EntityType::Underline,
                EntityType::Code,
            ],
            &[
                "blockquote ",
                "bold ",
                "italic bold",
                " bold",
                " ",
                "underline",
                " ** <- unmatched marker should be safely ignored ",
                "code//not italic because code//",
                " trailing text",
            ],
        );

        assert_markup_shape(
            "> hello world!",
            &[EntityType::Blockquote],
            &["hello world!"],
        );
        assert_markup_shape(
            "\n> hello world!\n> hello world 2!",
            &[EntityType::Blockquote, EntityType::Blockquote],
            &["hello world!", "hello world 2!"],
        );
        assert_markup_shape("abc ]", &[], &["abc ]"]);
        assert_markup_shape(
            "1__2**3**4__5",
            &[EntityType::Underline, EntityType::Bold],
            &["1", "2", "3", "4", "5"],
        );

        let indented = "\n> a blockquote!\n    > not a blockquote\n  ";
        let parsed = parse_markup(indented);
        let quote = parsed.entities.first().expect("leading blockquote entity");
        assert_eq!(quote.entity_type, EntityType::Blockquote);
        assert_eq!(quote.outer_span, Span { start: 0, end: 17 });
        assert_eq!(quote.inner_span, Span { start: 3, end: 16 });
    }

    #[test]
    fn matches_typescript_inline_code_block_and_delimiter_cases() {
        for (text, types, slices) in [
            (
                "**hello world!**",
                vec![EntityType::Bold],
                vec!["hello world!"],
            ),
            (
                "//hello world!//",
                vec![EntityType::Italic],
                vec!["hello world!"],
            ),
            (
                "*hello world!*",
                vec![EntityType::Italic],
                vec!["hello world!"],
            ),
            (
                "_hello world!_",
                vec![EntityType::Italic],
                vec!["hello world!"],
            ),
            (
                "__hello world!__",
                vec![EntityType::Underline],
                vec!["hello world!"],
            ),
            (
                "~~hello world!~~",
                vec![EntityType::Strikethrough],
                vec!["hello world!"],
            ),
            (
                "``hello world!``",
                vec![EntityType::Code],
                vec!["hello world!"],
            ),
            (
                "`hello world!`",
                vec![EntityType::Code],
                vec!["hello world!"],
            ),
            ("_hello world!*", vec![], vec!["_hello world!*"]),
            ("``hello world!`", vec![], vec!["``hello world!`"]),
            ("`hello world!``", vec![], vec!["`hello world!``"]),
        ] {
            assert_markup_shape(&text, &types, &slices);
        }

        let codeblocks = "```js\nlet x = 0;\n```\n\n```\njust text\n```";
        let parsed = assert_markup_shape(
            codeblocks,
            &[EntityType::CodeBlock, EntityType::CodeBlock],
            &["let x = 0;\n", "\n\n", "just text\n"],
        );
        let mut blocks = Vec::new();
        entities_of_type(&parsed, EntityType::CodeBlock, &mut blocks);
        assert_eq!(
            blocks
                .iter()
                .map(|block| block.params.clone())
                .collect::<Vec<_>>(),
            vec![
                EntityParams::CodeBlock {
                    lang: Some("js".to_owned())
                },
                EntityParams::CodeBlock {
                    lang: Some(String::new())
                },
            ]
        );
    }

    #[test]
    fn matches_typescript_custom_escape_emoji_link_and_checkbox_cases() {
        assert_markup_shape(
            "[name: hello world!]",
            &[EntityType::Custom],
            &[" hello world!"],
        );
        assert_markup_shape(
            "[@: hello world!]",
            &[EntityType::Custom],
            &[" hello world!"],
        );
        assert_markup_shape(r"\[@: hello world!]", &[], &["[", "@: hello world!]"]);
        assert_markup_shape(
            r"`` hello \`` world! ``",
            &[EntityType::Code],
            &[" hello ", "`", "` world! "],
        );
        assert_markup_shape(
            r"``` hello \``` world! ```",
            &[EntityType::CodeBlock],
            &[" hello ", "`", "`` world! "],
        );
        assert_markup_shape(
            r"[name: hello \] world! ]",
            &[EntityType::Custom],
            &[" hello ", "]", " world! "],
        );
        assert_markup_shape(
            "hello 🏳️‍🌈1️⃣👋🏽 1 world",
            &[EntityType::Emoji, EntityType::Emoji, EntityType::Emoji],
            &["hello ", "🏳️‍🌈", "1️⃣", "👋🏽", " 1 world"],
        );
        assert_markup_shape(
            "hello :sparkles: world",
            &[EntityType::EmojiName],
            &["hello ", "sparkles", " world"],
        );
        assert_markup_shape(
            "hello https://example.com world",
            &[EntityType::Link],
            &["hello ", "https://example.com", " world"],
        );
        assert_markup_shape(
            "hello <https://example.com> world",
            &[EntityType::Link],
            &["hello ", "https://example.com", " world"],
        );
        assert_markup_shape(
            "hello https://example.com) world",
            &[EntityType::Link],
            &["hello ", "https://example.com", ") world"],
        );
        assert_markup_shape(
            "hello https://example.com/example?example=123) world",
            &[EntityType::Link],
            &[
                "hello ",
                "https://example.com/example?example=123",
                ") world",
            ],
        );
        assert_markup_shape(
            "hello https://example.com/example#123) world",
            &[EntityType::Link],
            &["hello ", "https://example.com/example#123", ") world"],
        );
        assert_markup_shape(
            "hello -[ ] world",
            &[EntityType::Checkbox],
            &["hello ", " world"],
        );
        assert_markup_shape(
            "hello -[x] world",
            &[EntityType::Checkbox],
            &["hello ", " world"],
        );
        assert_markup_shape("hello -[g] -[] world", &[], &["hello -[g] -[] world"]);
        assert_markup_shape(
            "-[ ] hello -[x]-[ ] world -[x]",
            &[
                EntityType::Checkbox,
                EntityType::Checkbox,
                EntityType::Checkbox,
                EntityType::Checkbox,
            ],
            &[" hello ", " world "],
        );
        assert_markup_shape(
            "hello ||secret|| world",
            &[EntityType::Spoiler],
            &["hello ", "secret", " world"],
        );
    }

    #[test]
    fn matches_typescript_color_scope_reset_and_legacy_code_cases() {
        for (text, types, slices, expected_colors) in [
            (
                "hello [#f00] red world",
                vec![EntityType::Color],
                vec!["hello ", " red world"],
                vec!["#f00"],
            ),
            (
                "hello **[#f00] red** world",
                vec![EntityType::Bold, EntityType::Color],
                vec!["hello ", " red", " world"],
                vec!["#f00"],
            ),
            (
                "hello **[#f00] red [#reset] not red** world",
                vec![EntityType::Bold, EntityType::Color, EntityType::Color],
                vec!["hello ", " red ", " not red", " world"],
                vec!["#f00", "reset"],
            ),
            (
                "> [#f00] hello red world\nnot red",
                vec![EntityType::Blockquote, EntityType::Color],
                vec![" hello red world", "not red"],
                vec!["#f00"],
            ),
            (
                "[#f01] hello red [#reset] not red\n> [#f02] hello red [#reset] not red world\nno style",
                vec![
                    EntityType::Color,
                    EntityType::Color,
                    EntityType::Blockquote,
                    EntityType::Color,
                    EntityType::Color,
                ],
                vec![
                    " hello red ",
                    " not red",
                    " hello red ",
                    " not red world",
                    "no style",
                ],
                vec!["#f01", "reset", "#f02", "reset"],
            ),
            (
                "[#f01] 1 [#f02] 2 [#f03] 3 ",
                vec![EntityType::Color, EntityType::Color, EntityType::Color],
                vec![" 1 ", " 2 ", " 3 "],
                vec!["#f01", "#f02", "#f03"],
            ),
            (
                "[#f01] 1 ```2```[#f03] 3",
                vec![EntityType::Color, EntityType::CodeBlock, EntityType::Color],
                vec![" 1 ", "2", " 3"],
                vec!["#f01", "#f03"],
            ),
            (
                "[#f01] 1 `2` 3 [#f04] 4 [#f05] 5",
                vec![
                    EntityType::Color,
                    EntityType::Code,
                    EntityType::Color,
                    EntityType::Color,
                ],
                vec![" 1 ", "2", " 3 ", " 4 ", " 5"],
                vec!["#f01", "#f04", "#f05"],
            ),
            (
                "[#f01] 1 [test: hello world!]",
                vec![EntityType::Color, EntityType::Custom],
                vec![" 1 ", " hello world!"],
                vec!["#f01"],
            ),
            (
                "**bold** [#ff0011] **test `code`**",
                vec![
                    EntityType::Bold,
                    EntityType::Color,
                    EntityType::Bold,
                    EntityType::Code,
                ],
                vec!["bold", " ", " ", "test ", "code"],
                vec!["#ff0011"],
            ),
            (
                "§0 1 §r 2 §k 3",
                vec![EntityType::Color, EntityType::Color],
                vec![" 1 ", " 2 §k 3"],
                vec!["#000", "reset"],
            ),
        ] {
            let parsed = assert_markup_shape(&text, &types, &slices);
            let mut colors = Vec::new();
            color_values(&parsed, &mut colors);
            assert_eq!(colors, expected_colors, "markup: {text:?}");
        }
    }

    #[test]
    fn matches_typescript_plain_text_emoji_and_advanced_text_spans() {
        assert_markup_shape("hello world!", &[], &["hello world!"]);
        assert_markup_shape(
            "hello ✨ world",
            &[EntityType::Emoji],
            &["hello ", "✨", " world"],
        );

        assert_markup_shape(
            "> 1__2__3\n4 ```not\n5\n``` 6\n7",
            &[
                EntityType::Blockquote,
                EntityType::Underline,
                EntityType::CodeBlock,
            ],
            &["1", "2", "3", "4 ", "5\n", " 6\n7"],
        );
    }
}
