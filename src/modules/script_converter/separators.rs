//! What stands between two letters that would be read as another if they were written together:
//! अइ is `a:i` in Roman, as ISO 15919 has it, since `ai` is ऐ. In Indic scripts a zero-width
//! non-joiner does the same for a virama and a vowel, where the vowel is written with a consonant.
//!
//! An empty unknown token stands between Roman letters for an order that they alone do not show:
//! a consonant with virama before an independent vowel (क्ऋ, not कृ), and an accent before an
//! anusvara, candrabindu or visarga.
//!
//! A separator also stands between foreign text and a letter that would be read as one: `.` and g
//! in Velthuis, where `.g` is ग़.
//!
//! A text can have such characters itself, so one that stands there is written once more.

use crate::modules::hub::{AbugidaToken, AlphabetToken, HubToken, HubTokenSequence, UnknownText};
use std::borrow::Cow;
use std::ops::Range;

const ROMAN: &str = ":";
const INDIC: &str = "\u{200C}";

/// The pairs of tokens of a script that run together
pub struct Separators {
    is_alphabet: bool,
    /// Whether any letters of the script run together
    is_needed: bool,
    /// For the index of each token, a bit for the index of each that cannot follow it
    rows: Vec<[u64; 4]>,
    /// Three tokens that run together where the first two do not: L, L and i are ळ्ळि, but `LLi` is
    /// ऌ in ITRANS. The separator stands before the third.
    threes: Vec<[usize; 3]>,
    /// For the index of each token, whether it is the third of any: few are, which saves the search
    ends_three: Vec<bool>,
    /// The spellings that start with a character that is foreign text by itself, without it: in
    /// Velthuis, `.g` is a letter, so that a full stop before g needs a separator
    after_foreign: Vec<(char, String)>,
    /// How the tokens are written, by index
    written: Vec<String>,
}

#[inline]
fn index(token: &HubToken) -> Option<usize> {
    match token {
        HubToken::Alphabet(token) => token.index(),
        HubToken::Abugida(token) => token.index(),
    }
}

impl Separators {
    /// `write` gives the spelling of a token, and `longest` the length of the longest spelling
    /// that a text starts with. `spellings` are all that the schema reads.
    pub(crate) fn new(
        is_alphabet: bool,
        write: impl Fn(&HubToken) -> Option<String>,
        spellings: &[&str],
        longest: impl Fn(&str) -> Option<usize>,
    ) -> Self {
        let all: Vec<HubToken> = if is_alphabet {
            AlphabetToken::ALL
                .iter()
                .cloned()
                .map(HubToken::Alphabet)
                .collect()
        } else {
            AbugidaToken::ALL
                .iter()
                .cloned()
                .map(HubToken::Abugida)
                .collect()
        };
        let mut rows = vec![[0; 4]; all.len()];
        let written: Vec<(usize, HubToken, String)> = (all.into_iter().enumerate())
            .filter_map(|(index, token)| write(&token).map(|text| (index, token, text)))
            .collect();
        let mut text = String::new();
        for (row, first, start) in &written {
            text.clone_from(start);
            for (column, second, end) in &written {
                let may_meet = is_alphabet
                    || *first == HubToken::Abugida(AbugidaToken::MarkVirama) && second.is_vowel()
                    || first.is_vedic_accent() && second.is_vedic_accent();
                if !may_meet {
                    continue;
                }
                text.truncate(start.len());
                text.push_str(end);
                if longest(&text) != Some(start.len()) {
                    rows[*row][column / 64] |= 1 << (column % 64);
                }
            }
        }
        let mut threes = Vec::new();
        for spelling in spellings.iter().filter(|_| is_alphabet) {
            for (first, _, start) in &written {
                let Some(after_first) = spelling.strip_prefix(start.as_str()) else {
                    continue;
                };
                for (second, _, middle) in &written {
                    let Some(rest) = after_first.strip_prefix(middle.as_str()) else {
                        continue;
                    };
                    if rest.is_empty() || rows[*first][second / 64] >> (second % 64) & 1 == 1 {
                        continue;
                    }
                    let thirds = written.iter().filter(|(_, _, end)| end.starts_with(rest));
                    threes.extend(thirds.map(|(third, _, _)| [*first, *second, *third]));
                }
            }
        }
        let after_foreign = (spellings.iter().filter(|_| is_alphabet))
            .filter_map(|spelling| {
                let first = spelling.chars().next()?;
                // Not letters: words of another language stay as they are
                if first.is_alphanumeric() {
                    return None;
                }
                let (alone, rest) = spelling.split_at(first.len_utf8());
                (!rest.is_empty() && longest(alone).is_none()).then(|| (first, rest.to_string()))
            })
            .collect();
        let mut ends_three = vec![false; rows.len()];
        for [_, _, third] in &threes {
            ends_three[*third] = true;
        }
        let mut texts = vec![String::new(); rows.len()];
        for (index, _, text) in written {
            texts[index] = text;
        }
        Self {
            after_foreign,
            written: texts,
            is_alphabet,
            is_needed: is_alphabet || rows.iter().flatten().any(|bits| *bits != 0),
            rows,
            threes,
            ends_three,
        }
    }

    fn run_together(&self, first: &HubToken, second: &HubToken) -> bool {
        match (index(first), index(second)) {
            (Some(row), Some(column)) => self.rows[row][column / 64] >> (column % 64) & 1 == 1,
            _ => false,
        }
    }

    /// Whether foreign text and the tokens after it would be read as a letter
    fn is_read_with_foreign(&self, foreign: &HubToken, after: &[HubToken]) -> bool {
        let mut characters = foreign.as_unknown_string().unwrap_or("").chars();
        let (Some(first), None) = (characters.next(), characters.next()) else {
            return false;
        };
        let before_letter = after.first().is_some_and(|token| index(token).is_some());
        if !before_letter || !self.after_foreign.iter().any(|(start, _)| *start == first) {
            return false;
        }
        let separator = self.separator();
        let mut text = String::new();
        // No such spelling takes more than four tokens: `@av`, `(gm)`
        for (place, token) in after.iter().take(4).enumerate() {
            let kept_apart = place > 0 && self.run_together(&after[place - 1], token);
            if kept_apart || *token == separator || is_empty(token) {
                break;
            }
            match index(token) {
                Some(index) => text.push_str(&self.written[index]),
                None => text.push_str(token.as_unknown_string().unwrap_or("")),
            }
        }
        (self.after_foreign.iter()).any(|(start, rest)| *start == first && text.starts_with(rest))
    }

    /// Whether a token needs a separator before it, after these
    fn is_read_otherwise(&self, before: &[HubToken], next: &HubToken) -> bool {
        let Some((last, before)) = before.split_last() else {
            return false;
        };
        self.run_together(last, next)
            || index(next).is_some_and(|third| self.ends_three[third])
                && before.last().is_some_and(|first| {
                    match (index(first), index(last), index(next)) {
                        (Some(first), Some(second), Some(third)) => {
                            self.threes.contains(&[first, second, third])
                        }
                        _ => false,
                    }
                })
    }

    /// Whether the order of the two can need an empty token
    fn can_be_apart(&self, first: &HubToken, second: &HubToken) -> bool {
        self.is_alphabet
            && ((first.is_consonant() && second.is_vowel())
                || (first.is_vedic_accent() && second.is_yogavaha()))
    }

    fn separator(&self) -> HubToken {
        if self.is_alphabet {
            HubToken::Alphabet(AlphabetToken::Unknown(ROMAN.into()))
        } else {
            HubToken::Abugida(AbugidaToken::Unknown(INDIC.into()))
        }
    }

    fn is_separator(&self, token: &HubToken) -> bool {
        token.as_unknown_string() == Some(self.text())
    }

    fn text(&self) -> &'static str {
        if self.is_alphabet {
            ROMAN
        } else {
            INDIC
        }
    }

    /// Where separators have to be written. Most texts have few such places or none.
    fn places(&self, tokens: &[HubToken]) -> Vec<Place> {
        let mut places = Vec::new();
        if !self.is_needed {
            return places;
        }
        let mut position = 0;
        let mut row = tokens.first().and_then(index);
        while let Some(next) = tokens.get(position + 1) {
            let start = position + 1;
            let column = index(next);
            let together = match (row, column) {
                // Two letters, as nearly everywhere
                (Some(row), Some(column)) => {
                    self.rows[row][column / 64] >> (column % 64) & 1 == 1
                        || self.ends_three[column] && self.is_read_otherwise(&tokens[..start], next)
                }
                (None, Some(_)) => self.is_read_with_foreign(&tokens[position], &tokens[start..]),
                (_, None) if !is_empty(next) && !self.is_separator(next) => false,
                // Separators or empty tokens of the text itself
                _ => {
                    let between = tokens[start..]
                        .iter()
                        .take_while(|token| is_empty(token) || self.is_separator(token));
                    position = start + between.count();
                    if position == tokens.len() {
                        break;
                    }
                    places.extend(self.instead_of(tokens, start..position));
                    row = index(&tokens[position]);
                    continue;
                }
            };
            if together {
                places.push(Place {
                    instead_of: start..start,
                    separators: 1,
                });
            }
            position = start;
            row = column;
        }
        places
    }

    /// What to write for the separators and empty tokens of the text that stand between two
    /// others. `None` leaves them as they are.
    fn instead_of(&self, tokens: &[HubToken], between: Range<usize>) -> Option<Place> {
        let (before, next) = (&tokens[..between.start], &tokens[between.end]);
        let token = before.last()?;
        let together = self.is_read_otherwise(before, next)
            || self.is_read_with_foreign(token, &tokens[between.end..]);
        let apart = self.can_be_apart(token, next);
        if !together && !apart {
            return None;
        }
        let written = tokens[between.clone()].iter();
        let written = written.filter(|token| self.is_separator(token)).count();
        Some(Place {
            instead_of: between,
            separators: usize::from(together) + written + usize::from(apart),
        })
    }

    /// Write the tokens with the separators. `write` adds those between two separators.
    pub(crate) fn write(
        &self,
        tokens: &[HubToken],
        output: &mut String,
        write: impl Fn(&[HubToken], &mut String),
    ) {
        let mut position = 0;
        for place in self.places(tokens) {
            write(&tokens[position..place.instead_of.start], output);
            output.extend(std::iter::repeat_n(self.text(), place.separators));
            position = place.instead_of.end;
        }
        write(&tokens[position..], output);
    }

    /// The tokens to write, with the separators
    pub(crate) fn insert<'a>(&self, tokens: &'a HubTokenSequence) -> Cow<'a, HubTokenSequence> {
        let places = self.places(tokens);
        if places.is_empty() {
            return Cow::Borrowed(tokens);
        }
        let mut output: HubTokenSequence = Vec::with_capacity(tokens.len() + places.len());
        let mut position = 0;
        for place in places {
            output.extend_from_slice(&tokens[position..place.instead_of.start]);
            output.extend(std::iter::repeat_n(self.separator(), place.separators));
            position = place.instead_of.end;
        }
        output.extend_from_slice(&tokens[position..]);
        Cow::Owned(output)
    }

    /// The tokens that were read from a text, without the separators
    pub(crate) fn remove(&self, mut tokens: HubTokenSequence, text: &str) -> HubTokenSequence {
        if !self.is_needed || !text.contains(self.text()) {
            return tokens;
        }
        // What is kept moves to the front, which is never longer than what was read
        let mut kept = 0;
        let mut position = 0;
        while position < tokens.len() {
            if !self.is_separator(&tokens[position]) {
                tokens.swap(kept, position);
                kept += 1;
                position += 1;
                continue;
            }
            let run = tokens[position..]
                .iter()
                .take_while(|token| self.is_separator(token));
            let mut count = run.count();
            position += count;
            let (output, after) = (&tokens[..kept], &tokens[position..]);
            let mut is_apart = false;
            if let (Some(first), Some(second)) = (output.last(), after.first()) {
                count -= usize::from(
                    self.is_read_otherwise(output, second)
                        || self.is_read_with_foreign(first, after),
                );
                if self.can_be_apart(first, second) && count > 0 {
                    count -= 1;
                    is_apart = count == 0;
                }
            }
            if is_apart {
                tokens[kept] = HubToken::Alphabet(AlphabetToken::Unknown(UnknownText::from("")));
                kept += 1;
            }
            for _ in 0..count {
                tokens[kept] = self.separator();
                kept += 1;
            }
        }
        tokens.truncate(kept);
        tokens
    }
}

/// Where separators are written, in place of the tokens of the text that stand there
struct Place {
    instead_of: Range<usize>,
    separators: usize,
}

fn is_empty(token: &HubToken) -> bool {
    token.as_unknown_string().is_some_and(str::is_empty)
}
