//! The signs that tell apart the sounds that share a letter. `²`, `³` and `⁴` mark a consonant, as
//! in Tamil, where க³ is ग. `ʼ` marks a vowel, or the anusvara for candrabindu, and in Tamil the
//! consonants with a nukta. Where both a vowel and candrabindu have it, candrabindu has two.
//!
//! The schemas list them with the letter alone. In text they stand at the end of the syllable, so
//! that they do not cut off its vowel sign, virama, anusvara, visarga or accents: கீ³, தஂ³.

use std::borrow::Cow;

/// Whether the schema of this built-in script has such signs
pub(super) fn has(script: &str) -> bool {
    matches!(
        script,
        "tamil"
            | "bengali"
            | "gujarati"
            | "gurmukhi"
            | "malayalam"
            | "sinhala"
            | "takri"
            | "bhaiksuki"
            | "dogra"
            | "kaithi"
            | "modi"
            | "nandinagari"
            | "siddham"
            | "thai"
    )
}

const APOSTROPHE: char = 'ʼ';

fn is_superscript(character: char) -> bool {
    matches!(character, '²' | '³' | '⁴')
}

fn is_marker(character: char) -> bool {
    is_superscript(character) || character == APOSTROPHE
}

/// Vowel signs and viramas. The blocks from Devanagari to Malayalam have the same layout.
fn is_sign(character: char) -> bool {
    match u32::from(character) {
        code @ 0x0900..=0x0D7F => matches!(code % 0x80, 0x3E..=0x4D | 0x55..=0x57 | 0x62 | 0x63),
        0x0DCA..=0x0DDF | 0x0DF2 | 0x0DF3 => true, // Sinhala
        0x0E30..=0x0E3A => true,                   // Thai
        0x110B0..=0x110B9 | 0x110C2 => true,       // Kaithi
        0x115AF..=0x115BB | 0x115BF | 0x115DC | 0x115DD => true, // Siddham
        0x11630..=0x1163C | 0x1163F | 0x11640 => true, // Modi
        0x116AD..=0x116B6 => true,                 // Takri
        0x1182C..=0x11836 | 0x11839 => true,       // Dogra
        0x119D1..=0x119DD | 0x119E0 => true,       // Nandinagari
        0x11C2F..=0x11C3B | 0x11C3F => true,       // Bhaiksuki
        _ => false,
    }
}

/// Anusvara, candrabindu, visarga and accents, where they combine with the letter before them
fn is_mark(character: char) -> bool {
    match u32::from(character) {
        0x0B83 => false, // The visarga of Tamil is a letter
        0x0A70 | 0x0A71 => true,
        code @ 0x0900..=0x0D7F => matches!(code % 0x80, 0x00..=0x03 | 0x51..=0x54),
        0x0D81..=0x0D83 => true,
        0x0E47..=0x0E4E => true,
        0x1CD0..=0x1CE8 | 0x1CED | 0x1CF4 | 0x1CF7..=0x1CF9 => true,
        0xA8E0..=0xA8F1 => true,
        0x11080..=0x11082 => true,
        0x115BC..=0x115BE => true,
        0x1163D | 0x1163E => true,
        0x116AB | 0x116AC => true,
        0x11837 | 0x11838 => true,
        0x119DE | 0x119DF => true,
        0x11C3C..=0x11C3E => true,
        _ => false,
    }
}

fn is_accent(character: char) -> bool {
    matches!(u32::from(character), 0x0951..=0x0954 | 0x0E47..=0x0E4C | 0x1CD0..=0x1CE8 | 0x1CED | 0x1CF4)
}

fn is_nukta(character: char) -> bool {
    match u32::from(character) {
        code @ 0x0900..=0x0D7F => code % 0x80 == 0x3C,
        0x110BA | 0x115C0 | 0x116B7 | 0x1183A => true,
        _ => false,
    }
}

/// க³ீ to கீ³
pub(super) fn to_end_of_syllables(text: String) -> String {
    if !text.contains(is_marker) {
        return text;
    }
    let mut output = String::with_capacity(text.len());
    let mut markers = String::new();
    let mut previous = None;
    let mut mark_has_marker = false;
    for character in text.chars() {
        // A superscript after a mark is not that of a consonant: it is part of the mark
        let of_consonant = is_superscript(character) && !previous.is_some_and(is_mark);
        if of_consonant || character == APOSTROPHE {
            markers.push(character);
            mark_has_marker |= previous.is_some_and(is_mark);
        } else if markers.is_empty() {
            output.push(character);
        } else {
            // Of two nasals in a row, the signs must show which one they belong to
            let is_second = mark_has_marker && !is_accent(character);
            if is_second || !is_sign(character) && !is_mark(character) {
                output.push_str(&markers);
                markers.clear();
                mark_has_marker = false;
            }
            output.push(character);
        }
        previous = Some(character);
    }
    output + &markers
}

/// கீ³ to க³ீ. `lists` tells whether the script has a letter: a sign that belongs to none in the
/// syllable stays where it is.
pub(super) fn to_their_letters(text: &str, lists: impl Fn(&str) -> bool) -> Cow<'_, str> {
    if !text.contains(is_marker) {
        return Cow::Borrowed(text);
    }
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(is_marker) {
        output.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.find(|next| !is_marker(next)).unwrap_or(rest.len());
        place(&mut output, &rest[..end], &lists);
        rest = &rest[end..];
    }
    output.push_str(rest);
    Cow::Owned(output)
}

/// Put the markers at the end of a syllable with the letters they belong to
fn place(output: &mut String, markers: &str, lists: &impl Fn(&str) -> bool) {
    let before_marks = output.trim_end_matches(is_mark).len();
    let letter_end = output[..before_marks].trim_end_matches(is_sign).len();
    if letter_end == output.len() {
        output.push_str(markers);
        return;
    }
    let bare = output[..letter_end].trim_end_matches(is_nukta);
    let base = bare.chars().next_back();
    let base_start = bare.len() - base.map_or(0, char::len_utf8);
    let letter = &output[base_start..letter_end];

    let superscript = markers
        .chars()
        .next()
        .filter(|first| is_superscript(*first) && lists(&format!("{letter}{first}")));
    if let (Some(superscript), 1) = (superscript, markers.chars().count()) {
        output.insert(letter_end, superscript);
        return;
    }
    let letter: String = letter.chars().chain(superscript).collect();
    let markers = &markers[superscript.map_or(0, char::len_utf8)..];
    let apostrophes = markers.len() - markers.trim_start_matches(APOSTROPHE).len();
    let mut apostrophes = apostrophes / APOSTROPHE.len_utf8();
    let other = &markers[apostrophes * APOSTROPHE.len_utf8()..];

    // The last mark that is another with them, and the vowel or consonant that is
    let marks = &output[before_marks..];
    let mark_end = marks
        .char_indices()
        .rev()
        .find_map(|(at, mark)| lists(&format!("{mark}{APOSTROPHE}")).then(|| at + mark.len_utf8()));
    let listed = |start: usize| {
        start < before_marks && lists(&format!("{}{APOSTROPHE}", &output[start..before_marks]))
    };
    let virama = output[..base_start].chars().next_back();
    let of_vowel = letter_end < before_marks
        && (virama.is_some_and(|last| is_sign(last) && listed(base_start - last.len_utf8()))
            || listed(base_start)
            || listed(letter_end));
    let of_letter = !of_vowel && lists(&format!("{letter}{APOSTROPHE}"));

    let with_mark = match (mark_end, apostrophes) {
        (Some(_), 2..) => 2,
        (Some(_), 1) if !of_vowel && !of_letter => 1,
        _ => 0,
    };
    apostrophes -= with_mark;
    let with_letter = usize::from(apostrophes > 0 && (of_vowel || of_letter));
    apostrophes -= with_letter;

    // From the end, so that the positions stay valid
    let sign = APOSTROPHE.to_string();
    output.push_str(&sign.repeat(apostrophes));
    output.push_str(other);
    if let Some(mark_end) = mark_end {
        output.insert_str(before_marks + mark_end, &sign.repeat(with_mark));
    }
    if with_letter > 0 && of_vowel {
        output.insert(before_marks, APOSTROPHE);
    }
    if with_letter > 0 && of_letter {
        output.insert(letter_end, APOSTROPHE);
    }
    if let Some(superscript) = superscript {
        output.insert(letter_end, superscript);
    }
}
