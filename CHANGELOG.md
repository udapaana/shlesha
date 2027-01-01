# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
- **The short names `bn`, `gu`, `ta` and `te`** work as a target, and `or`, `od`, `pa`, `ml`, `si`
  and `hk` with their scripts.
- **README**: its examples run, and those in Rust are now tested. It named a Python class and an
  npm package that do not exist, and options and documents that are gone.

### Added
- Rust API: `AlphabetToken` has `ConsonantRra`, `ConsonantRrha` and `ConsonantYa`, for the letters
  above. A `match` on all its variants needs them.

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