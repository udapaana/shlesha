//! The superscripts that mark a consonant, as in Tamil: க³ is ग. They stand after the vowel sign or
//! virama of their consonant, கீ³ and க்³, but the schemas list them with the consonant alone.

use std::borrow::Cow;

/// Whether the schema of this built-in script has such letters
pub(super) fn has(script: &str) -> bool {
    matches!(
        script,
        "tamil" | "bengali" | "gurmukhi" | "takri" | "bhaiksuki"
    )
}

fn is_superscript(character: char) -> bool {
    matches!(character, '²' | '³' | '⁴')
}

/// Vowel signs and viramas. The blocks from Devanagari to Malayalam have the same layout.
fn is_sign(character: char) -> bool {
    match u32::from(character) {
        code @ 0x0900..=0x0D7F => matches!(code % 0x80, 0x3E..=0x4D | 0x55..=0x57 | 0x62 | 0x63),
        0x116AD..=0x116B6 => true,           // Takri
        0x11C2F..=0x11C3B | 0x11C3F => true, // Bhaiksuki
        _ => false,
    }
}

fn is_nukta(character: char) -> bool {
    matches!(u32::from(character), code @ 0x0900..=0x0D7F if code % 0x80 == 0x3C)
        || character == '\u{116B7}'
}

/// க³ீ to கீ³
pub(super) fn after_signs(text: String) -> String {
    if !text.contains(is_superscript) {
        return text;
    }
    let mut output = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        if is_superscript(character) {
            while let Some(sign) = characters.next_if(|next| is_sign(*next)) {
                output.push(sign);
            }
        }
        output.push(character);
    }
    output
}

/// கீ³ to க³ீ. `lists` tells whether the script has a letter: in கா², as in any other text, the
/// superscript belongs to the consonant only if the two together are one.
pub(super) fn before_signs(text: &str, lists: impl Fn(&str) -> bool) -> Cow<'_, str> {
    if !text.contains(is_superscript) {
        return Cow::Borrowed(text);
    }
    let mut output = String::with_capacity(text.len());
    for character in text.chars() {
        if is_superscript(character) {
            let letters = output.trim_end_matches(is_sign);
            let bare = letters.trim_end_matches(is_nukta);
            if let Some(base) = bare.chars().next_back() {
                let start = bare.len() - base.len_utf8();
                let end = letters.len();
                if end < output.len() && lists(&format!("{}{character}", &output[start..end])) {
                    output.insert(end, character);
                    continue;
                }
            }
        }
        output.push(character);
    }
    Cow::Owned(output)
}
