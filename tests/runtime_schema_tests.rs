//! Schemas loaded at run time: they convert like the built-in ones, and each keeps to its own
//! spellings when it is replaced or removed.

use shlesha::Shlesha;

fn schema(name: &str, k: &str) -> String {
    format!(
        "metadata:\n  name: \"{name}\"\n  script_type: \"roman\"\n  has_implicit_a: false\n  \
         aliases: [\"{name}_alias\"]\n\
         target: \"alphabet_tokens\"\nmappings:\n  vowels:\n    VowelA: \"a\"\n    \
         VowelAi: \"ai\"\n  consonants:\n    ConsonantK: \"{k}\"\n    ConsonantKh: [\"{k}h\", \"K\"]\n"
    )
}

#[test]
fn a_schema_loaded_at_run_time_converts_like_the_built_in_one() {
    let text = "Darmakzetre kurukzetre samavetA yuyutsavaH . praugam agni/m x [VowelA";
    for scheme in ["slp1", "iast", "itrans", "devanagari", "telugu"] {
        let yaml = std::fs::read_to_string(format!("schemas/{scheme}.yaml")).unwrap();
        let name = format!("name: \"{scheme}\"");
        let yaml = yaml
            .replace(&name, "name: \"mine\"")
            .replace("name: devanagari", "name: mine")
            .replace("aliases:\n    - deva", "aliases:\n    - mine_too");
        let mut shlesha = Shlesha::new();
        shlesha.load_schema_from_string(&yaml, "mine").unwrap();

        let source = shlesha.transliterate(text, "slp1", scheme).unwrap();
        for target in ["bengali", "wx"] {
            assert_eq!(
                shlesha.transliterate(&source, "mine", target).unwrap(),
                shlesha.transliterate(&source, scheme, target).unwrap(),
                "{scheme} to {target}"
            );
        }
    }
}

#[test]
fn a_replaced_or_removed_schema_is_not_used_again() {
    let mut shlesha = Shlesha::new();
    let convert = |shlesha: &Shlesha, text: &str, from: &str| {
        shlesha
            .transliterate(text, from, "devanagari")
            .map_err(|error| error.to_string())
    };

    shlesha
        .load_schema_from_string(&schema("mine", "k"), "mine")
        .unwrap();
    shlesha
        .load_schema_from_string(&schema("other", "c"), "other")
        .unwrap();
    assert_eq!(convert(&shlesha, "kakhaiKa", "mine").unwrap(), "कखैख");
    assert_eq!(convert(&shlesha, "ka", "mine_alias").unwrap(), "क");
    assert_eq!(convert(&shlesha, "cakha", "other").unwrap(), "कkhअ");

    shlesha
        .load_schema_from_string(&schema("mine", "q"), "mine")
        .unwrap();
    assert_eq!(convert(&shlesha, "qaka", "mine").unwrap(), "कkअ");
    assert_eq!(convert(&shlesha, "qa", "mine_alias").unwrap(), "क");

    assert!(shlesha.remove_schema("mine"));
    assert!(convert(&shlesha, "qa", "mine").is_err());
    assert_eq!(convert(&shlesha, "ca", "other").unwrap(), "क");
    shlesha.clear_runtime_schemas();
    assert!(convert(&shlesha, "ca", "other").is_err());
}

#[test]
fn a_built_schema_converts() {
    let mut shlesha = Shlesha::new();
    let built = shlesha
        .create_schema("built")
        .script_type("roman")
        .target("alphabet_tokens")
        .add_vowel_mapping("VowelA", &["a"])
        .add_consonant_mapping("ConsonantK", &["k"])
        .build();
    shlesha.add_runtime_schema(built).unwrap();
    assert_eq!(
        shlesha.transliterate("kak", "built", "devanagari").unwrap(),
        "कक्"
    );
}
