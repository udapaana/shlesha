# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.1] - 2027-01-01

### Fixed
- **Roman schemes and Tamil are written in 30 to 45% less time** when a text needs a separator, as nearly all
  long texts do. 0.7.2 and 0.8.0 copied the whole text for it: 60,000 characters of SLP1 to IAST took 2.8 ms,
  and take 1.5 ms. The output is the same.
- `PERFORMANCE.md` gives the speed for varied text. It was measured with repeated sentences, which are faster.

## [0.8.0] - 2027-01-01

### Fixed
- **Long rows of accents no longer take time quadratic in their length** when a Roman scheme is read into an
  Indic script. `_` in ITRANS and Harvard-Kyoto or `/` in SLP1 is enough for one: 40,000 took 0.4 s, and take
  under 1 ms.

### Changed
- ITRANS is written about 20% faster.
- Python: a text of 4 KB or more is converted without the global interpreter lock, so that threads run in
  parallel. A `Shlesha` object can be used from several threads; loading a schema into it while another
  converts raises a `RuntimeError`.
- npm: `transliterate()` and `getSupportedScripts()` share one transliterator and no longer make one for each
  call.

### Removed
- **Breaking, Rust**: the unused modules `runtime` (`RuntimeCompiler`, `CacheManager`),
  `script_converter::processors` and `core::todo_queue`. Schemas loaded at run time never used them and work
  as before.
- **Breaking, Python**: `benchmark_processor()`, which measured code that no conversion used.
- Eight dependencies: `blake3`, `handlebars` (still used to build), `hex`, `tempfile`, `toml`,
  `unicode-normalization`, `web-sys`, and `getrandom` in WASM builds.

## [0.7.2] - 2027-01-01

### Fixed
- **Letters that would read as another are kept apart** (#62), by `:` in Roman schemes and a zero-width
  non-joiner in Indic scripts: प्रउगम् in IAST is **`pra:ugam`**, where it was `praugam` and came back as
  प्रौगम्; क्ह is `k:ha`, not `kha`, which is ख. Other text has no separator. Every pair of letters now comes
  back from every script, and every three from Roman schemes. A `:` in Roman text is read as a separator
  where the letters around it would otherwise run together (`a:i`), and as a colon elsewhere. A full stop
  before a letter that it would be read with has one too: १.गणेश in Velthuis is `1.:ga.ne"sa`.
- **`²` `³` `⁴` `ʼ` no longer cut off an anusvara, candrabindu, visarga or accent** (#63): विं in Bengali is
  **বিং²**, not বি²ং, and दं in Tamil தஂ³. The order of 0.7.1 is still read.
- IAST, ISO 15919 and Kolkata read the combining double line, U+030E (#45): viṣṇō̎ḥ is विष्णोः᳚.

### Added
- **क़ ख़ ग़ ज़ ड़ ढ़ फ़ य़ are written with letters** (#64), not as names such as `[ConsonantQa]`. IAST and
  Kolkata have `q ḵ ġ z r̤ r̤h f ẏ`, SLP1 `k0 K0 g0 j0 q0 Q0 P0 y0`, Velthuis `q .kh .g z R Rh f .y`,
  Harvard-Kyoto `kx khx gx jx Dx Dhx phx yx`, WX `kZ KZ gZ jZ dZ DZ PZ yZ`, and ITRANS `Y` for य़. Tamil,
  Malayalam, Sinhala, Modi, Nandinagari and Bhaiksuki write the letter without the dot, with a sign. The
  names are still read.
- IAST reads `ē ō r̥ r̥̄` (#49).
- **The two signs for the anusvara of the Taittiriyas**, ꣳ (`MarkCandrabinduVirama`) and ꣴ
  (`MarkDoubleCandrabinduVirama`, before a conjunct). Indic scripts write the signs themselves, Roman
  schemes `(gm)` and `(gg)`, as Baraha texts do. A run-time schema can map its own spellings to them.

### Changed
- ꣳ and ꣴ were foreign text before and are letters now, as are `(gm)` and `(gg)` in Roman schemes. A bracketed
  (ग्म्) is written `(:gm)`. In Rust, the enums `AbugidaToken` and `AlphabetToken` have two more variants.
- These Roman spellings were foreign text before and are letters now: `q`, `z` and `f` in IAST, for
  example, and in SLP1 a consonant with the digit 0 after it (`k0`).
- ँ in Dogra, Nandinagari and Takri is the anusvara with `ʼʼ`. One `ʼ` is still read, but not after a
  vocalic ऋ ॠ ऌ ॡ or the syllables रि री लि ली, where it now belongs to the vowel.

## [0.7.1] - 2026-12-31

### Fixed
- **Tamil superscripts stand after the vowel sign or virama**: गीता is கீ³தா, not க³ீதா, which broke the
  syllable. Tamil text spelled correctly was not read: கீ³தா gave `की³ता`. The former order is still
  read.

### Changed
- **Sounds that share a letter with another have a sign, as in Tamil**, so that they can be read back:
  `²` on a consonant and `ʼ` on a vowel or nasal. देवः in Bengali is **দেব²ঃ**, where it was দেবঃ and
  came back as देबः. This changes the output for व, ऎ and ऒ in Bengali; ऎ and ऒ in Gujarati; ष ऋ ॠ ऌ ॡ
  in Gurmukhi and Takri; ळ and ॡ in Bhaiksuki; the vocalic letters that Dogra, Kaithi, Nandinagari and
  Siddham lack; and ँ in Dogra, Modi, Nandinagari, Takri and Thai. For ordinary spelling, take `²³⁴ʼ`
  out of the output. Text without the signs is read as before. See `docs/EXTENDED_SCRIPTS.md`.
- Thai writes jihvamuliya and upadhmaniya as หํ² and ผํ², and reads them.

### Added
- Tests that no script writes two tokens alike, and that superscripts stand after every vowel sign.

## [0.7.0] - 2026-12-31

### Changed
The letters of six schemes and scripts now agree with their published tables. **Text made with an
earlier version differs from text made with this one**; what was written before is still read, except
where noted.
- **ITRANS** writes च as `ch`, छ as `Ch`, ऋ ॠ ऌ ॡ as `RRi RRI LLi LLI`, and the accents ᳚ and ᳛ as
  `''` and `'''` (`~` before n read as ñ). It wrote `c`, `ch`, `R`, `RR`, `lR`, `lRR`, `~` and `~~`.
  **`ch` is now read as च, not छ, and `R` as ड़, not ऋ.** It also reads `R^i`, `L^i`, `chh`, `ee`, `w`,
  `shh` and `.m`, and has `q K G z f .D .Dh` for the letters with a nukta.
- **Baraha** writes ए as `E`, ओ as `O`, ऌ as `~lu`, ॡ as `~lU` and candrabindu as `~M`. **`e` and `o`
  are now read as the short ऎ and ऒ.** `lRu`, `lRU`, `R`, `Lu` and `LU` are no longer letters. It also
  reads `kh gh ch Ch jh ph bh sh w ou ~ru ~rU @av`, and has letters with a nukta. **`ch` is now read
  as च, not छ.**
- **Velthuis**: ळ is `L`, ऌ is `.l` and ॡ is `.L`. **`.l` was read as ळ, `.ll` as ऌ and `.LL` as ॡ;
  `.ll` is now ॡ and `.LL` is not a letter.**
  The accents ᳚ and ᳛ are as in ITRANS. It also reads the single-letter aspirates (`K`, `.T`, `D`) and
  `.rr`.
- **Kolkata**: ए is `ē`, ओ `ō`, ळ `ḷ` and ऌ `ḻ`. **`e` and `o` are now read as the short ऎ and ऒ**, and ळ
  and ऌ were exchanged.
- **ISO 15919** writes ळ as `ḷ`; `ḻ` is still read.
- **Tamil** writes ळ as ள; ழ is still read.

### Added
- **Text converts to a schema loaded at run time**, not only from it. What the schema has no spelling
  for is written as the name of its token, which is read back. Such a schema can have `output_only`.
- Newa has jihvamuliya and upadhmaniya.
- Tests of each half of a conversion: every letter of every script from text to tokens, and from
  tokens to text, compared with `tests/letters.tsv`, which does not come from the schemas.

### Fixed
- **A file `schemas/devanagari.yaml` in the current folder was loaded** by every new transliterator,
  and could change its results. Nothing is loaded now that the program does not ask for.
- **क़ ख़ ग़ ज़ ड़ ढ़ फ़ य़ typed as a letter and a nukta**, which is how normalized text has them, are read
  as one letter like the single characters: ड़ gives `ṛa` in ISO 15919, not `ḍa`. A Roman scheme that
  has no such letter writes the name of its token, where it dropped the nukta. All Indic scripts with
  a nukta write these letters with it; क़ as a single character gave `[ConsonantQa]` in Bengali.
  Kaithi 𑂚 and 𑂜 are read.
- A schema made with `create_schema` reads all the spellings of a token, not only the first, and
  adding one no longer runs `cargo build`.
- `transliterate_with_metadata` takes schemas loaded at run time.
- `SchemaInfo::mapping_count` is the number of tokens; it was the length of their spellings.

### Removed
- The Rust type `ProcessorSource`, which nothing used.

## [0.6.1] - 2026-12-31

### Fixed
- **Gurmukhi, Malayalam, Odia, Sinhala and Harvard-Kyoto** convert. They were listed as supported,
  but every conversion from or to them failed. Sinhala had only a third of its letters. The
  chillu letters of Malayalam are read as a consonant with virama, tippi of Gurmukhi as anusvara,
  and the joiner in conjuncts of Sinhala is left out.
- **Digits were lost from every Indic script to every Roman scheme**: `अ १२` gave `a ` in IAST and
  now gives `a 12`. ITRANS and Harvard-Kyoto have digits like the other schemes.
- **ड़, ढ़ and य़** written as one character stopped the conversion to a Roman scheme with an error.
  ISO 15919 has them as `ṛ`, `ṛh` and `ẏ`; other schemes, which have no letter for them, write the
  name of the token.
- **ISO 15919 `q`, `z`, `f`, `ġ` and `ḵ`** are consonants: `za` gave ज़अ and now gives ज़.
- **Wrong letters in nine historical scripts**: in Bhaiksuki, Dogra, Kaithi, Modi, Nandinagari, Newa,
  Sharada, Siddham and Takri, the dental and retroflex consonants were exchanged (in Sharada all
  but the nasals), and in most of them the virama, anusvara, visarga, avagraha or digits were other
  characters. All letters now agree with their names in Unicode. **Text in these scripts made with
  an earlier version is wrong; make it again from its source.**
- **WX**: `t T d D` are retroflex and `w W x X` dental, and ṣ is `R`; it was the reverse, and ṣ was
  `z`. ḷ is `lY`, ḹ is `LV`. Text in WX made with an earlier version is wrong too.
- **Bengali and Gujarati** write ए and ओ, and Bengali व, which gave names of tokens: देव is দেব and
  દેવ. Both have avagraha, candrabindu and nukta, Bengali ळ, ड़, ढ़ and य़, and Gujarati ऌ and ॡ.
- **Kannada**: ಕ್ಷ and ಜ್ಞ were lost in Roman schemes and not read in the others. ಧರ್ಮಕ್ಷೇತ್ರ gave
  `dharmaetra`. Avagraha is ಽ; the Devanagari one is read too.
- **Thai** writes क as ก (it was ค, the letter of ग), and the vowels เ ไ โ before their consonant.
  Virama is the dot below (ฺ); the former sign is read too.
- **Avagraha and candrabindu** in ITRANS (`.a`, `.N`), Velthuis (`.a`, `~m`), WX (`Z`, `z`) and
  Kolkata, and candrabindu in SLP1 (`~`). ITRANS `.N` was read as anusvara.
- **The vowel signs of ऌ and ॡ** in Telugu, of ऋ and ॠ in Dogra, and of ऋ in Kaithi. A vocalic r or l
  for which Gurmukhi, Takri, Kaithi, Dogra, Siddham or Nandinagari has no letter is written like रि
  or लि.
- **Vedic accents** read from a Roman scheme stay with their vowel. An accent before avagraha moved
  behind it (रो॑ऽती came back as रोऽ॑ती), and of two accents before a visarga one did.
- **SLP1** writes and reads anudatta as `\`, one backslash: `a\gnim`. It wrote two and did not read
  one; two are still read.
- **Triple svarita** (᳛) was written twice in eight scripts.
- **Tamil** writes ऋ, ॠ, ऌ and ॡ as ருʼ, ரூʼ, லுʼ and லூʼ. It wrote them as ரி, ரீ, லி and லீ, so that रि was
  read as ऋ: அக³்நிர்ஹி came back as अग्नृ्हि.
- **Thai** หํ is हं, and ผํ is फं; they were read as jihvamuliya and upadhmaniya.
- **Kannada** has the double and triple svarita (᳚ ᳛).
- **Symbols that Roman schemes lack**, such as the Om of Sharada, are written as their name; they
  were lost.
- **The short names `bn`, `gu`, `ta` and `te`** work as a target, and `or`, `od`, `pa`, `ml`, `si`
  and `hk` with their scripts.
- **README**: its examples run, and those in Rust are now tested. It named a Python class and an
  npm package that do not exist, and options and documents that are gone.

### Added
- Rust API: `AlphabetToken` has `ConsonantRra`, `ConsonantRrha` and `ConsonantYa`, for the letters
  above. A `match` on all its variants needs them.
- Schemas built into the library can have a section `output_only`: spellings that are written for a
  token, but read as another.

### Removed
- Rust API: `SpecialKs`, `SpecialJny` and `ConsonantRr` of `AbugidaToken`. The first two stood for two
  consonants, the third is `ConsonantRra`.

## [0.6.0] - 2026-12-31

### Changed
- **Speed**: conversion takes about half the time, with the same output. Tokens are written
  without a string for each, and spellings are found in a small table made from the schema.
- **Schemas loaded at run time** are compiled into the same kind of table when first used, and
  no longer prepared anew for each call: they are nearly as fast as the built-in ones.
- `Shlesha::new()` no longer sets up the compiler of run-time schemas, nor its cache directory.
  That happens at the first `add_runtime_schema`.
- **Breaking, Rust API: `AbugidaToken::Unknown` and `AlphabetToken::Unknown`** hold an
  `UnknownText` in place of a `String`. It keeps up to 22 bytes in the token itself, so that text
  foreign to the source script converts about three times as fast. Build it with
  `Unknown("x".into())`; use it as a `&str`, or call `to_string()` for a `String`. It is written
  by `serde` as before. The Python and WASM interfaces do not change.

### Removed
- **Breaking, Rust API: the profile-guided optimizer.** It replaced words from a table without
  regard to what followed, so with a table loaded योगी gave `yogaī` instead of `yogī`, and it was
  slower than the plain conversion. Gone are the module `modules::profiler` and, from `Shlesha`,
  `with_profiling`, `enable_profiling`, `enable_profiling_with_config`, `disable_profiling`,
  `get_profile_stats`, `generate_optimizations`, `load_optimization` and `save_profiles`. Code
  that called them can drop the calls: `transliterate` works as before. The Python and WASM
  interfaces never had them.

### Fixed
- **Vowel after an inherent `a`**: a vowel directly after `Ca` was attached to the consonant
  and the `a` lost, so SLP1 `praugam` gave प्रुगम्. It now gives प्रउगम्.
- **Baraha**: the Vedic marks are `q` anudatta ॒, `#` svarita ॑ and `$` dirgha svarita ᳚;
  before, `q` gave ॑ and the others were not read. `E` and `O` are read as ए and ओ, `&` as
  avagraha and `~M` as candrabindu. `Ru` is ऋ and `RU` is ॠ; `ru`, `rU` and `ny` are no longer
  read as ऋ, ॠ and ञ, which spoilt words such as रुद्र, रूप and अन्य. Output to Baraha now
  writes `Ru`, `RU`, `&` and `#`.
- **Accented Roman vowels** that Unicode joins into one letter (`í`, `á`, `è`) are read like
  the vowel followed by a combining accent, in the schemes that list that accent. Elsewhere, as
  in ITRANS or SLP1, they remain foreign text and pass unchanged.
- **Speed on foreign text**: text that the source script does not know took time quadratic in
  its length, seconds for 100,000 characters. It now takes milliseconds.
- **Schemas loaded at run time**: the `vedic` section was ignored, and a list of spellings was
  refused. Both now work as in the built-in schemas. In the Rust API, `registry::Schema` has a
  new field `alternates`, and the sections of `SchemaMapping` hold `TokenMapping` values.

## [0.5.7] - 2026-07-05

### Fixed
- **Grantha**: Retroflex and dental stop series were swapped. The single-letter
  consonant tokens (`ConsonantT/Th/D/Dh/N`) are retroflex (ṭ ṭh ḍ ḍh ṇ) and the
  doubled tokens (`ConsonantTt/Tth/Dd/Ddh/Nn`) are dental (t th d dh n) per the hub
  convention shared with Devanagari, Kannada, etc. In `schemas/grantha.yaml` these
  were assigned to the wrong glyphs, so `ṭa` rendered as 𑌤 (GRANTHA LETTER TA,
  dental) and `ta` rendered as 𑌟 (GRANTHA LETTER TTA, retroflex). Round-trips still
  succeeded because the swap was internally consistent. Added `tests/grantha_test.rs`
  pinning the exact glyphs to prevent regression.

## [0.5.5] - 2026-02-28

### Added
- **Baraha script support** (`baraha`, aliases: `baraha_north`, `baraha_south`) — popular
  South Indian romanisation scheme with case-based retroflex/dental distinction
  (uppercase T/D/N/C/S/P/B/G/K/J/Sh for retroflex, lowercase for dental), long vowel
  aliases (A/aa, I/ee, U/oo), Anusvara (M), Visarga (H), Candrabindu (~m), Avagraha (~),
  and basic Vedic accent marks.
- **Runtime source schema support** — schemas loaded at runtime via
  `load_schema_from_string()` or `load_schema_from_file()` can now be used as the
  *source* (input) script, not just the target. Uses inverted mappings with greedy
  longest-match parsing.

### Fixed
- **Kannada (#47)**: Added missing independent long vowels `VowelEe` (ಏ U+0C8F) and
  `VowelOo` (ಓ U+0C93). Previously these output literal `[VowelEe]`/`[VowelOo]`
  placeholders. Short vowels (ಎ/ಒ) and dependent vowel signs were already correct.
- **Tamil (#46)**: Added missing independent vowels `VowelEe` (ஏ) and `VowelOo` (ஓ),
  and dependent vowel signs `VowelSignEe` (ே U+0BC7) and `VowelSignOo` (ோ U+0BCB).
  Previously these leaked as `[VowelSignEe]`/`[VowelSignOo]` placeholders.

## [0.5.1] - 2025-01-24

### Fixed
- Generate is_indic_script/is_roman_script at build time from schema metadata
- Token converter bug causing "????" output for Roman → new Indic script conversions
- Add direct converters for new Vedic scripts for better performance

## [0.5.0] - 2025-01-23

### Added
- Grantha script support (`grantha`) - Historical script of Tamil Nadu for Sanskrit
  - Complete character mappings including Grantha-specific marks
  - Full Vedic accent support with additional marks (kampa, prachaya, etc.)
- Nine additional historical Vedic scripts:
  - Sharada (`sharada`, `shrd`) - Historical script of Kashmir
  - Siddham (`siddham`) - Buddhist/tantric script
  - Modi (`modi`) - Maharashtra historical script
  - Newa/Newari (`newa`) - Nepal historical script with OM symbol
  - Bhaiksuki (`bhaiksuki`) - Buddhist manuscript script
  - Kaithi (`kaithi`) - North Indian historical script
  - Takri (`takri`) - Western Himalayan script
  - Dogra (`dogra`) - Jammu & Kashmir script
  - Nandinagari (`nandinagari`) - South Indian Sanskrit script
- Visual-based Vedic accent token names to resolve Unicode ambiguities:
  - `MarkVerticalLineAbove` for ॑ (U+0951)
  - `MarkLineBelow` for ॒ (U+0952)
  - `MarkDoubleVerticalAbove` for ᳚ (U+1CDA)
  - `MarkTripleVerticalAbove` for ᳛ (U+1CDB)
- Documentation for Vedic accent Unicode ambiguities (`docs/VEDIC_ACCENTS.md`)
- Tibetan script support (`tibetan`, `tibt`, `bo`) - Important for Buddhist Vedic transmission
  - Complete Sanskrit transliteration mappings
  - Aspirated consonants (གྷ, ཛྷ, ཌྷ, དྷ, བྷ) for accurate Sanskrit representation
  - Vedic accent support using standard combining marks
- Thai script support (`thai`, `th`) - Adapted from Grantha for Buddhist Vedic texts
  - Sanskrit consonant and vowel mappings using Thai characters
  - Vedic accent approximation using Thai tone marks
  - Special handling for vowel signs (pre-consonantal เ, ไ, โ)

### Changed
- All built-in schemas now use visual token names for Vedic accents instead of linguistic names
- Updated documentation to explain visual token naming approach
- Fixed duplicate character mappings in multiple schemas

### Fixed
- Short e/o vowel mapping convention - only map if script has distinct characters
- Vedic accent mappings to reflect actual usage vs Unicode naming
- Duplicate character mappings causing unreachable pattern warnings

### Removed
- Unused GeneratedHub implementation (~150 lines of dead code)
- Legacy linguistic token names (MarkUdatta, MarkSvarita, etc.) from built-in schemas

## [0.4.2] - 2025-07-22

### Fixed
- Character ordering for Vedic accents and yogavaha marks (anusvara/visarga) when converting between Roman and Indic scripts
  - Roman scripts: vedic accent + yogavaha (e.g., "ma̍ḥ")
  - Indic scripts: yogavaha + vedic accent (e.g., "मः॑")
  - Ensures proper rendering in target scripts without affecting transliteration accuracy

### Added
- Token categorization methods: `is_vedic_accent()` and `is_yogavaha()` for better mark classification
- Unit tests for mark reordering logic

## [0.4.1] - 2025-07-21

### Fixed
- SLP1 short vowel support and template escaping improvements
- Various minor bug fixes

## [0.4.0] - 2025-07-19

### Added
- Full SLP1 (Sanskrit Library Phonetic) encoding support:
  - Short vowels: `e1` for short e (ऎ), `o1` for short o (ऒ) - Dravidian support
  - Avagraha (ऽ) support using backtick (`) notation
  - Proper vowel length distinctions between short and long e/o
- General token representation system for unmapped characters
  - Tokens without mappings in target scripts display as `[TokenName]`
  - Enables lossless one-way conversions
- Template escaping improvements for special characters in schemas

### Changed
- SLP1 schema updated with proper vowel mappings
- Build process now properly escapes special characters in templates
- Hub generation prefers Devanagari as primary abugida schema

### Fixed
- Property test expectations for SLP1 to IAST conversions
- Template escaping issues preventing avagraha support
- Clippy warnings in source code
- Module naming and code quality issues

## [0.3.0] - 2024-07-18

### Added
- Comprehensive Vedic accent support across all scripts
  - Udātta (high pitch), Anudātta (low pitch), Svarita (falling pitch)
  - Double and triple svarita marks for complex Vedic texts
  - Support for both standard Unicode combining characters and alternative representations
- VowelEe and VowelOo token mappings for proper Sanskrit phonology
- Known round-trip limitations documented in property tests

### Changed
- Moved Vedic accent marks from "marks" to dedicated "vedic" sections in all schemas
- Updated is_mark() function to include vedic tokens for proper round-trip preservation
- Fixed IAST schema to handle Sanskrit's inherently long e/o vowels correctly
- Property tests now recognize and accept linguistically correct normalizations

### Fixed
- Round-trip preservation of Vedic accent marks
- VowelEe/VowelOo token display issues in Roman scripts
- IAST to ISO15919 vowel length normalization (o→ō, e→ē)
- Clippy warnings in generated code with proper allow attributes

## [0.2.1] - 2024-12-18

### Added
- Comprehensive code cleanup for release readiness
- Documentation for recommended additional schemas
- Example schemas: Kyoto-Harvard, URL-safe Sanskrit, and ISCII

### Changed
- Improved trait-based token converter with optimized state machine approach
- Fixed virama handling for final consonants in Brahmic scripts
- Updated hub token tests to correctly handle implicit 'a' behavior

### Removed
- All TODO comments throughout the codebase
- Dead code and unused imports
- Special token handling (SpecialKs, SpecialJn) in favor of natural tokenization
- Vestigial comments and REMOVED annotations

### Fixed
- Telugu long vowel tests with proper virama placement
- Property test failures for 'kṣ' and 'jñ' input
- Clippy warnings in generated code
- WASM bindings unused code

## [0.2.0] - Previous Release

### Added
- Token-based conversion system
- Schema-driven architecture
- Runtime schema loading
- Comprehensive test suite

### Changed
- Complete rewrite from string-based to token-based system
- Hub architecture using Devanagari ↔ ISO-15919 as central format

### Removed
- Legacy string-based converters
- Hardcoded conversion logic