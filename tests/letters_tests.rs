//! Each half of a conversion on its own: a script to tokens, and tokens to a script.
//!
//! A round trip passes when a letter is wrong both ways, so the letters are compared with
//! `letters.tsv`. It does not come from the schemas: the letters of Indic scripts are those of the
//! names in Unicode, and those of Roman schemes are from their published tables.
//!
//! In a cell, the first spelling is the one written and all are read. `-` is a token that the script
//! has no letter for.

use shlesha::modules::hub::{Hub, HubFormat, HubToken, HubTokenSequence, HubTrait};
use shlesha::modules::registry::SchemaFile;
use shlesha::modules::script_converter::ScriptConverterRegistry;
use std::collections::BTreeSet;

struct Letter {
    name: &'static str,
    token: HubToken,
    written: &'static str,
    read: Vec<&'static str>,
}

struct Script {
    name: &'static str,
    is_alphabet: bool,
    letters: Vec<Letter>,
    missing: Vec<&'static str>,
}

fn token(name: &str, is_alphabet: bool) -> Option<HubToken> {
    if is_alphabet {
        name.parse().ok().map(HubToken::Alphabet)
    } else {
        name.parse().ok().map(HubToken::Abugida)
    }
}

fn scripts() -> Vec<Script> {
    let converters = ScriptConverterRegistry::default();
    let mut lines = include_str!("letters.tsv").lines();
    let mut scripts: Vec<Script> = lines
        .next()
        .unwrap()
        .split('\t')
        .skip(1)
        .map(|name| Script {
            name,
            is_alphabet: matches!(
                converters.to_hub(name, ""),
                Ok(HubFormat::AlphabetTokens(_))
            ),
            letters: Vec::new(),
            missing: Vec::new(),
        })
        .collect();
    for line in lines {
        let mut cells = line.split('\t');
        let name = cells.next().unwrap();
        for (script, cell) in scripts.iter_mut().zip(cells) {
            if cell == "-" {
                script.missing.push(name);
                continue;
            }
            let spellings: Vec<&str> = cell.split(' ').collect();
            script.letters.push(Letter {
                name,
                token: token(name, script.is_alphabet)
                    .unwrap_or_else(|| panic!("{}: no token {name}", script.name)),
                written: spellings[0],
                read: spellings,
            });
        }
    }
    scripts
}

fn read(converters: &ScriptConverterRegistry, script: &Script, text: &str) -> HubTokenSequence {
    match converters.to_hub(script.name, text).unwrap() {
        HubFormat::AlphabetTokens(tokens) if script.is_alphabet => tokens,
        HubFormat::AbugidaTokens(tokens) if !script.is_alphabet => tokens,
        other => panic!("{}: {other:?}", script.name),
    }
}

fn write(converters: &ScriptConverterRegistry, script: &Script, tokens: &[HubToken]) -> String {
    let tokens = tokens.to_vec();
    let tokens = if script.is_alphabet {
        HubFormat::AlphabetTokens(tokens)
    } else {
        HubFormat::AbugidaTokens(tokens)
    };
    converters.from_hub(script.name, &tokens).unwrap()
}

fn report(wrong: &[String]) {
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_table_has_every_script_and_every_letter() {
    let scripts = scripts();
    let mut wrong = Vec::new();
    for entry in std::fs::read_dir("schemas").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "yaml") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        if matches!(name, "abugida_tokens" | "alphabet_tokens") {
            continue;
        }
        let Some(script) = scripts.iter().find(|script| script.name == name) else {
            wrong.push(format!("{name}: no column"));
            continue;
        };
        let yaml = std::fs::read_to_string(&path).unwrap();
        let schema: SchemaFile = serde_yaml::from_str(&yaml).unwrap();
        let schema = shlesha::modules::registry::Schema::from_schema_file(schema).unwrap();
        let listed: BTreeSet<(&str, &str)> = (schema.mappings.iter())
            .map(|(token, spelling)| (token.as_str(), spelling.as_str()))
            .chain(
                schema
                    .alternates
                    .iter()
                    .map(|(spelling, token)| (token.as_str(), spelling.as_str())),
            )
            .collect();
        let expected = (script.letters.iter())
            .flat_map(|letter| letter.read.iter().map(|spelling| (letter.name, *spelling)))
            .collect();
        for (token, spelling) in listed.symmetric_difference(&expected) {
            wrong.push(format!(
                "{name}: {token} {spelling} is in the schema or the table only"
            ));
        }
    }
    report(&wrong);
}

#[test]
fn every_letter_is_read_as_its_token() {
    let converters = ScriptConverterRegistry::default();
    let mut wrong = Vec::new();
    for script in scripts() {
        for letter in &script.letters {
            for spelling in &letter.read {
                let tokens = read(&converters, &script, spelling);
                if tokens != [letter.token.clone()] {
                    wrong.push(format!(
                        "{} {spelling}: {tokens:?}, not {}",
                        script.name, letter.name
                    ));
                }
            }
        }
        for name in &script.missing {
            if let Some(token) = token(name, script.is_alphabet) {
                let tokens = read(&converters, &script, &format!("[{name}]"));
                if tokens != [token] {
                    wrong.push(format!("{} [{name}]: {tokens:?}", script.name));
                }
            }
        }
    }
    report(&wrong);
}

#[test]
fn every_token_is_written_as_its_letter() {
    let converters = ScriptConverterRegistry::default();
    let mut wrong = Vec::new();
    for script in scripts() {
        let mut check = |name: &str, token: HubToken, expected: &str| {
            let written = write(&converters, &script, &[token]);
            if written != expected {
                wrong.push(format!("{} {name}: {written}, not {expected}", script.name));
            }
        };
        for letter in &script.letters {
            check(letter.name, letter.token.clone(), letter.written);
        }
        for name in &script.missing {
            // Roman schemes have no tokens for vowel signs and virama
            if let Some(token) = token(name, script.is_alphabet) {
                check(name, token, &format!("[{name}]"));
            }
        }
    }
    report(&wrong);
}

/// Whether the two never stand in this order, in any script
fn is_no_sequence(script: &Script, first: &Letter, second: &Letter) -> bool {
    // A vowel sign or virama stands after a consonant, and a nukta is part of the letter before it
    !script.is_alphabet
        && ((second.name.starts_with("VowelSign") || second.name == "MarkVirama")
            && !first.token.is_consonant()
            || second.name == "MarkNukta"
            // Thai writes some signs before their consonant; script_letters_tests.rs has these
            || script.name == "thai"
                && (first.name.starts_with("VowelSign") || second.name.starts_with("VowelSign")))
}

const SUPERSCRIPTS: [char; 3] = ['²', '³', '⁴'];

/// The signs that tell sounds apart stand at the end of the syllable: க³ and ீ are கீ³, த³ and ஂ
/// are தஂ³, and ருʼ and ஂ are ருஂʼ. But in க்³ருʼ the sign of க³ stands before ர, another letter.
fn joined(script: &Script, first: &Letter, second: &Letter) -> String {
    let is_sign = second.name.starts_with("VowelSign") || second.name == "MarkVirama";
    // The visarga of Tamil is a letter
    let combines = second.name.starts_with("Mark")
        && !matches!(
            second.name,
            "MarkAvagraha"
                | "MarkCandrabinduVirama"
                | "MarkDoubleCandrabinduVirama"
                | "MarkJihvamuliya"
                | "MarkUpadhmaniya"
                | "MarkSiddham"
                | "MarkSiddhamEnd"
                | "MarkHeadstroke" | "MarkGap"
                | "MarkPluta"
                | "MarkRigPushpika"
                | "MarkSamaAryamana"
                | "MarkSamaVairaja"
        )
        && (script.name, second.name) != ("tamil", "MarkVisarga")
        // Of two nasals, it must show which one has the sign
        && !(first.name == "MarkCandrabindu" && second.token.is_yogavaha());
    let of_letter =
        first.token.is_consonant() || first.token.is_vowel() || first.token.is_vowel_sign();
    let of_mark = first.name == "MarkCandrabindu" || first.token.is_vedic_accent();
    let bare = first
        .written
        .trim_end_matches(|sign| sign == 'ʼ' || SUPERSCRIPTS.contains(&sign));
    let signs = &first.written[bare.len()..];
    if signs.is_empty() || !(is_sign || combines) || !(of_letter || of_mark) {
        return format!("{}{}", first.written, second.written);
    }
    let end = if is_sign {
        second.written.chars().next().unwrap().len_utf8()
    } else {
        second.written.trim_end_matches('ʼ').len()
    };
    let (mark, rest) = second.written.split_at(end);
    format!("{bare}{mark}{signs}{rest}")
}

#[test]
fn no_two_tokens_are_written_alike() {
    let mut wrong = Vec::new();
    for script in scripts() {
        for (index, first) in script.letters.iter().enumerate() {
            for second in &script.letters[index + 1..] {
                if first.written == second.written {
                    let (script, text) = (script.name, first.written);
                    wrong.push(format!(
                        "{script} {text}: {} and {}",
                        first.name, second.name
                    ));
                }
            }
        }
    }
    report(&wrong);
}

#[test]
fn letters_next_to_each_other_keep_apart() {
    let converters = ScriptConverterRegistry::default();
    let mut wrong = Vec::new();
    for script in scripts() {
        let separator = if script.is_alphabet { ":" } else { "\u{200C}" };
        for first in script.letters.iter() {
            for second in script.letters.iter() {
                if is_no_sequence(&script, first, second) {
                    continue;
                }
                let mut pair = vec![first.token.clone(), second.token.clone()];
                let mut text = joined(&script, first, second);
                if !script.is_alphabet && first.name.starts_with("VowelSign") {
                    let consonant = (script.letters.iter())
                        .find(|letter| letter.name == "ConsonantT")
                        .unwrap();
                    pair.insert(0, consonant.token.clone());
                    text.insert_str(0, consonant.written);
                }
                // Only letters that would be read as others are kept apart
                let apart = format!("{}{separator}{}", first.written, second.written);
                let written = write(&converters, &script, &pair);
                if written == apart && read(&converters, &script, &text) != pair {
                    text = apart;
                }
                if read(&converters, &script, &text) != pair {
                    wrong.push(format!(
                        "{} {text}: {} {} read",
                        script.name, first.name, second.name
                    ));
                }
                if written != text {
                    wrong.push(format!(
                        "{} {text}: {} {} written {written}",
                        script.name, first.name, second.name
                    ));
                }
            }
        }
    }
    report(&wrong);
}

/// Between the halves, the tokens of Indic scripts become those of Roman schemes and back
#[test]
fn tokens_of_indic_scripts_and_roman_schemes_correspond() {
    let hub = Hub::new();
    let names: Vec<&str> = (include_str!("letters.tsv").lines().skip(1))
        .map(|line| line.split('\t').next().unwrap())
        .collect();
    let indic = |names: &[&str]| -> HubTokenSequence {
        names
            .iter()
            .map(|name| token(name, false).unwrap())
            .collect()
    };
    let roman = |names: &[&str]| -> HubTokenSequence {
        names
            .iter()
            .map(|name| token(name, true).unwrap())
            .collect()
    };
    let mut wrong = Vec::new();
    let mut check = |indic_names: &[&str], roman_names: &[&str]| {
        let (indic, roman) = (indic(indic_names), roman(roman_names));
        if hub.abugida_to_alphabet_tokens(&indic).unwrap() != roman {
            wrong.push(format!("{indic_names:?} to Roman"));
        }
        if hub.alphabet_to_abugida_tokens(&roman).unwrap() != indic {
            wrong.push(format!("{roman_names:?} to Indic"));
        }
    };

    let in_both = |name: &&str| token(name, true).is_some() && token(name, false).is_some();
    let of = |kind: &'static str| {
        names
            .iter()
            .copied()
            .filter(in_both)
            .filter(move |name| name.starts_with(kind))
    };
    assert_eq!((of("Vowel").count(), of("Consonant").count()), (16, 42));
    for vowel in of("Vowel") {
        check(&[vowel], &[vowel]);
    }
    for consonant in of("Consonant") {
        check(&[consonant], &[consonant, "VowelA"]);
        check(&[consonant, "MarkVirama"], &[consonant]);
        for vowel in of("Vowel").filter(|vowel| *vowel != "VowelA") {
            let sign = vowel.replace("Vowel", "VowelSign");
            check(&[consonant, &sign], &[consonant, vowel]);
            // Two vowels: क + ई is not की
            check(&[consonant, vowel], &[consonant, "VowelA", vowel]);
        }
        for second in of("Consonant") {
            check(
                &[consonant, "MarkVirama", second],
                &[consonant, second, "VowelA"],
            );
            check(
                &[consonant, second],
                &[consonant, "VowelA", second, "VowelA"],
            );
        }
        for mark in of("Mark").chain(of("Digit")) {
            check(&[consonant, mark], &[consonant, "VowelA", mark]);
        }
    }
    report(&wrong);
}

/// Letters that keep apart in pairs could still be read as another in threes
#[test]
fn three_letters_come_back_from_roman_schemes() {
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let schemes: Vec<_> = (scripts().into_iter())
            .filter(|script| script.is_alphabet)
            .map(|script| scope.spawn(move || three_letters(&script)))
            .collect();
        (schemes.into_iter())
            .flat_map(|scheme| scheme.join().unwrap())
            .collect()
    });
    report(&wrong);
}

fn three_letters(script: &Script) -> Vec<String> {
    let converters = ScriptConverterRegistry::default();
    let tokens: Vec<&HubToken> = (script.letters.iter())
        .filter(|letter| !letter.name.starts_with("Digit") || letter.name == "Digit1")
        .map(|letter| &letter.token)
        .collect();
    let mut wrong = Vec::new();
    for first in &tokens {
        for second in &tokens {
            for third in &tokens {
                let three = [*first, *second, *third].map(HubToken::clone);
                let text = write(&converters, script, &three);
                if read(&converters, script, &text) != three {
                    wrong.push(format!("{} {text}: {three:?}", script.name));
                }
            }
        }
    }
    wrong
}
