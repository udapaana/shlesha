//! The letters of each script, checked against the names of the characters in Unicode. Until 0.6.1
//! five scripts could not be converted at all, and others had wrong or missing letters.

use shlesha::Shlesha;

fn check(cases: &[(&str, &str, &str, &str)]) {
    let shlesha = Shlesha::new();
    for (input, from, to, expected) in cases {
        assert_eq!(
            shlesha.transliterate(input, from, to).unwrap(),
            *expected,
            "{input} from {from} to {to}"
        );
    }
}

#[test]
fn words_convert_both_ways() {
    for (devanagari, script, word) in [
        ("धर्म", "malayalam", "ധര്മ"),
        ("कृष्णः", "malayalam", "കൃഷ്ണഃ"),
        ("धर्मक्षेत्रे", "odia", "ଧର୍ମକ୍ଷେତ୍ରେ"),
        ("ओड़िआ", "odia", "ଓଡ଼ିଆ"),
        ("बुद्धं सरणं", "sinhala", "බුද්ධං සරණං"),
        ("धर्मक्षेत्रे", "sinhala", "ධර්මක්ෂේත්රේ"),
        ("लड़का", "gurmukhi", "ਲੜਕਾ"),
        ("शांत", "gurmukhi", "ਸ਼ਾਂਤ"),
        ("धर्मक्षेत्रे कृष्णः १२", "harvard_kyoto", "dharmakSetre kRSNaH 12"),
    ] {
        // ड़ is one token when written as one character, as in the letters with a nukta of ISO
        let devanagari = devanagari.replace("ड\u{93c}", "\u{95c}");
        check(&[
            (&devanagari, "devanagari", script, word),
            (word, script, "devanagari", &devanagari),
        ]);
    }
}

#[test]
fn letters_with_several_forms_are_read() {
    check(&[
        (
            "അവൻ കാൽ അവൾ ധർമ്മം",
            "malayalam",
            "iso15919",
            "avan kāl avaḷ dharmmaṁ",
        ),
        ("സൌ സൗ", "malayalam", "iast", "sau sau"),
        ("ਪੰਜਾਬੀ", "gurmukhi", "iso15919", "paṁjābī"),
        ("\u{a36} \u{a38}\u{a3c}", "gurmukhi", "iast", "śa śa"),
        ("\u{b5c} \u{b21}\u{b3c}", "odia", "iso15919", "ṛa ṛa"),
        ("ශ්\u{200d}රී ඥාන ෧1", "sinhala", "iast", "śrī jñāna 11"),
    ]);
}

#[test]
fn iso_15919_has_the_letters_with_a_nukta() {
    check(&[
        (
            "zamīn paṛhā samaẏa",
            "iso15919",
            "devanagari",
            "\u{95b}मीन् प\u{95d}ा सम\u{95f}",
        ),
        ("ल\u{95c}का", "devanagari", "iso15919", "laṛakā"),
    ]);
}

#[test]
fn digits_survive_from_indic_to_roman() {
    for to in [
        "iast",
        "iso15919",
        "slp1",
        "itrans",
        "harvard_kyoto",
        "velthuis",
        "wx",
    ] {
        check(&[("अ १२०", "devanagari", to, "a 120")]);
    }
    check(&[("అ ౧౨", "telugu", "iast", "a 12")]);
}

#[test]
fn short_names_work_as_source_and_target() {
    for alias in [
        "deva", "bn", "gu", "pa", "kn", "ml", "or", "od", "si", "ta", "te", "iso", "hk",
    ] {
        let shlesha = Shlesha::new();
        let word = shlesha.transliterate("नमः", "devanagari", alias).unwrap();
        check(&[(&word, alias, "devanagari", "नमः")]);
    }
}

#[test]
fn letters_are_those_of_the_script() {
    for (script, dharma, deva, kam, retroflex) in [
        ("bengali", "ধর্ম", "দেব²", "কং", "টঠডঢণ"),
        ("gujarati", "ધર્મ", "દેવ", "કં", "ટઠડઢણ"),
        ("bhaiksuki", "𑰠𑰨𑰿𑰦", "𑰟𑰸𑰪", "𑰎𑰽", "𑰘𑰙𑰚𑰛𑰜"),
        ("dogra", "𑠜𑠤𑠹𑠢", "𑠛𑠳𑠦", "𑠊𑠷", "𑠔𑠕𑠖𑠗𑠘"),
        ("kaithi", "𑂡𑂩𑂹𑂧", "𑂠𑂵𑂫", "𑂍𑂁", "𑂗𑂘𑂙𑂛𑂝"),
        ("modi", "𑘠𑘨𑘿𑘦", "𑘟𑘹𑘪", "𑘎𑘽", "𑘘𑘙𑘚𑘛𑘜"),
        ("nandinagari", "𑧀𑧈𑧠𑧆", "𑦿𑧚𑧊", "𑦮𑧞", "𑦸𑦹𑦺𑦻𑦼"),
        ("newa", "𑐢𑐬𑑂𑐩", "𑐡𑐾𑐰", "𑐎𑑄", "𑐚𑐛𑐜𑐝𑐞"),
        ("sharada", "𑆣𑆫𑇀𑆩", "𑆢𑆼𑆮", "𑆑𑆁", "𑆛𑆜𑆝𑆞𑆟"),
        ("siddham", "𑖠𑖨𑖿𑖦", "𑖟𑖸𑖪", "𑖎𑖽", "𑖘𑖙𑖚𑖛𑖜"),
        ("takri", "𑚜𑚤𑚶𑚢", "𑚛𑚲𑚦", "𑚊𑚫", "𑚔𑚕𑚖𑚗𑚘"),
        ("thai", "ธรฺม", "เทว", "กํ", "ฏฐฑฒณ"),
        ("wx", "Xarma", "xeva", "kaM", "taTadaDaNa"),
    ] {
        check(&[
            ("धर्म", "devanagari", script, dharma),
            (dharma, script, "devanagari", "धर्म"),
            ("देव", "devanagari", script, deva),
            ("कं", "devanagari", script, kam),
            (kam, script, "devanagari", "कं"),
            ("टठडढण", "devanagari", script, retroflex),
            (retroflex, script, "devanagari", "टठडढण"),
        ]);
    }
}

#[test]
fn every_script_reads_back_what_it_writes() {
    let shlesha = Shlesha::new();
    let text = "कखगघङ चछजझञ टठडढण तथदधन पफबभम यरलशसह अ आ इ ई उ ऊ ए ऐ ओ औ का कि की कु कू के कै को कौ क् \
                धर्मे ज्ञानं रामः १२३";
    for script in shlesha.list_supported_scripts() {
        let written = shlesha.transliterate(text, "devanagari", &script).unwrap();
        let back = shlesha
            .transliterate(&written, &script, "devanagari")
            .unwrap();
        assert!(!written.contains('['), "{script}: {written}");
        assert_eq!(back, text, "{script}: {written}");
    }
}

#[test]
fn thai_writes_some_vowels_before_their_consonant() {
    for (devanagari, thai) in [
        ("के", "เก"),
        ("कै", "ไก"),
        ("को", "โก"),
        ("कौ", "เกา"),
        ("क्षेत्रे", "กฺเษตฺเร"),
        ("कए", "กเอ"),
    ] {
        check(&[
            (devanagari, "devanagari", "thai", thai),
            (thai, "thai", "devanagari", devanagari),
        ]);
    }
}

#[test]
fn roman_schemes_have_avagraha_and_candrabindu() {
    for (scheme, text) in [
        ("itrans", "ka.N .a"),
        ("velthuis", "ka~m .a"),
        ("wx", "kaz Z"),
        ("slp1", "ka~ `"),
        ("kolkata", "kam̐ '"),
    ] {
        check(&[
            ("कँ ऽ", "devanagari", scheme, text),
            (text, scheme, "devanagari", "कँ ऽ"),
        ]);
    }
}

#[test]
fn nothing_is_lost_from_indic_to_roman() {
    check(&[
        ("ಧರ್ಮಕ್ಷೇತ್ರ ಜ್ಞಾನ", "kannada", "iast", "dharmakṣetra jñāna"),
        ("ಜ್ಞಾನ", "kannada", "devanagari", "ज्ञान"),
        ("𑇄 𑆑", "sharada", "iast", "[OmSymbol] ka"),
    ]);
}

/// Accented verses of the Rigveda, the Taittiriya Samhita and the Purusha Sukta
#[test]
fn vedic_text_reads_back_from_every_script() {
    let shlesha = Shlesha::new();
    let verses = [
        "अ॒ग्निमी॑ळे पु॒रोहि॑तं य॒ज्ञस्य॑ दे॒वमृ॒त्विज॑म् । होता॑रं रत्न॒धात॑मम् ॥",
        "नम॑स्ते रुद्र म॒न्यव॑ उ॒तोत॒ इष॑वे॒ नमः॑ । नम॑स्ते अस्तु॒ धन्व॑ने बा॒हुभ्या॑मु॒त ते॒ नमः॑ ॥",
        "ग॒णानां᳚ त्वा ग॒णप॑तिꣳ हवामहे क॒विं क॑वी॒नामु॑प॒मश्र॑वस्तमम्",
        "स॒हस्र॑शीर्षा॒ पुरु॑षः । स॒ह॒स्रा॒क्षः स॒हस्र॑पात् । स भूमिं॑ वि॒श्वतो॑ वृ॒त्वा",
        "अहीꣴ॑श्च॒ सर्वा᳚ञ्ज॒म्भय॒न्थ्सर्वा᳚श्च यातुधा॒न्यः॑ । य॒ज्ञा॒ना॒ꣳ॒ रसः॑",
        "पि॒तॄन् कॢ॒प्तं सो॑ऽब्रवीत् अ॒हं दे॒वाँ अ॒प्स्व१॒॑न्तः क्व॑ स्यः॒॑ क्व",
    ]
    .join("\n");
    let mut wrong = Vec::new();
    for script in shlesha.list_supported_scripts() {
        let written = shlesha
            .transliterate(&verses, "devanagari", &script)
            .unwrap();
        let back = shlesha
            .transliterate(&written, &script, "devanagari")
            .unwrap();
        for (back, expected) in back.lines().zip(verses.lines()) {
            if back != expected {
                wrong.push(format!("{script}: {back}, not {expected}"));
            }
        }
        assert_eq!(back.lines().count(), verses.lines().count(), "{script}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The anusvara of the Taittiriyas has two signs, and each stands on the line with an accent of its own
#[test]
fn the_anusvara_of_the_taittiriyas_keeps_its_two_signs() {
    check(&[
        ("अहीꣴ॑श्च॒", "devanagari", "baraha", "ahI(gg)#Scaq"),
        ("ना॒ꣳ॒ रसः॑", "devanagari", "baraha", "nAq(gm)q rasa#H"),
        ("अहीꣴ॑श्च॒", "devanagari", "telugu", "అహీꣴ॑శ్చ॒"),
        ("देवाँ", "devanagari", "baraha", "dEvA~M"),
    ]);
}

#[test]
fn an_accent_stays_with_its_vowel() {
    check(&[
        ("रो॑ऽती", "devanagari", "slp1", "ro/`tI"),
        ("ro/`tI", "slp1", "devanagari", "रो॑ऽती"),
        ("स्यः॒॑", "devanagari", "slp1", "sya\\/H"),
        ("sya\\/H", "slp1", "devanagari", "स्यः॒॑"),
        ("अ॒ग्निम्", "devanagari", "slp1", "a\\gnim"),
        ("a\\\\gnim", "slp1", "devanagari", "अ॒ग्निम्"),
        ("क᳛", "devanagari", "grantha", "𑌕᳛"),
        ("अहं", "devanagari", "thai", "อหํ"),
        ("อหํ", "thai", "devanagari", "अहं"),
        ("अग्निर्हि", "devanagari", "tamil", "அக்³நிர்ஹி"),
        ("கர்ம கரி க்ருʼ", "tamil", "devanagari", "कर्म करि कृ"),
    ]);
}

/// The superscript stands after the vowel sign, not between it and its consonant
#[test]
fn tamil_superscripts_stand_after_the_vowel_sign() {
    let signs = "ग गा गि गी गु गू गृ गॄ गॢ गॣ गॆ गे गै गॊ गो गौ ग् गं गः गी॒ गां॑";
    let tamil = "க³ கா³ கி³ கீ³ கு³ கூ³ க்³ருʼ க்³ரூʼ க்³லுʼ க்³லூʼ கெ³ கே³ கை³ கொ³ கோ³ கௌ³ க்³ கஂ³ \
                 க³ஃ கீ॒³ காஂ॑³";
    check(&[
        (signs, "devanagari", "tamil", tamil),
        (tamil, "tamil", "devanagari", signs),
        ("भगवद्गीता", "devanagari", "tamil", "ப⁴க³வத்³கீ³தா"),
        ("ப⁴க³வத்³கீ³தா", "tamil", "iast", "bhagavadgītā"),
        (
            "खिछिठिथिफि घिझिढिधिभि डिदिबि",
            "devanagari",
            "tamil",
            "கி²சி²டி²தி²பி² கி⁴ஜி²டி⁴தி⁴பி⁴ டி³தி³பி³",
        ),
        // As it was written until 0.7.0
        ("க³ீதா ப³ுத³்த⁴ிஃ", "tamil", "devanagari", "गीता बुद्धिः"),
        // As it was written in 0.7.1
        ("க³ஂ கீ³॒ கா³ஂ॑ ப்³ருʼஂ", "tamil", "devanagari", "गं गी॒ गां॑ बृं"),
        // Not with a consonant that has no such letter
        ("மா² 5²", "tamil", "iast", "mā² 5²"),
    ]);
}

#[test]
fn sounds_that_share_a_letter_are_told_apart() {
    for (devanagari, script, word) in [
        ("देवः विष्णु बीज", "bengali", "দেবঃ² বি²ষ্ণু বীজ"),
        ("कॊ को", "gujarati", "કોʼ કો"),
        (
            "विष्णु शिव षष्ठी ऋषि रिपु कृ क्रि",
            "gurmukhi",
            "ਵਿਸ਼੍²ਣੁ ਸ਼ਿਵ ਸ਼²ਸ਼੍²ਠੀ ਰਿʼਸ਼ਿ² ਰਿਪੁ ਕ੍ਰਿʼ ਕ੍ਰਿ",
        ),
        ("षि खि ऋ रि", "takri", "𑚋𑚮² 𑚋𑚮 𑚤𑚮ʼ 𑚤𑚮"),
        ("ळि लि", "bhaiksuki", "𑰩𑰰² 𑰩𑰰"),
        ("देवाँ देवां", "modi", "𑘟𑘹𑘪𑘰𑘽ʼ 𑘟𑘹𑘪𑘰𑘽"),
        ("हं हँ", "thai", "หํ หํʼ"),
        ("विं वाँ व॒", "bengali", "বিং² বাঁ² ব॒²"),
        ("षः बृं", "gurmukhi", "ਸ਼ਃ² ਬ੍ਰਿਂʼ"),
        ("बृं ब्रिँ बृँ", "takri", "𑚠𑚶𑚤𑚮𑚫ʼ 𑚠𑚶𑚤𑚮𑚫ʼʼ 𑚠𑚶𑚤𑚮𑚫ʼʼʼ"),
    ] {
        check(&[
            (devanagari, "devanagari", script, word),
            (word, script, "devanagari", devanagari),
        ]);
    }
    // As it was written in 0.7.1
    check(&[
        ("বি²ং ব²ঃ বা²ঁ ব²॒", "bengali", "devanagari", "विं वः वाँ व॒"),
        ("ਸ਼²ਃ ਬ੍ਰਿʼਂ", "gurmukhi", "devanagari", "षः बृं"),
        ("𑚠𑚶𑚤𑚮ʼ𑚫 𑚊𑚫ʼ", "takri", "devanagari", "बृं कँ"),
    ]);
    // Text without the signs reads as before
    check(&[
        ("দেবঃ", "bengali", "devanagari", "देबः"),
        ("ਕ੍ਰਿ", "gurmukhi", "devanagari", "क्रि"),
    ]);
}

#[test]
fn letters_with_a_nukta_are_written_with_letters() {
    // क़ ख़ ग़ ज़ ड़ ढ़ फ़ य़ as single characters, as they come back
    let devanagari = "\u{958} \u{959} \u{95a} \u{95b} \u{95c} \u{95d} \u{95e} \u{95f}";
    for (script, letters) in [
        ("iast", "qa ḵa ġa za r̤a r̤ha fa ẏa"),
        ("kolkata", "qa ḵa ġa za r̤a r̤ha fa ẏa"),
        ("slp1", "k0a K0a g0a j0a q0a Q0a P0a y0a"),
        ("harvard_kyoto", "kxa khxa gxa jxa Dxa Dhxa phxa yxa"),
        ("velthuis", "qa .kha .ga za Ra Rha fa .ya"),
        ("wx", "kZa KZa gZa jZa dZa DZa PZa yZa"),
        ("itrans", "qa Ka Ga za .Da .Dha fa Ya"),
        ("tamil", "கʼ க²ʼ க³ʼ ஜʼ ட³ʼ ட⁴ʼ ப²ʼ யʼ"),
        ("malayalam", "ക² ഖ² ഗ² ജ² ഡ² ഢ² ഫ² യ²"),
        ("modi", "𑘎² 𑘏² 𑘐² 𑘕² 𑘚² 𑘛² 𑘣² 𑘧²"),
    ] {
        check(&[
            (devanagari, "devanagari", script, letters),
            (letters, script, "devanagari", devanagari),
        ]);
    }
    check(&[("प\u{95d}ना", "devanagari", "iast", "par̤hanā")]);
}

#[test]
fn letters_that_would_read_as_another_are_kept_apart() {
    for (devanagari, script, roman) in [
        ("प्रउगम्", "iast", "pra:ugam"),
        ("क्ह ख", "iast", "k:ha kha"),
        ("क्ह ख", "iso15919", "k:ha kha"),
        ("स्ह श", "itrans", "s:ha sha"),
        ("र्ऋ रृ", "iast", "r:ṛ rṛ"),
        ("क्ऌ कॢ", "iast", "k:ḷ kḷ"),
        ("ल्ऋ लृ ऌ", "harvard_kyoto", "l::R l:R lR"),
        ("ळ्ळि ळ्ळ ऌ", "itrans", "LL:i LLa LLi"),
        ("ओ१ ऒ", "slp1", "o:1 o1"),
        ("अ॒॒", "baraha", "aq:q"),
        ("अ॒॒", "slp1", "a\\:\\"),
        ("अ॒ँ अँ॒", "iast", "a̱:m̐ a̱m̐"),
        ("र्ऋ रृ", "tamil", "ர்\u{200c}ருʼ ர்ருʼ"),
        ("र्ऋ रृ", "thai", "รฺ\u{200c}ฤ รฺฤ"),
        // A full stop and a letter, where the two are another letter
        (
            "१.गणेश १.खण्ड १.च",
            "velthuis",
            "1.:ga.ne\"sa 1.:kha.n.da 1.ca",
        ),
        ("राम.अ राम. अ", "itrans", "raama.:a raama. a"),
        ("(ग्म्) ꣳ (ग्ग्) ꣴ", "iast", "(:gm) (gm) (:gg) (gg)"),
        // A colon or a non-joiner of the text itself
        ("अ:इ राम:", "iast", "a::i rāma:"),
        ("र्\u{200c}ऋ", "tamil", "ர்\u{200c}\u{200c}ருʼ"),
    ] {
        check(&[
            (devanagari, "devanagari", script, roman),
            (roman, script, "devanagari", devanagari),
        ]);
    }
    // Versions up to 0.6.1 wrote an anudatta of SLP1 as two characters
    check(&[("a\\\\", "slp1", "devanagari", "अ॒")]);
}

#[test]
fn iast_and_iso_15919_read_each_others_letters_and_the_double_line() {
    check(&[
        ("viṣṇō̎ḥ", "iso15919", "devanagari", "विष्णोः᳚"),
        ("ma̠yūkhai̎ḥ", "iast", "devanagari", "म॒यूखैः᳚"),
        ("kr̥ṣṇēna dēvō", "iast", "devanagari", "कृष्णेन देवो"),
    ]);
}

#[test]
fn long_runs_of_separators_take_linear_time() {
    let shlesha = Shlesha::new();
    let start = std::time::Instant::now();
    for (character, target) in [(":", "iast"), ("\u{200c}", "tamil")] {
        for end in ["", "क", "इ"] {
            let text = format!("क{}{end}", character.repeat(200_000));
            let output = shlesha.transliterate(&text, "devanagari", target).unwrap();
            let back = shlesha
                .transliterate(&output, target, "devanagari")
                .unwrap();
            assert!(back == text);
        }
    }
    assert!(start.elapsed().as_secs() < 20);
}

#[test]
fn words_of_other_languages_get_no_separators() {
    for scheme in ["iast", "itrans", "velthuis", "baraha", "harvard_kyoto"] {
        check(&[(
            "Show Chapter a.out x@avi.com http://g.co",
            "devanagari",
            scheme,
            "Show Chapter a.out x@avi.com http://g.co",
        )]);
    }
}

/// A converter written outside the crate has only the methods of 0.7.1
#[test]
fn a_converter_of_ones_own_needs_no_separators() {
    use shlesha::modules::hub::{AlphabetToken, HubToken, HubTokenSequence};
    use shlesha::modules::script_converter::{TokenConverter, TokenConverterRegistry};
    struct Own;
    impl TokenConverter for Own {
        fn string_to_tokens(&self, input: &str) -> HubTokenSequence {
            vec![HubToken::Alphabet(AlphabetToken::ConsonantK); input.len()]
        }
        fn tokens_to_string(&self, tokens: &HubTokenSequence) -> String {
            "k".repeat(tokens.len())
        }
        fn script_name(&self) -> &'static str {
            "own"
        }
        fn is_alphabet(&self) -> bool {
            true
        }
    }
    let mut registry = TokenConverterRegistry::new();
    registry.register_converter(Box::new(Own));
    let tokens = registry.convert_to_tokens("own", "ab").unwrap();
    assert_eq!(registry.convert_from_tokens("own", &tokens).unwrap(), "kk");
}
