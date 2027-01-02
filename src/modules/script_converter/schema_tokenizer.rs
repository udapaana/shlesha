//! Converter for schemas loaded at run time: the counterpart of the generated converters.

use super::separators::Separators;
use super::spellings::Spellings;
use super::BracketedNames;
use crate::modules::hub::{
    AbugidaToken, AlphabetToken, HubFormat, HubToken, HubTokenSequence, UnknownText,
};
use crate::modules::registry::Schema;
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

pub(crate) struct SchemaTokenizer {
    is_alphabet: bool,
    spellings: Spellings,
    texts: Vec<String>,
    /// The token of each spelling
    tokens: Vec<HubToken>,
    /// The preferred spelling of each token
    written: FxHashMap<HubToken, String>,
    separators: OnceLock<Separators>,
}

impl SchemaTokenizer {
    pub(crate) fn new(schema: &Schema) -> Self {
        let is_alphabet = schema.metadata.script_type == "roman"
            || schema.target == "alphabet_tokens"
            || schema.target == "iso15919";

        // Spelling to token name. The preferred spellings come last, to win over alternates.
        let mut names: FxHashMap<&str, &str> = FxHashMap::default();
        for (spelling, token_name) in &schema.alternates {
            names.insert(spelling, token_name);
        }
        for (token_name, spelling) in &schema.mappings {
            names.insert(spelling, token_name);
        }
        names.remove("");

        let (spellings, tokens): (Vec<&str>, Vec<HubToken>) = names
            .into_iter()
            .map(|(spelling, name)| (spelling, token(name, spelling, is_alphabet)))
            .unzip();
        let texts = spellings.iter().map(|text| text.to_string()).collect();
        let spellings = Spellings::new(spellings);
        let written = (schema.mappings.iter().chain(&schema.output_only))
            .filter_map(|(name, spelling)| Some((named(name, is_alphabet)?, spelling.clone())))
            .collect();

        Self {
            is_alphabet,
            spellings,
            texts,
            tokens,
            written,
            separators: OnceLock::new(),
        }
    }

    pub(crate) fn is_alphabet(&self) -> bool {
        self.is_alphabet
    }

    /// Whether the schema has this spelling
    pub(crate) fn lists(&self, spelling: &str) -> bool {
        let found = self.spellings.longest_at_start(spelling);
        found.is_some_and(|(_, length)| length == spelling.len())
    }

    fn separators(&self) -> &Separators {
        self.separators.get_or_init(|| {
            Separators::new(
                self.is_alphabet,
                |token| self.written.get(token).cloned(),
                &self.texts.iter().map(String::as_str).collect::<Vec<_>>(),
                |text| {
                    let found = self.spellings.longest_at_start(text);
                    found.map(|(_, length)| length)
                },
            )
        })
    }

    pub(crate) fn tokenize(&self, input: &str) -> HubFormat {
        let tokens = self.separators().remove(self.read(input), input);
        if self.is_alphabet {
            HubFormat::AlphabetTokens(tokens)
        } else {
            HubFormat::AbugidaTokens(tokens)
        }
    }

    fn read(&self, input: &str) -> HubTokenSequence {
        let mut tokens = Vec::with_capacity(input.len() / if self.is_alphabet { 1 } else { 3 } + 1);
        let mut brackets = BracketedNames::new(input);
        let mut rest = input;
        while let Some(character) = rest.chars().next() {
            // The name of a token, as `write` leaves it
            if character == '[' {
                if let Some(name) = brackets.name_at(input.len() - rest.len()) {
                    if let Some(token) = named(name, self.is_alphabet) {
                        tokens.push(token);
                        rest = &rest[name.len() + 2..];
                        continue;
                    }
                }
            }
            let length = if let Some((index, length)) = self.spellings.longest_at_start(rest) {
                tokens.push(self.tokens[index].clone());
                length
            } else {
                tokens.push(unknown(character.into(), self.is_alphabet));
                character.len_utf8()
            };
            rest = &rest[length..];
        }
        tokens
    }

    /// A token that the schema does not list is written as its name in brackets
    pub(crate) fn write(&self, tokens: &HubTokenSequence) -> String {
        let mut output = String::with_capacity(tokens.len() * if self.is_alphabet { 2 } else { 3 });
        self.separators()
            .write(tokens, &mut output, |tokens, output| {
                self.push(tokens, output)
            });
        output
    }

    fn push(&self, tokens: &[HubToken], output: &mut String) {
        for token in tokens {
            match (self.written.get(token), token) {
                (Some(spelling), _) => output.push_str(spelling),
                (
                    None,
                    HubToken::Alphabet(AlphabetToken::Unknown(text))
                    | HubToken::Abugida(AbugidaToken::Unknown(text)),
                ) => output.push_str(text),
                (None, HubToken::Alphabet(token)) => output.push_str(&format!("[{token}]")),
                (None, HubToken::Abugida(token)) => output.push_str(&format!("[{token}]")),
            }
        }
    }
}

fn unknown(text: UnknownText, is_alphabet: bool) -> HubToken {
    if is_alphabet {
        HubToken::Alphabet(AlphabetToken::Unknown(text))
    } else {
        HubToken::Abugida(AbugidaToken::Unknown(text))
    }
}

fn named(name: &str, is_alphabet: bool) -> Option<HubToken> {
    if is_alphabet {
        name.parse().ok().map(HubToken::Alphabet)
    } else {
        name.parse().ok().map(HubToken::Abugida)
    }
}

/// The token of that name, or where there is none, the spelling as foreign text
fn token(name: &str, spelling: &str, is_alphabet: bool) -> HubToken {
    named(name, is_alphabet).unwrap_or_else(|| unknown(spelling.into(), is_alphabet))
}
