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

/// The built-in schema under another name, without its aliases
fn copy_of_built_in(script: &str) -> String {
    let yaml = std::fs::read_to_string(format!("schemas/{script}.yaml")).unwrap();
    let mut schema: serde_yaml::Value = serde_yaml::from_str(&yaml).unwrap();
    schema["metadata"]["name"] = "mine".into();
    schema["metadata"]["aliases"] = serde_yaml::Value::Sequence(vec![]);
    serde_yaml::to_string(&schema).unwrap()
}

#[test]
fn a_schema_loaded_at_run_time_converts_like_the_built_in_one() {
    let text = "Darmakzetre kurukzetre samavetA yuyutsavaH . praugam a\\gnim ka~ 'pi 123 \
                x [VowelA [OmSymbol] kfzRa F xxpta la\u{301}";
    let mut compared = 0;
    for entry in std::fs::read_dir("schemas").unwrap() {
        let path = entry.unwrap().path();
        let script = path.file_stem().unwrap().to_str().unwrap();
        // These three have letters that take more than a schema
        if path.extension().is_none_or(|extension| extension != "yaml")
            || [
                "thai",
                "sinhala",
                "malayalam",
                "abugida_tokens",
                "alphabet_tokens",
            ]
            .contains(&script)
        {
            continue;
        }
        let mut shlesha = Shlesha::new();
        let yaml = copy_of_built_in(script);
        shlesha.load_schema_from_string(&yaml, "mine").unwrap();
        let written = shlesha.transliterate(text, "slp1", script).unwrap();
        for other in ["bengali", "wx", "devanagari", "iast"] {
            if other == script {
                continue;
            }
            let source = shlesha.transliterate(text, "slp1", other).unwrap();
            for (input, from, to) in [(&source, other, "mine"), (&written, "mine", other)] {
                let built_in = |name| if name == "mine" { script } else { name };
                let expected = shlesha
                    .transliterate(input, built_in(from), built_in(to))
                    .unwrap();
                assert_eq!(
                    shlesha.transliterate(input, from, to).unwrap(),
                    expected,
                    "{script}: {from} to {to}"
                );
                let with_metadata = shlesha.transliterate_with_metadata(input, from, to);
                assert_eq!(with_metadata.unwrap().output, expected);
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 28 * 8 - 4 * 2);
}

#[test]
fn a_schema_loaded_at_run_time_is_a_target() {
    let mut shlesha = Shlesha::new();
    shlesha
        .load_schema_from_string(&schema("mine", "q"), "mine")
        .unwrap();
    shlesha
        .load_schema_from_string(&schema("other", "c"), "other")
        .unwrap();
    for (text, from, to, expected) in [
        ("कखै", "devanagari", "mine", "qaqhai"),
        ("कखै", "devanagari", "mine_alias", "qaqhai"),
        ("kakhai", "iast", "mine", "qaqhai"),
        ("qaKai", "mine", "other", "cachai"),
        // No letter for it
        ("गः x", "devanagari", "mine", "[ConsonantG]a[MarkVisarga] x"),
        ("[ConsonantG]a[MarkVisarga] x", "mine", "devanagari", "गः x"),
    ] {
        let converted = shlesha.transliterate(text, from, to).unwrap();
        assert_eq!(converted, expected, "{text} from {from} to {to}");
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
        .add_consonant_mapping("ConsonantK", &["k", "q"])
        .build();
    shlesha.add_runtime_schema(built).unwrap();
    let convert = |text, from, to| shlesha.transliterate(text, from, to).unwrap();
    assert_eq!(convert("kaq", "built", "devanagari"), "कक्");
    assert_eq!(convert("कक्", "devanagari", "built"), "kak");
}

/// The folder a program runs in has no say in how it converts
#[test]
fn schemas_in_the_current_folder_are_not_loaded() {
    let shlesha = Shlesha::new();
    assert!(std::path::Path::new("schemas/devanagari.yaml").exists());
    assert_eq!(
        shlesha.get_schema_info("devanagari").unwrap().mapping_count,
        0
    );
}
