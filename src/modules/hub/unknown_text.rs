//! Text of a token that no schema names. It is nearly always one character, so that it is kept
//! in the token itself, without an allocation.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;

const INLINE: usize = 22;

#[derive(Clone)]
enum Text {
    Short { length: u8, bytes: [u8; INLINE] },
    Long(Box<str>),
}

/// Made from a `&str`, `String` or `char`, and used as a `&str`
#[derive(Clone)]
pub struct UnknownText(Text);

impl Deref for UnknownText {
    type Target = str;

    #[inline]
    fn deref(&self) -> &str {
        match &self.0 {
            // Always whole characters, as they come from a `str`
            Text::Short { length, bytes } => {
                std::str::from_utf8(&bytes[..*length as usize]).unwrap_or_default()
            }
            Text::Long(text) => text,
        }
    }
}

impl From<&str> for UnknownText {
    #[inline]
    fn from(text: &str) -> Self {
        if text.len() > INLINE {
            return Self(Text::Long(text.into()));
        }
        let mut bytes = [0; INLINE];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Self(Text::Short {
            length: text.len() as u8,
            bytes,
        })
    }
}

impl From<char> for UnknownText {
    #[inline]
    fn from(character: char) -> Self {
        let mut bytes = [0; INLINE];
        let length = character.encode_utf8(&mut bytes).len() as u8;
        Self(Text::Short { length, bytes })
    }
}

impl From<String> for UnknownText {
    fn from(text: String) -> Self {
        text.as_str().into()
    }
}

impl PartialEq for UnknownText {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
impl Eq for UnknownText {}
impl Hash for UnknownText {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (**self).hash(state)
    }
}
impl fmt::Debug for UnknownText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}
impl fmt::Display for UnknownText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&**self, f)
    }
}
impl Serialize for UnknownText {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self)
    }
}
impl<'de> Deserialize<'de> for UnknownText {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from)
    }
}
impl PartialEq<str> for UnknownText {
    fn eq(&self, other: &str) -> bool {
        **self == *other
    }
}

#[cfg(test)]
mod tests {
    use super::UnknownText;

    #[test]
    fn keeps_text_of_any_length() {
        for text in [
            "",
            "é",
            "🙂",
            &"a".repeat(22),
            &"a".repeat(23),
            &"क".repeat(7),
            &"क".repeat(8),
        ] {
            assert_eq!(&*UnknownText::from(text), text);
            assert_eq!(UnknownText::from(text).clone(), UnknownText::from(text));
        }
        assert_eq!(UnknownText::from('🙂'), UnknownText::from("🙂"));
    }
}
