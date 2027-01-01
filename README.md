# Shlesha

Transliteration for Sanskrit and Indic scripts: 22 Indic scripts and 9 romanization schemes, from
each to each. Every script is a YAML schema. The built-in ones are compiled into the library, and
you can load your own at run time. Written in Rust, with bindings for Python and WebAssembly and a
command line tool.

## Installation

```bash
pip install shlesha      # Python
npm install shlesha      # JavaScript (WebAssembly)
cargo add shlesha        # Rust
cargo install shlesha    # command line tool
```

## Usage

### Rust

```rust
use shlesha::Shlesha;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let shlesha = Shlesha::new();

    assert_eq!(shlesha.transliterate("धर्म", "devanagari", "gujarati")?, "ધર્મ");
    assert_eq!(shlesha.transliterate("Darmakzetra", "slp1", "iast")?, "dharmakṣetra");
    assert_eq!(shlesha.transliterate("dharmakSetra", "hk", "malayalam")?, "ധര്മക്ഷേത്ര");
    Ok(())
}
```

### Python

```python
import shlesha

print(shlesha.transliterate("धर्म", "devanagari", "iast"))  # dharma

# For many texts, keep one transliterator
transliterator = shlesha.PyShlesha()
print(transliterator.transliterate("ధర్మ", "telugu", "odia"))  # ଧର୍ମ
print(transliterator.list_supported_scripts())
```

### JavaScript

```javascript
import init, { WasmShlesha } from 'shlesha';

await init();
const transliterator = new WasmShlesha();
console.log(transliterator.transliterate("કર્મ", "gujarati", "devanagari")); // कर्म
console.log(transliterator.listSupportedScripts());
```

The package is built for browsers and bundlers. In Node.js, pass the bytes of
`shlesha_bg.wasm` to `init`: `await init({ module_or_path: bytes })`.

### Command line

```bash
shlesha transliterate --from slp1 --to devanagari "Darmakzetra"   # धर्मक्षेत्र
echo "dharma" | shlesha transliterate --from itrans --to tamil    # த⁴ர்ம
shlesha scripts                                                   # all names and aliases
```

## Supported scripts

Use the name or an alias, in lowercase.

| Indic script | Name | Aliases |
|---|---|---|
| Bengali | `bengali` | `bn` |
| Bhaiksuki | `bhaiksuki` | `bhai` |
| Devanagari | `devanagari` | `deva` |
| Dogra | `dogra` | `dogr` |
| Grantha | `grantha` | `gran` |
| Gujarati | `gujarati` | `gu` |
| Gurmukhi | `gurmukhi` | `pa` |
| Kaithi | `kaithi` | `kthi` |
| Kannada | `kannada` | `kn`, `kan` |
| Malayalam | `malayalam` | `ml` |
| Modi | `modi` | `mod` |
| Nandinagari | `nandinagari` | `nand` |
| Newa | `newa` | `newari`, `prachalit` |
| Odia | `odia` | `or`, `od` |
| Sharada | `sharada` | `shrd`, `shar` |
| Siddham | `siddham` | `sidd`, `sidh` |
| Sinhala | `sinhala` | `si` |
| Takri | `takri` | `takr` |
| Tamil | `tamil` | `ta` |
| Telugu | `telugu` | `te` |
| Thai | `thai` | `th` |
| Tibetan | `tibetan` | `tibt`, `bo` |

| Romanization | Name | Aliases |
|---|---|---|
| Baraha | `baraha` | `baraha_north`, `baraha_south` |
| Harvard-Kyoto | `harvard_kyoto` | `hk` |
| IAST | `iast` | |
| ISO 15919 | `iso15919` | `iso` |
| ITRANS | `itrans` | `i-trans` |
| Kolkata | `kolkata` | `calcutta` |
| SLP1 | `slp1` | |
| Velthuis | `velthuis` | |
| WX | `wx` | |

### What a script cannot write

- **A sound that shares a letter with another** is written with that letter and a sign, as is done for
  Sanskrit in Tamil, and read back from it: `²`, `³` or `⁴` on a consonant and `ʼ` on a vowel or
  nasal (in Tamil also on क़ and the like). ग in Tamil is க³, व in Bengali ব² (ब is ব), ष in Gurmukhi ਸ਼² (श is ਸ਼), and ऋ in
  Gurmukhi and Takri रि with `ʼ`. The signs stand at the end of the syllable: गी is கீ³, दं தஂ³.
  Text without these signs is read as the letter usually sounds. For ordinary spelling, take the
  characters `²³⁴ʼ` out of the output; the sounds can then no longer be told apart.
- **Two letters that would read as a third** have a separator between them, and only then: `:` in
  Roman schemes (प्रउगम् is `pra:ugam`, क्ह is `k:ha`) and a zero-width non-joiner in Indic scripts. See
  [`docs/EXTENDED_SCRIPTS.md`](docs/EXTENDED_SCRIPTS.md).
- **Any other sound the target has no letter for** is written as its name in brackets, and read
  back from it: ऽ in Gurmukhi is `[MarkAvagraha]`, short e in IAST `[VowelE]`.
- **Text foreign to the source script** is left as it is. That includes some letters used for
  modern languages only: ഴ and റ of Malayalam, ள and ற of Tamil, ఱ of Telugu, ੱ of Gurmukhi, and
  the vowels ඇ and ඈ and the prenasalized consonants of Sinhala.

`transliterate_with_metadata` exists too, but at present its list of unknown tokens is always empty.

## Your own schemas

A schema gives the spelling of each token: a string, or a list whose first entry is the one
written. A Roman scheme has `target: "alphabet_tokens"`, an Indic script `"abugida_tokens"`.

```rust
use shlesha::Shlesha;

const SCHEMA: &str = r#"
metadata:
  name: "my_scheme"
  script_type: "roman"
  has_implicit_a: false
  description: "My transliteration scheme"

target: "alphabet_tokens"

mappings:
  vowels:
    VowelA: "a"
    VowelAa: ["aa", "A"]
    VowelEe: "e"
  consonants:
    ConsonantK: "k"
    ConsonantT: "t"     # retroflex ट
    ConsonantTt: "th"   # dental त
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shlesha = Shlesha::new();
    shlesha.load_schema_from_string(SCHEMA, "my_scheme")?;

    assert_eq!(shlesha.transliterate("kaate", "my_scheme", "devanagari")?, "काटे");
    assert_eq!(shlesha.transliterate("kaathe", "my_scheme", "telugu")?, "కాతే");

    assert_eq!(shlesha.transliterate("काटे", "devanagari", "my_scheme")?, "kaate");

    let info = shlesha.get_schema_info("my_scheme").unwrap();
    assert!(info.is_runtime_loaded);

    shlesha.remove_schema("my_scheme");
    Ok(())
}
```

Text converts from such a scheme and to it. A sound that the scheme has no spelling for is written as
the name of its token, as in [What a script cannot write](#what-a-script-cannot-write).

The names of the tokens are those in the schemas in [`schemas/`](schemas): `ConsonantT`, `Th`, `D`,
`Dh` and `N` are the retroflex consonants, `ConsonantTt`, `Tth`, `Dd`, `Ddh` and `Nn` the dental
ones, and `VowelE` and `VowelO` are short, `VowelEe` and `VowelOo` long.

| | Rust and Python | JavaScript |
|---|---|---|
| Load from a string | `load_schema_from_string(yaml, name)` | `loadSchemaFromString(yaml, name)` |
| Load from a file | `load_schema_from_file(path)` | |
| Describe | `get_schema_info(name)` | `getSchemaInfo(name)` |
| Remove one, or all | `remove_schema(name)`, `clear_runtime_schemas()` | `removeSchema(name)`, `clearRuntimeSchemas()` |

To add a script to the library itself, put its schema in `schemas/` and build: `build.rs` makes a
converter of every schema that has one of the two targets. Add its letters to `tests/letters.tsv`
too: the tests compare each script with that table, from text to tokens and from tokens to text.

Any schema can have a section `output_only`, for sounds that are written with the letter of another
and not read back.

## How it works

A converter reads the text into tokens, and another writes the tokens in the target script. There
are two kinds of tokens: those of Indic scripts, where a consonant carries the vowel `a`, and those
of Roman schemes, where every vowel is written. The hub translates between the two kinds, so no
pair of scripts needs rules of its own.

```text
SLP1 ── Roman tokens ── hub ── Indic tokens ── Telugu
Telugu ── Indic tokens ── Kannada
```

## Development

```bash
./scripts/quick-start.sh                      # set up Rust, Python and WebAssembly
cargo test --features cli,wasm,native-examples
cargo bench
```

The snapshots in `tests/golden` hold the output for every pair of scripts. When you change the
output on purpose, rewrite them with `UPDATE_GOLDEN=1 cargo test --test golden_tests` and review
the difference.

- [Developer setup](docs/guides/DEVELOPER_SETUP.md) and [contributing](docs/guides/CONTRIBUTING.md)
- [Architecture](docs/architecture/ARCHITECTURE.md)
- [Schema reference](docs/reference/SCHEMA_REFERENCE.md) and [API reference](docs/reference/API_REFERENCE.md)
- [All documentation](docs/DOCUMENTATION_INDEX.md)
- [Releasing](RELEASE.md) and the [changelog](CHANGELOG.md)

## License

MIT or Apache-2.0, at your choice. The text of the MIT license is in [LICENSE](LICENSE).

## Acknowledgments

The Unicode Consortium, ISO 15919, the Sanskrit Library for SLP1, and the Vidyut project.
