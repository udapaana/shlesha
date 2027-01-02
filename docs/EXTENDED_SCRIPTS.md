# Signs that tell shared letters apart

Tamil writes क, ख, ग and घ with one letter. For Sanskrit a superscript tells them apart, and Shlesha
writes and reads it:

| | क | ख | ग | घ |
|---|---|---|---|---|
| alone | க | க² | க³ | க⁴ |
| with ी | கீ | கீ² | கீ³ | கீ⁴ |
| with virama | க் | க்² | க்³ | க்⁴ |
| with ं | கஂ | கஂ² | கஂ³ | கஂ⁴ |
| with ॑ | க॑ | க॑² | க॑³ | க॑⁴ |

Vocalic ऋ is ருʼ, with U+02BC, so that it differs from रु.

The signs stand at the end of the syllable, after its vowel sign or virama, anusvara, candrabindu,
visarga and accents: बृं is ப்³ருஂʼ. Before one of these they would cut it off from its letter. Only
the visarga of Tamil, ஃ, is a letter itself, so that दः is த³ஃ. The orders that Shlesha wrote until
0.7.0 (க³ீ) and in 0.7.1 (க³ஂ) are still read.

## Other scripts

The same signs mark a sound in every script that has one letter for two: the superscript `²` on a
consonant, `ʼ` on a vowel or nasal.

| Script | Sounds |
|---|---|
| Bengali | व is ব² (ब is ব); short ऎ and ऒ are এʼ and ওʼ |
| Gujarati | short ऎ and ऒ are એʼ and ઓʼ |
| Gurmukhi | ष is ਸ਼² (श is ਸ਼); ऋ is ਰਿʼ, and ॠ ऌ ॡ likewise |
| Takri | ष is the letter of ख with ²; ऋ ॠ ऌ ॡ have ʼ |
| Bhaiksuki | ळ is the letter of ल with ²; ॡ is that of ऌ with ʼ |
| Dogra, Kaithi, Nandinagari, Siddham | the vocalic letters that the script lacks have ʼ |
| Modi, Thai | ँ is the anusvara with ʼ |
| Dogra, Nandinagari, Takri | ँ is the anusvara with ʼʼ, since a vowel in the syllable can have ʼ; one ʼ is read too |
| Bhaiksuki, Malayalam, Modi, Nandinagari, Sinhala | क़ ख़ ग़ ज़ ड़ ढ़ फ़ य़ are the letters without the dot, with ² |
| Tamil | the same are கʼ க²ʼ க³ʼ ஜʼ ட³ʼ ட⁴ʼ ப²ʼ யʼ |
| Thai | jihvamuliya and upadhmaniya are หํ² and ผํ² |

Without the signs, a letter is read as it usually sounds: ব is ब. The sign comes between the virama
and the next consonant, so व्य in Bengali, ব্²য, does not form a conjunct.

A `²`, `³`, `⁴` or `ʼ` that the text itself has after such a letter, as the number of a footnote, is taken
for the sign.

# Letters that would read as another

Two letters next to each other can look like a third: क्ह and ख are both `kha` in IAST, अइ and ऐ both
`ai`. Only there, a separator stands between them:

| | Separator | Examples |
|---|---|---|
| Roman schemes | `:` | प्रउगम् is `pra:ugam`, क्ह is `k:ha`, ळ्ळि in ITRANS is `LL:i` |
| Indic scripts | U+200C, zero-width non-joiner | र्ऋ in Tamil is ர்‌ருʼ, since ர்ருʼ is रृ |

In Roman schemes it also stands between a consonant and a vowel that is a letter of its own (र्ऋ is
`r:ṛ`, रृ is `rṛ`), and between an accent and a nasal in the order that is unusual in Indic scripts
(अ॒ँ is `a̱:m̐`, अँ॒ is `a̱m̐`).

It also stands between a full stop, or other text foreign to the source, and a letter that it would be
read with: १.गणेश in Velthuis is `1.:ga.ne"sa`, since `.g` is ग़.

A colon or non-joiner of the text itself is left as it is, and doubled where a separator could stand.
So a colon in Roman text, between letters that would otherwise run together (`a:i`), is taken for a
separator. ISO 15919 uses the colon in this way, and vidyut-lipi does too; the other schemes define
nothing for it.

# Where this is in the code

The order is in `src/modules/script_converter/superscripts.rs`, the separators are in
`separators.rs` next to it, and the letters are in the schemas.
