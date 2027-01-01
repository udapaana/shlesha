//! Gurmukhi, Malayalam, Odia, Sinhala and Harvard-Kyoto were listed but could not be converted
//! until 0.6.1.

use shlesha::Shlesha;

fn check(cases: &[(&str, &str, &str, &str)]) {
    let shlesha = Shlesha::new();
    for (input, from, to, expected) in cases {
        assert_eq!(
            shlesha.transliterate(input, from, to).unwrap(),
            *expected,
            "{input} from {from} to {to}"
        );
    }
}

#[test]
fn words_convert_both_ways() {
    let shlesha = Shlesha::new();
    for (devanagari, script, word) in [
        ("धर्म", "malayalam", "ധര്മ"),
        ("कृष्णः", "malayalam", "കൃഷ്ണഃ"),
        ("धर्मक्षेत्रे", "odia", "ଧର୍ମକ୍ଷେତ୍ରେ"),
        ("ओड़िआ", "odia", "ଓଡ଼ିଆ"),
        ("बुद्धं सरणं", "sinhala", "බුද්ධං සරණං"),
        ("धर्मक्षेत्रे", "sinhala", "ධර්මක්ෂේත්රේ"),
        ("लड़का", "gurmukhi", "ਲੜਕਾ"),
        ("शांत", "gurmukhi", "ਸ਼ਾਂਤ"),
        ("धर्मक्षेत्रे कृष्णः १२", "harvard_kyoto", "dharmakSetre kRSNaH 12"),
    ] {
        // ड़ is one token when written as one character, as in the letters with a nukta of ISO
        let devanagari = devanagari.replace("ड\u{93c}", "\u{95c}");
        check(&[
            (&devanagari, "devanagari", script, word),
            (word, script, "devanagari", &devanagari),
        ]);
    }
}

#[test]
fn letters_with_several_forms_are_read() {
    check(&[
        (
            "അവൻ കാൽ അവൾ ധർമ്മം",
            "malayalam",
            "iso15919",
            "avan kāl avaḻ dharmmaṁ",
        ),
        ("സൌ സൗ", "malayalam", "iast", "sau sau"),
        ("ਪੰਜਾਬੀ", "gurmukhi", "iso15919", "paṁjābī"),
        ("\u{a36} \u{a38}\u{a3c}", "gurmukhi", "iast", "śa śa"),
        ("\u{b5c} \u{b21}\u{b3c}", "odia", "iso15919", "ṛa ṛa"),
        ("ශ්\u{200d}රී ඥාන ෧1", "sinhala", "iast", "śrī jñāna 11"),
    ]);
}

#[test]
fn iso_15919_has_the_letters_with_a_nukta() {
    check(&[
        (
            "zamīn paṛhā samaẏa",
            "iso15919",
            "devanagari",
            "\u{95b}मीन् प\u{95d}ा सम\u{95f}",
        ),
        ("ल\u{95c}का", "devanagari", "iso15919", "laṛakā"),
    ]);
}

#[test]
fn digits_survive_from_indic_to_roman() {
    for to in [
        "iast",
        "iso15919",
        "slp1",
        "itrans",
        "harvard_kyoto",
        "velthuis",
        "wx",
    ] {
        check(&[("अ १२०", "devanagari", to, "a 120")]);
    }
    check(&[("అ ౧౨", "telugu", "iast", "a 12")]);
}

#[test]
fn short_names_work_as_source_and_target() {
    for alias in [
        "deva", "bn", "gu", "pa", "kn", "ml", "or", "od", "si", "ta", "te", "iso", "hk",
    ] {
        let shlesha = Shlesha::new();
        let word = shlesha.transliterate("नमः", "devanagari", alias).unwrap();
        check(&[(&word, alias, "devanagari", "नमः")]);
    }
}
