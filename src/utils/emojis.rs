use crate::config::EMOJI_BASE;

const ZERO_WIDTH_JOINER: char = '\u{200d}';
const VARIATION_SELECTOR_16: char = '\u{fe0f}';

pub fn unicode_to_twemoji_url(unicode: &str) -> String {
    let contains_zero_width_joiner = unicode.contains(ZERO_WIDTH_JOINER);
    let code_point = unicode
        .chars()
        .filter(|character| contains_zero_width_joiner || *character != VARIATION_SELECTOR_16)
        .map(|character| format!("{:x}", character as u32))
        .collect::<Vec<_>>()
        .join("-");

    format!("{EMOJI_BASE}{code_point}.svg")
}
