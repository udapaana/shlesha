//! Snapshot of the output for every pair of scripts, so that no change of a schema, a template
//! or the converters alters a conversion unnoticed.
//!
//! `tests/golden/<source>.txt` holds, for each input, the output in every script. When a change
//! of output is intended, rewrite the files and review their diff:
//!
//! ```sh
//! UPDATE_GOLDEN=1 cargo test --test golden_tests
//! ```

use shlesha::Shlesha;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Letters, signs, clusters, hiatus, Vedic accents, nuktas and digits
const DEVANAGARI: &str = "अ आ इ ई उ ऊ ऋ ॠ ऌ ॡ ए ऐ ओ औ अं अः अँ ऽ । ॥ \
    क ख ग घ ङ च छ ज झ ञ ट ठ ड ढ ण त थ द ध न प फ ब भ म य र ल व ळ श ष स ह \
    का कि की कु कू कृ कॄ कॢ के कै को कौ क् क्ष ज्ञ श्री प्रउगम् धर्मक्षेत्रे \
    अ॒ग्निमी॑ळे पु॒रोहि॑तं रा᳚ क़ ख़ ग़ ज़ ड़ ढ़ फ़ ० १ २ ३ ४ ५ ६ ७ ८ ९ ॐ";

/// Text foreign to some or all of the scripts, and the `[TokenName]` notation
const EDGE_CASES: &[&str] = &[
    "",
    "k",
    "kSh jJ ~N ^ RRi lR praugam",
    "a~q#$&~M",
    "é á agním ŕ̥ ā́",
    "Hello, World! [ok]",
    "привет 漢字 🙏",
    "\u{200d}\u{200c}",
    "ऄ ॲ ॸ",
    "[",
    "[[VowelA]",
    "[VowelA]x[MarkVirama",
    "[ab]cd]",
    "[Unknown(x y)]z",
    "[Unknown([VowelA]",
];

/// Schemas for which the build makes no converter: those of the hub's own tokens, which are no
/// scripts
const WITHOUT_CONVERTER: &[&str] = &["abugida_tokens", "alphabet_tokens"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The built-in scripts with every spelling their schemas list, in the order of the schemas
fn scripts(shlesha: &Shlesha) -> Vec<(String, String)> {
    let scripts: Vec<(String, String)> = fs::read_dir(root().join("schemas"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "yaml")
        })
        .map(|path| {
            let name = path.file_stem().unwrap().to_str().unwrap().to_string();
            let schema: serde_yaml::Value =
                serde_yaml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let mut spellings = Vec::new();
            for (_, section) in schema["mappings"].as_mapping().unwrap() {
                for (_, spelling) in section.as_mapping().into_iter().flatten() {
                    match spelling {
                        serde_yaml::Value::Sequence(several) => {
                            spellings.extend(several.iter().filter_map(|one| one.as_str()))
                        }
                        one => spellings.extend(one.as_str()),
                    }
                }
            }
            (name, spellings.join(" "))
        })
        .collect();
    let (mut scripts, others): (Vec<_>, Vec<_>) = scripts
        .into_iter()
        .partition(|(name, _)| shlesha.supports_script(name));
    let mut others: Vec<_> = others.into_iter().map(|(name, _)| name).collect();
    others.sort();
    assert_eq!(
        others, WITHOUT_CONVERTER,
        "Update WITHOUT_CONVERTER and the snapshots"
    );
    scripts.sort();
    scripts
}

/// The output, or where a script has no letter for a part of the text, the output word by word
fn convert(shlesha: &Shlesha, text: &str, from: &str, to: &str) -> String {
    if let Ok(output) = shlesha.transliterate(text, from, to) {
        return format!("{output:?}");
    }
    let words = text.split(' ').map(|word| {
        shlesha
            .transliterate(word, from, to)
            .unwrap_or_else(|error| format!("<{error}>"))
    });
    format!("by word {:?}", words.collect::<Vec<_>>().join(" "))
}

fn snapshot(shlesha: &Shlesha, from: &str, spellings: &str, targets: &[&str]) -> String {
    let own_text = DEVANAGARI
        .split(' ')
        .filter_map(|word| shlesha.transliterate(word, "devanagari", from).ok())
        .collect::<Vec<_>>()
        .join(" ");
    let mut snapshot = String::new();
    for input in EDGE_CASES.iter().copied().chain([&*own_text, spellings]) {
        writeln!(snapshot, "< {input:?}").unwrap();
        for to in targets {
            writeln!(snapshot, "{to}: {}", convert(shlesha, input, from, to)).unwrap();
        }
        snapshot.push('\n');
    }
    snapshot
}

#[test]
fn output_matches_the_snapshot_for_every_pair_of_scripts() {
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    let shlesha = Shlesha::new();
    let scripts = scripts(&shlesha);
    let targets: Vec<&str> = scripts.iter().map(|(name, _)| name.as_str()).collect();
    let mut differences = String::new();

    for (from, spellings) in &scripts {
        let path: PathBuf = root().join("tests/golden").join(format!("{from}.txt"));
        let actual = snapshot(&shlesha, from, spellings, &targets);
        if update {
            fs::write(&path, actual).unwrap();
            continue;
        }

        let expected = fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if actual == expected {
            continue;
        }
        let (expected, actual): (Vec<_>, Vec<_>) =
            (expected.lines().collect(), actual.lines().collect());
        let line = (0..expected.len().max(actual.len()))
            .find(|&line| expected.get(line) != actual.get(line))
            .unwrap_or(0);
        writeln!(
            differences,
            "{from}.txt, line {}:\n  expected {}\n  actual   {}",
            line + 1,
            expected.get(line).unwrap_or(&"(nothing)"),
            actual.get(line).unwrap_or(&"(nothing)"),
        )
        .unwrap();
    }

    assert!(
        differences.is_empty(),
        "The output changed. If that is intended, run with UPDATE_GOLDEN=1 and review the diff.\n\
         First difference of each source script:\n{differences}"
    );
}

/// Text that a script does not know once took time quadratic in its length: many seconds for
/// what now takes milliseconds. The limit is far from both.
#[test]
fn unrecognized_text_takes_linear_time() {
    let shlesha = Shlesha::new();
    for (unit, from, to) in [
        ("The quick brown fox ", "devanagari", "iast"),
        ("привет мир ", "iast", "devanagari"),
        ("[", "devanagari", "iast"),
        ("[Unknown(", "iast", "devanagari"),
        // Accents, each of which looks for an anusvara after the last
        ("_", "itrans", "devanagari"),
        ("'", "itrans", "devanagari"),
        ("/", "slp1", "devanagari"),
        ("\u{301}\u{30d}", "iast", "devanagari"),
        ("\u{951}", "devanagari", "iast"),
    ] {
        for ending in ["", "]"] {
            let text = unit.repeat(200_000 / unit.chars().count()) + ending;
            let start = Instant::now();
            shlesha.transliterate(&text, from, to).unwrap();
            let taken = start.elapsed();
            assert!(
                taken < Duration::from_secs(3),
                "{unit:?} repeated, then {ending:?}, took {taken:?}"
            );
        }
    }
}
