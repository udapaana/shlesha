use handlebars::Handlebars;
use rustc_hash::FxHashMap;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(serde::Deserialize, Debug, Clone)]
struct ScriptMetadata {
    name: String,
    #[allow(dead_code)]
    script_type: String,
    #[allow(dead_code)]
    has_implicit_a: bool,
    aliases: Option<Vec<String>>,
}

#[derive(serde::Deserialize, Debug, Clone)]
struct TokenMappings {
    vowels: Option<FxHashMap<String, TokenMapping>>, // "VowelA" -> ["a", "A"] or "VowelA" -> "a"
    consonants: Option<FxHashMap<String, TokenMapping>>, // "ConsonantK" -> ["k", "K"]
    vowel_signs: Option<FxHashMap<String, TokenMapping>>, // For abugida scripts
    marks: Option<FxHashMap<String, TokenMapping>>,  // "MarkAnusvara" -> ["M", "ṁ"]
    digits: Option<FxHashMap<String, TokenMapping>>, // "Digit0" -> "0"
    special: Option<FxHashMap<String, TokenMapping>>, // "SpecialKs" -> ["kS", "kṣ"]
    extended: Option<FxHashMap<String, TokenMapping>>, // "ExtendedQ" -> "q"
    vedic: Option<FxHashMap<String, TokenMapping>>,  // "MarkUdatta" -> "॑"
}

// Support both single string and array of strings for flexibility
#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(untagged)]
enum TokenMapping {
    Single(String),        // "a"
    Multiple(Vec<String>), // ["a", "A"]
}

#[derive(serde::Deserialize, Debug, Clone)]
struct CodegenConfig {
    #[allow(dead_code)]
    processor_type: String,
}

#[derive(serde::Deserialize, Debug, Clone)]
struct ScriptSchema {
    metadata: ScriptMetadata,
    target: Option<String>, // "alphabet_tokens" or "abugida_tokens" (optional for legacy schemas)
    mappings: TokenMappings,
    /// Spellings for sounds without a letter of their own: written, but not read as that token
    output_only: Option<BTreeMap<String, String>>,
    #[allow(dead_code)]
    codegen: Option<CodegenConfig>,
}

// Convert TokenMapping mappings to legacy String mappings for compatibility
fn main() {
    println!("cargo:rerun-if-changed=schemas/");
    println!("cargo:rerun-if-changed=templates/");

    if let Err(e) = generate_tokens_from_schemas() {
        println!("cargo:warning=Failed to generate tokens: {e}");
    }

    if let Err(e) = generate_schema_based_converters() {
        println!("cargo:warning=Failed to generate schema-based converters: {e}");
    }
}

/// Collect all unique tokens from schemas and generate tokens.rs
fn generate_tokens_from_schemas() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let schemas_dir = Path::new("schemas");

    // Collections for unique tokens
    let mut abugida_vowels = BTreeSet::new();
    let mut abugida_vowel_signs = BTreeSet::new();
    let mut abugida_consonants = BTreeSet::new();
    let mut abugida_marks = BTreeSet::new();
    let mut abugida_special = BTreeSet::new();
    let mut abugida_digits = BTreeSet::new();
    let mut abugida_vedic = BTreeSet::new();

    let mut alphabet_vowels = BTreeSet::new();
    let mut alphabet_consonants = BTreeSet::new();
    let mut alphabet_marks = BTreeSet::new();
    let mut alphabet_special = BTreeSet::new();
    let mut alphabet_digits = BTreeSet::new();
    let mut alphabet_vedic = BTreeSet::new();

    // Process all YAML schemas
    if schemas_dir.exists() {
        for entry in fs::read_dir(schemas_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("yaml") {
                let content = fs::read_to_string(&path)?;
                let schema: ScriptSchema = serde_yaml::from_str(&content)
                    .map_err(|e| format!("Failed to parse YAML schema {}: {e}", path.display()))?;

                // Skip debug schemas
                if schema.metadata.name == "abugida_tokens"
                    || schema.metadata.name == "alphabet_tokens"
                {
                    continue;
                }

                // Skip non-token schemas
                let target = match &schema.target {
                    Some(t) => t,
                    None => continue,
                };

                let is_abugida = target == "abugida_tokens";
                let is_alphabet = target == "alphabet_tokens";

                if !is_abugida && !is_alphabet {
                    continue;
                }

                // Collect tokens from each category
                if let Some(vowels) = &schema.mappings.vowels {
                    for token in vowels.keys() {
                        if is_abugida {
                            abugida_vowels.insert(token.clone());
                        } else {
                            alphabet_vowels.insert(token.clone());
                        }
                    }
                }

                if let Some(vowel_signs) = &schema.mappings.vowel_signs {
                    for token in vowel_signs.keys() {
                        if is_abugida {
                            abugida_vowel_signs.insert(token.clone());
                        }
                    }
                }

                if let Some(consonants) = &schema.mappings.consonants {
                    for token in consonants.keys() {
                        if is_abugida {
                            abugida_consonants.insert(token.clone());
                        } else {
                            alphabet_consonants.insert(token.clone());
                        }
                    }
                }

                if let Some(marks) = &schema.mappings.marks {
                    for token in marks.keys() {
                        if is_abugida {
                            abugida_marks.insert(token.clone());
                        } else {
                            alphabet_marks.insert(token.clone());
                        }
                    }
                }

                if let Some(special) = &schema.mappings.special {
                    for token in special.keys() {
                        if is_abugida {
                            abugida_special.insert(token.clone());
                        } else {
                            alphabet_special.insert(token.clone());
                        }
                    }
                }

                if let Some(digits) = &schema.mappings.digits {
                    for token in digits.keys() {
                        if is_abugida {
                            abugida_digits.insert(token.clone());
                        } else {
                            alphabet_digits.insert(token.clone());
                        }
                    }
                }

                if let Some(vedic) = &schema.mappings.vedic {
                    for token in vedic.keys() {
                        if is_abugida {
                            abugida_vedic.insert(token.clone());
                        } else {
                            alphabet_vedic.insert(token.clone());
                        }
                    }
                }
            }
        }
    }

    // Generate tokens.rs using template
    let mut handlebars = Handlebars::new();
    handlebars.set_strict_mode(false);
    handlebars.register_escape_fn(handlebars::no_escape);
    handlebars.register_template_file("tokens", "templates/tokens.hbs")?;

    // Generate vowel to sign mappings
    let mut vowel_to_sign_mappings = Vec::new();
    for vowel in &abugida_vowels {
        if vowel == "VowelA" {
            continue; // No sign for short 'a'
        }
        // Extract the vowel suffix (e.g., "Aa" from "VowelAa")
        if let Some(suffix) = vowel.strip_prefix("Vowel") {
            let sign_name = format!("VowelSign{}", suffix);
            if abugida_vowel_signs.contains(&sign_name) {
                vowel_to_sign_mappings.push(json!({
                    "vowel": vowel,
                    "sign": sign_name,
                }));
            }
        }
    }

    // Generate same sound mappings (tokens with same name exist in both systems)
    let mut same_sound_mappings = Vec::new();
    let mut abugida_to_alphabet_mappings = Vec::new();
    let mut alphabet_to_abugida_mappings = Vec::new();

    // Collect all abugida tokens
    let all_abugida_tokens: Vec<_> = abugida_vowels
        .iter()
        .chain(abugida_consonants.iter())
        .chain(abugida_marks.iter())
        .chain(abugida_special.iter())
        .chain(abugida_vedic.iter())
        .chain(abugida_digits.iter())
        .collect();

    // Collect all alphabet tokens
    let all_alphabet_tokens: Vec<_> = alphabet_vowels
        .iter()
        .chain(alphabet_consonants.iter())
        .chain(alphabet_marks.iter())
        .chain(alphabet_special.iter())
        .chain(alphabet_vedic.iter())
        .chain(alphabet_digits.iter())
        .collect();

    // Generate direct mappings where token names match
    for abugida_token in &all_abugida_tokens {
        if all_alphabet_tokens.iter().any(|a| a == abugida_token) {
            same_sound_mappings.push(json!({
                "abugida": abugida_token,
                "alphabet": abugida_token,
            }));
            abugida_to_alphabet_mappings.push(json!({
                "from": abugida_token,
                "to": abugida_token,
            }));
        }
    }

    // Generate reverse mappings
    for alphabet_token in &all_alphabet_tokens {
        if all_abugida_tokens.iter().any(|a| a == alphabet_token) {
            alphabet_to_abugida_mappings.push(json!({
                "from": alphabet_token,
                "to": alphabet_token,
            }));
        }
    }

    // Add vowel sign to vowel mappings
    for sign in &abugida_vowel_signs {
        // Extract the vowel part from VowelSignXxx
        if let Some(vowel_suffix) = sign.strip_prefix("VowelSign") {
            let vowel_name = format!("Vowel{}", vowel_suffix);
            if alphabet_vowels.contains(&vowel_name) {
                abugida_to_alphabet_mappings.push(json!({
                    "from": sign,
                    "to": vowel_name,
                }));
            }
        }
    }

    // Handle special cases where tokens don't exist in one system
    // These could be read from schema files in the future
    let special_mappings = vec![
        // If alphabet doesn't have long e/o, they still map to themselves for preservation
        ("VowelEe", "VowelEe"),
        ("VowelOo", "VowelOo"),
        // Vocalic L often doesn't exist in many scripts
        ("VowelL", "VowelL"),
        ("VowelLl", "VowelLl"),
    ];

    for (abugida, alphabet) in special_mappings {
        if (abugida_vowels.contains(abugida) || abugida_marks.contains(abugida))
            && !alphabet_vowels.contains(alphabet)
            && !alphabet_marks.contains(alphabet)
        {
            // This token exists in abugida but not alphabet - it will be preserved as-is
            abugida_to_alphabet_mappings.push(json!({
                "from": abugida,
                "to": abugida,  // Map to itself for preservation
            }));
        }
    }

    // Every name once, for the numbers of the tokens
    // In the order of the enums, so that the number of a token is its discriminant
    let all_abugida: Vec<_> = (abugida_vowels.iter())
        .chain(&abugida_vowel_signs)
        .chain(&abugida_consonants)
        .chain(&abugida_marks)
        .chain(&abugida_special)
        .chain(&abugida_vedic)
        .chain(&abugida_digits)
        .collect();

    let template_data = json!({
        "all_abugida": all_abugida,
        "all_alphabet": all_alphabet_tokens,
        "abugida_vowels": abugida_vowels.into_iter().collect::<Vec<_>>(),
        "abugida_vowel_signs": abugida_vowel_signs.into_iter().collect::<Vec<_>>(),
        "abugida_consonants": abugida_consonants.into_iter().collect::<Vec<_>>(),
        "abugida_marks": abugida_marks.into_iter().collect::<Vec<_>>(),
        "abugida_special": abugida_special.into_iter().collect::<Vec<_>>(),
        "abugida_vedic": abugida_vedic.into_iter().collect::<Vec<_>>(),
        "abugida_digits": abugida_digits.into_iter().collect::<Vec<_>>(),
        "alphabet_vowels": alphabet_vowels.into_iter().collect::<Vec<_>>(),
        "alphabet_consonants": alphabet_consonants.into_iter().collect::<Vec<_>>(),
        "alphabet_marks": alphabet_marks.into_iter().collect::<Vec<_>>(),
        "alphabet_special": alphabet_special.into_iter().collect::<Vec<_>>(),
        "alphabet_vedic": alphabet_vedic.into_iter().collect::<Vec<_>>(),
        "alphabet_digits": alphabet_digits.into_iter().collect::<Vec<_>>(),
        "vowel_to_sign_mappings": vowel_to_sign_mappings,
        "same_sound_mappings": same_sound_mappings,
        "abugida_to_alphabet_mappings": abugida_to_alphabet_mappings,
        "alphabet_to_abugida_mappings": alphabet_to_abugida_mappings,
    });

    let tokens_code = handlebars.render("tokens", &template_data)?;
    fs::write(out_dir.join("tokens_generated.rs"), tokens_code)?;

    Ok(())
}

fn generate_schema_based_converters() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let schemas_dir = Path::new("schemas");

    // Initialize Handlebars template engine - token-based only!
    let mut handlebars = Handlebars::new();
    handlebars.set_strict_mode(false);
    handlebars.register_escape_fn(handlebars::no_escape);
    handlebars.register_template_file(
        "token_based_converter",
        "templates/token_based_converter.hbs",
    )?;

    // Register helper functions for templates
    handlebars.register_helper("uppercase", Box::new(uppercase_helper));
    handlebars.register_helper("escape", Box::new(escape_helper));

    let mut generated_code = String::new();
    let mut converter_registrations = Vec::new();
    let mut schemas = Vec::new();

    // Add header with all necessary imports once
    generated_code.push_str(
        r#"
// Auto-generated converters from TOML/YAML schemas
// DO NOT EDIT - Generated by build.rs at compile time

#[allow(unused_imports)]
#[allow(unreachable_patterns)]
#[allow(dead_code)]
#[allow(clippy::new_without_default)]
#[allow(clippy::clone_on_copy)]
#[allow(clippy::match_like_matches_macro)]
#[allow(clippy::duplicated_attributes)]

use once_cell::sync::Lazy;
use crate::modules::hub::HubFormat;
use crate::modules::hub::tokens::{AbugidaToken, AlphabetToken, HubToken, HubTokenSequence};
use aho_corasick::AhoCorasick;

"#,
    );

    // Process YAML schemas
    if schemas_dir.exists() {
        for entry in fs::read_dir(schemas_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("yaml") {
                println!("cargo:rerun-if-changed={}", path.display());

                let content = fs::read_to_string(&path)?;
                let schema: ScriptSchema = serde_yaml::from_str(&content)
                    .map_err(|e| format!("Failed to parse YAML schema {}: {e}", path.display()))?;

                // Add schema to collection for Hub generation
                schemas.push(schema.clone());

                // Only process token-based schemas
                if let Some(ref target) = schema.target {
                    if target != "alphabet_tokens" && target != "abugida_tokens" {
                        continue; // Skip non-token schemas
                    }
                } else {
                    continue; // Skip schemas without target
                }

                let converter_code =
                    generate_token_based_converter(&handlebars, &schema).map_err(|e| {
                        format!(
                            "Failed to generate converter for {}: {e}",
                            schema.metadata.name
                        )
                    })?;
                generated_code.push_str(&converter_code);

                // Only register token-based converters!
                if let Some(ref target) = schema.target {
                    if target == "alphabet_tokens" || target == "abugida_tokens" {
                        converter_registrations.push(format!(
                            "{}Converter",
                            capitalize_first(&schema.metadata.name)
                        ));
                    }
                }

                // No more Roman → Devanagari converters - everything goes through tokens!
            }
        }
    }

    // Hub converter is no longer needed - using trait_based_converter instead

    // Generate token-based converter registry with aliases
    let token_registrations = converter_registrations
        .iter()
        .map(|name| format!("        Box::new({name}::new()),"))
        .collect::<Vec<_>>()
        .join("\n");

    // Generate registration with aliases
    let token_registrations_with_aliases = schemas
        .iter()
        .filter_map(|schema| {
            let converter_name = format!("{}Converter", capitalize_first(&schema.metadata.name));

            if converter_registrations.contains(&converter_name) {
                let aliases = schema
                    .metadata
                    .aliases
                    .as_ref()
                    .map(|aliases| {
                        aliases
                            .iter()
                            .map(|alias| format!("\"{alias}\".to_string()"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();

                Some(format!(
                    "        (Box::new({converter_name}::new()), vec![{aliases}]),"
                ))
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    generated_code.push_str(&format!(r#"
/// Register token-based converters
pub fn register_schema_generated_converters(_registry: &mut crate::modules::script_converter::ScriptConverterRegistry) {{
    // Old string-based registration system has been removed
    // Token-based converters are managed separately
}}

/// Get all token-based converters (legacy)
pub fn register_token_converters() -> Vec<Box<dyn crate::modules::script_converter::TokenConverter>> {{
    vec![
{token_registrations}
    ]
}}

/// Get all token-based converters with their aliases
pub fn register_token_converters_with_aliases() -> Vec<(Box<dyn crate::modules::script_converter::TokenConverter>, Vec<String>)> {{
    vec![
{token_registrations_with_aliases}
    ]
}}
"#));

    // Generate script type helper functions
    let mut brahmic_scripts = Vec::new();
    let mut roman_scripts = Vec::new();

    for schema in &schemas {
        match schema.metadata.script_type.as_str() {
            "brahmic" => {
                brahmic_scripts.push(format!("\"{}\"", schema.metadata.name.to_lowercase()));
                if let Some(aliases) = &schema.metadata.aliases {
                    for alias in aliases {
                        brahmic_scripts.push(format!("\"{}\"", alias.to_lowercase()));
                    }
                }
            }
            "roman" => {
                roman_scripts.push(format!("\"{}\"", schema.metadata.name.to_lowercase()));
                if let Some(aliases) = &schema.metadata.aliases {
                    for alias in aliases {
                        roman_scripts.push(format!("\"{}\"", alias.to_lowercase()));
                    }
                }
            }
            _ => {}
        }
    }

    let script_helpers = format!(
        r#"
/// The name in lowercase, borrowed when it already is
fn lowercase(script: &str) -> std::borrow::Cow<'_, str> {{
    if script.bytes().all(|byte| byte.is_ascii() && !byte.is_ascii_uppercase()) {{
        script.into()
    }} else {{
        script.to_lowercase().into()
    }}
}}

/// Check if a script is an Indic/Brahmic script
pub fn is_indic_script(script: &str) -> bool {{
    matches!(
        lowercase(script).as_ref(),
        {}
    )
}}

/// Check if a script is a Roman script
pub fn is_roman_script(script: &str) -> bool {{
    matches!(
        lowercase(script).as_ref(),
        {}
    )
}}
"#,
        brahmic_scripts.join("\n            | "),
        roman_scripts.join("\n            | ")
    );

    generated_code.push_str(&script_helpers);

    // Write generated code
    fs::write(out_dir.join("schema_generated.rs"), generated_code)?;
    Ok(())
}

fn capitalize_first(s: &str) -> String {
    // Convert kebab-case and snake_case to PascalCase
    s.split(&['-', '_'][..])
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect()
}

fn escape_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

// Handlebars helper functions
fn uppercase_helper(
    h: &handlebars::Helper,
    _: &handlebars::Handlebars,
    _: &handlebars::Context,
    _rc: &mut handlebars::RenderContext,
    out: &mut dyn handlebars::Output,
) -> handlebars::HelperResult {
    let param = h.param(0).unwrap().value().as_str().unwrap();
    out.write(&param.to_uppercase())?;
    Ok(())
}

fn escape_helper(
    h: &handlebars::Helper,
    _: &handlebars::Handlebars,
    _: &handlebars::Context,
    _rc: &mut handlebars::RenderContext,
    out: &mut dyn handlebars::Output,
) -> handlebars::HelperResult {
    let param = h.param(0).unwrap().value().as_str().unwrap();
    out.write(&escape_string(param))?;
    Ok(())
}

fn generate_token_based_converter(
    handlebars: &Handlebars,
    schema: &ScriptSchema,
) -> Result<String, Box<dyn std::error::Error>> {
    let script_name = &schema.metadata.name;
    let struct_name = format!("{}Converter", capitalize_first(script_name));
    let is_alphabet = schema.target.as_deref() == Some("alphabet_tokens");

    // Collect all mappings with their categories
    let mut mappings = Vec::new();

    if let Some(ref vowels) = schema.mappings.vowels {
        let entries: Vec<_> = vowels
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                // Debug output to understand the issue
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Vowels",
            "entries": entries
        }));
    }

    if let Some(ref consonants) = schema.mappings.consonants {
        let entries: Vec<_> = consonants
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Consonants",
            "entries": entries
        }));
    }

    if let Some(ref vowel_signs) = schema.mappings.vowel_signs {
        let entries: Vec<_> = vowel_signs
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Vowel Signs",
            "entries": entries
        }));
    }

    if let Some(ref marks) = schema.mappings.marks {
        let entries: Vec<_> = marks
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Marks",
            "entries": entries
        }));
    }

    if let Some(ref special) = schema.mappings.special {
        let entries: Vec<_> = special
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Special",
            "entries": entries
        }));
    }

    if let Some(ref extended) = schema.mappings.extended {
        let entries: Vec<_> = extended
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Extended",
            "entries": entries
        }));
    }

    if let Some(ref vedic) = schema.mappings.vedic {
        let entries: Vec<_> = vedic
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Vedic",
            "entries": entries
        }));
    }

    if let Some(ref digits) = schema.mappings.digits {
        let entries: Vec<_> = digits
            .iter()
            .map(|(token, mapping)| {
                let (preferred, all_inputs) = match mapping {
                    TokenMapping::Single(s) => (s.clone(), vec![s.clone()]),
                    TokenMapping::Multiple(v) => (v[0].clone(), v.clone()),
                };
                json!({
                    "token": token,
                    "preferred": preferred,
                    "all_inputs": all_inputs
                })
            })
            .collect();
        mappings.push(json!({
            "category": "Digits",
            "entries": entries
        }));
    }

    if let Some(ref output_only) = schema.output_only {
        let entries: Vec<_> = output_only
            .iter()
            .map(|(token, spelling)| {
                json!({ "token": token, "preferred": spelling, "all_inputs": [] })
            })
            .collect();
        mappings.push(json!({
            "category": "Output only",
            "entries": entries
        }));
    }

    // Check if there are multi-character mappings
    let has_multi_char_mappings = schema
        .mappings
        .vowels
        .as_ref()
        .map(|m| m.keys().any(|k| k.len() > 1))
        .unwrap_or(false)
        || schema
            .mappings
            .consonants
            .as_ref()
            .map(|m| m.keys().any(|k| k.len() > 1))
            .unwrap_or(false)
        || schema
            .mappings
            .special
            .as_ref()
            .map(|m| m.keys().any(|k| k.len() > 1))
            .unwrap_or(false);

    let template_data = json!({
        "struct_name": struct_name,
        "script_name": script_name,
        "is_alphabet": is_alphabet,
        "target_type": schema.target.as_ref().unwrap_or(&"unknown".to_string()),
        "mappings": mappings,
        "has_multi_char_mappings": has_multi_char_mappings,
    });

    handlebars
        .render("token_based_converter", &template_data)
        .map_err(|e| format!("Template rendering failed: {e}").into())
}
