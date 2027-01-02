# Performance

## How a text is converted

1. **Read**: the text is split into tokens, each the longest spelling that the script has at that place.
   A table (`script_converter/spellings.rs`) finds it in one step per byte, without hashing.
2. **Hub**: the tokens of Roman schemes are made into those of Indic scripts, or the reverse. Between two
   scripts of the same kind this step is skipped.
3. **Write**: each token is written with its preferred spelling. Before that, a separator is put between
   letters that would be read as another (`script_converter/separators.rs`): one lookup in a table of bits
   for each pair of neighbours. The tokens are not copied for it.

`build.rs` generates the spellings and the tokens of the built-in scripts from `schemas/`. A schema loaded at
run time uses the same tables, made when it is first used, and is about as fast.

## What to expect

Measured on an Apple M4 in version 0.8.1, with 60,000 characters of varied Sanskrit:

| | |
|---|---|
| Between Indic scripts | 20 to 30 ns per character |
| Roman to Indic | 25 to 40 ns |
| Indic to Roman | 30 to 45 ns |
| To Thai | 45 to 55 ns |
| One word | about 0.2 µs |
| `Shlesha::new()` | about 0.3 ms |
| First use of a script | 0.05 to 0.4 ms more, for its tables |

- **Time grows in step with the length of the text**, whatever it contains. `tests/golden_tests.rs` and
  `tests/script_letters_tests.rs` check this for the inputs that were once slower.
- **Memory**: a token takes 32 bytes, so that a conversion needs 12 to 170 times the size of the text for a
  moment. Convert very large texts in parts, divided at line breaks.
- **Reuse the transliterator.** The functions of the Python and npm packages that take none share one.
- **Threads**: a `Shlesha` can be used from several threads at once. In Python, a text of 4 KB or more is
  converted without the global interpreter lock, so that other threads can run.

## Measuring

**Use varied text.** A few sentences repeated convert in about two thirds of the time, since the processor
learns to predict them, and they can miss what slows real texts down: 0.7.2 and 0.8.0 took up to twice as long
for any text that needed a separator, which the repeated sentences did not. The group `varied_text` of the
benchmark below has letters in no regular order, and needs separators.

```bash
cargo bench --bench comprehensive_benchmark
cargo run --release --features native-examples --example shlesha_vs_vidyut_benchmark
```

See [BENCHMARKS.md](../BENCHMARKS.md) for the other benchmarks.
