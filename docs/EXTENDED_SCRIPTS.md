# Signs that tell shared letters apart

Tamil writes क, ख, ग and घ with one letter. For Sanskrit a superscript tells them apart, and Shlesha
writes and reads it:

| | क | ख | ग | घ |
|---|---|---|---|---|
| alone | க | க² | க³ | க⁴ |
| with ी | கீ | கீ² | கீ³ | கீ⁴ |
| with virama | க் | க்² | க்³ | க்⁴ |

The superscript stands after the vowel sign or virama. Between the consonant and its sign it would
break the syllable. That order, which Shlesha wrote until 0.7.0, is still read.

Vocalic ऋ is ருʼ, with U+02BC, so that it differs from रु.

## Other scripts

The same signs mark a sound in every script that has one letter for two: the superscript `²` on a
consonant, `ʼ` on a vowel or nasal.

| Script | Sounds |
|---|---|
| Bengali | व is ব² (ब is ব); short ऎ and ऒ are এʼ and ওʼ |
| Gujarati | short ऎ and ऒ are એʼ and ઓʼ |
| Gurmukhi | ष is ਸ਼² (श is ਸ਼); ऋ is ਰਿʼ, and ॠ ऌ ॡ likewise |
| Takri | ष is the letter of ख with ²; ऋ ॠ ऌ ॡ and ँ have ʼ |
| Bhaiksuki | ळ is the letter of ल with ²; ॡ is that of ऌ with ʼ |
| Dogra, Kaithi, Nandinagari, Siddham | the vocalic letters that the script lacks have ʼ |
| Dogra, Modi, Nandinagari, Thai | ँ is the anusvara with ʼ |
| Thai | jihvamuliya and upadhmaniya are หํ² and ผํ² |

Without the signs, a letter is read as it usually sounds: ব is ब. The sign comes between the virama
and the next consonant, so व्य in Bengali, ব্²য, does not form a conjunct.

The order is in `src/modules/script_converter/superscripts.rs`, the letters are in the schemas.
