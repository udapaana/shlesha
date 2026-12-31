//! Tokenizer for schemas loaded at run time: the counterpart of the generated converters.

use super::spellings::Spellings;
use crate::modules::hub::{AbugidaToken, AlphabetToken, HubFormat, HubToken, UnknownText};
use crate::modules::registry::Schema;
use rustc_hash::FxHashMap;

pub(crate) struct SchemaTokenizer {
    is_alphabet: bool,
    spellings: Spellings,
    /// The token of each spelling
    tokens: Vec<HubToken>,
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
        let spellings = Spellings::new(spellings);

        Self {
            is_alphabet,
            spellings,
            tokens,
        }
    }

    pub(crate) fn tokenize(&self, input: &str) -> HubFormat {
        let mut tokens = Vec::with_capacity(input.len() / if self.is_alphabet { 1 } else { 3 } + 1);
        let mut rest = input;
        while let Some(character) = rest.chars().next() {
            let length = if let Some((index, length)) = self.spellings.longest_at_start(rest) {
                tokens.push(self.tokens[index].clone());
                length
            } else {
                tokens.push(unknown(character.into(), self.is_alphabet));
                character.len_utf8()
            };
            rest = &rest[length..];
        }

        if self.is_alphabet {
            HubFormat::AlphabetTokens(tokens)
        } else {
            HubFormat::AbugidaTokens(tokens)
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

/// The token of that name, or where there is none, the spelling as foreign text
fn token(name: &str, spelling: &str, is_alphabet: bool) -> HubToken {
    let token = if is_alphabet {
        name.parse().map(HubToken::Alphabet)
    } else {
        name.parse().map(HubToken::Abugida)
    };
    token.unwrap_or_else(|_| unknown(spelling.into(), is_alphabet))
}
