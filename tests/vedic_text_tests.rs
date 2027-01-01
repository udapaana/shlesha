//! Accents, hiatus and run-time schemas, as Vedic texts need them.

use shlesha::Shlesha;

fn convert(text: &str, from: &str, to: &str) -> String {
    Shlesha::new().transliterate(text, from, to).unwrap()
}

#[test]
fn vowel_after_inherent_a_stays_independent() {
    assert_eq!(convert("praugam", "slp1", "devanagari"), "प्रउगम्");
    for (roman, letter) in [
        ("A", "आ"),
        ("i", "इ"),
        ("I", "ई"),
        ("u", "उ"),
        ("U", "ऊ"),
        ("f", "ऋ"),
        ("e", "ए"),
        ("E", "ऐ"),
        ("o", "ओ"),
        ("O", "औ"),
        ("a", "अ"),
    ] {
        assert_eq!(
            convert(&format!("pra{roman}"), "slp1", "devanagari"),
            format!("प्र{letter}")
        );
    }
    // The same in another script, and unchanged where a consonant takes the vowel
    assert_eq!(convert("praugam", "slp1", "telugu"), "ప్రఉగమ్");
    assert_eq!(convert("pru pra ukTa", "slp1", "devanagari"), "प्रु प्र उक्थ");
}

#[test]
fn baraha_vedic_accents() {
    assert_eq!(
        convert("iqShE tvOqrjE tvA# rA$", "baraha", "devanagari"),
        "इ॒षे त्वो॒र्जे त्वा॑ रा᳚"
    );
    assert_eq!(
        convert("इ॒षे त्वा॑ रा᳚", "devanagari", "baraha"),
        "iqShE tvA# rA$"
    );
}

#[test]
fn baraha_r_and_ny_are_not_vocalic_r_and_palatal_n() {
    assert_eq!(
        convert("rudra rUpa anya kRuShNa mA&Ga", "baraha", "devanagari"),
        "रुद्र रूप अन्य कृष्ण माऽघ"
    );
}

#[test]
fn accents_joined_with_their_vowel_are_read() {
    assert_eq!(
        convert("agním ā́ aí", "iast", "devanagari"),
        convert("agni\u{301}m ā\u{301} ai\u{301}", "iast", "devanagari")
    );
    assert_eq!(convert("agním", "iast", "devanagari"), "अग्नि॑म्");
    assert_eq!(convert("\u{155}\u{325}k", "iso15919", "devanagari"), "ऋ॑क्");
    // ś is a letter, not an accented s
    assert_eq!(convert("śiva", "iast", "devanagari"), "शिव");
}

#[test]
fn accents_that_a_scheme_does_not_list_stay_with_their_vowel() {
    for scheme in ["baraha", "itrans", "slp1", "velthuis", "wx"] {
        assert_eq!(
            convert("k\u{e9} \u{e1}", scheme, "devanagari"),
            "क्\u{e9} \u{e1}"
        );
        assert_eq!(convert("\u{e9}", scheme, "iast"), "\u{e9}");
    }
    // ISO 15919 lists the acute, not the grave
    assert_eq!(
        convert("\u{e1} \u{e0}", "iso15919", "devanagari"),
        "अ॑ \u{e0}"
    );
}

#[test]
fn runtime_schema_takes_alternate_spellings_and_vedic_marks() {
    let schema = r##"
metadata:
  name: "mine"
  script_type: "roman"
  has_implicit_a: false
target: "alphabet_tokens"
mappings:
  vowels:
    VowelA: "a"
    VowelI: "i"
    VowelEe: ["E", "e"]
  consonants:
    ConsonantG: "g"
    ConsonantNn: ["n", ".n"]
  vedic:
    MarkLineBelow: "q"
    MarkVerticalLineAbove: "#"
"##;
    let mut shlesha = Shlesha::new();
    shlesha.load_schema_from_string(schema, "mine").unwrap();
    assert_eq!(
        shlesha
            .transliterate("aqgni# E e a.n", "mine", "devanagari")
            .unwrap(),
        "अ॒ग्नि॑ ए ए अन्"
    );
}
