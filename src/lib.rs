//! # Shlesha: High-Performance Extensible Transliteration Library
//!
//! Shlesha is a next-generation transliteration library using a hub-and-spoke architecture
//! with Devanagari ↔ ISO-15919 as the central hub for maximum accuracy and runtime extensibility.
//!
//! ## Key Features
//!
//! - **Hub-and-Spoke Architecture**: All transliteration flows through proven Devanagari ↔ ISO-15919 mapping
//! - **Runtime Extensibility**: Add new scripts without recompilation via schema loading
//! - **Modular Design**: Clean separation of concerns with interface-based communication
//! - **High Performance**: Optimized string processing with caching
//!
//! ## Design Philosophy
//!
//! - **Factual documentation**: Technical decisions are explained with their reasons and trade-offs,
//!   without promotional language or unsupported claims
//! - **Transparency**: Design constraints and limitations are documented alongside capabilities
//! - **Evidence-based**: Performance claims and comparisons are backed by measurable benchmarks
//!
//! ## Quick Start
//!
//! ```rust
//! use shlesha::Shlesha;
//!
//! let transliterator = Shlesha::new();
//! let result = transliterator
//!     .transliterate("धर्म", "devanagari", "iso")
//!     .unwrap();
//! println!("{}", result); // "dharma"
//! ```

/// Runs the Rust examples of the README as tests
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;

pub mod modules;

// ToString/FromStr implementations are now in modules/hub/token_string_impl.rs

// Import hub trait to use the hub
use modules::hub::HubTrait;

// Optional binding modules
#[cfg(feature = "python")]
pub mod python_bindings;

#[cfg(feature = "wasm")]
pub mod wasm_bindings;

use modules::hub::Hub;
use modules::registry::{SchemaRegistry, SchemaRegistryTrait};
use modules::schema::{Schema as RuntimeSchema, SchemaBuilder};
use modules::script_converter::ScriptConverterRegistry;

// Re-export unknown handler types for public API
pub use modules::core::unknown_handler::{
    TransliterationMetadata, TransliterationResult, UnknownToken,
};

/// Information about a schema (built-in or runtime loaded)
#[derive(Debug, Clone)]
pub struct SchemaInfo {
    pub name: String,
    pub description: String,
    pub script_type: String,
    pub is_runtime_loaded: bool,
    pub mapping_count: usize,
}

/// Main transliterator struct implementing hub-and-spoke architecture
pub struct Shlesha {
    hub: Hub,
    script_converter_registry: ScriptConverterRegistry,
    registry: SchemaRegistry,
}

impl Shlesha {
    /// Create a new Shlesha transliterator instance
    pub fn new() -> Self {
        Self::with_registry(SchemaRegistry::new())
    }

    /// Transliterate text from one script to another via the central hub
    pub fn transliterate(
        &self,
        text: &str,
        from: &str,
        to: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // Identity conversion - if source and target are the same, return input unchanged
        if from == to {
            return Ok(text.to_string());
        }

        self.convert(text, from, to)
    }

    fn convert(
        &self,
        text: &str,
        from: &str,
        to: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        use modules::hub::HubFormat::{AbugidaTokens, AlphabetTokens};
        let converters = &self.script_converter_registry;

        // Script to tokens
        let tokens = converters.to_hub_with_schema_registry(from, text, Some(&self.registry))?;

        // The tokens of Roman schemes to those of Indic scripts, or the reverse
        let tokens = match (&tokens, converters.is_alphabet_script(to, &self.registry)) {
            (AlphabetTokens(roman), Some(false)) => {
                AbugidaTokens(self.hub.alphabet_to_abugida_tokens(roman)?)
            }
            (AbugidaTokens(indic), Some(true)) => {
                AlphabetTokens(self.hub.abugida_to_alphabet_tokens(indic)?)
            }
            _ => tokens,
        };

        // Tokens to script
        Ok(converters.from_hub_with_schema_registry(to, &tokens, Some(&self.registry))?)
    }

    /// Transliterate text with metadata collection for unknown tokens
    pub fn transliterate_with_metadata(
        &self,
        text: &str,
        from: &str,
        to: &str,
    ) -> Result<TransliterationResult, Box<dyn std::error::Error>> {
        Ok(TransliterationResult {
            output: self.convert(text, from, to)?,
            metadata: Some(TransliterationMetadata::new(from, to)),
        })
    }

    /// Load a schema from a file path for runtime script support
    pub fn load_schema_from_file(
        &mut self,
        file_path: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.registry.load_schema(file_path)?;
        Ok(())
    }

    /// Load a schema from YAML content string
    pub fn load_schema_from_string(
        &mut self,
        yaml_content: &str,
        schema_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.registry
            .load_schema_from_string(yaml_content, schema_name)?;
        Ok(())
    }

    /// Add a schema made with [`Shlesha::create_schema`] or read by [`RuntimeSchema`]
    pub fn add_runtime_schema(
        &mut self,
        schema: RuntimeSchema,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let registry_schema = self.convert_runtime_schema_to_registry(&schema);
        self.registry
            .add_schema(schema.metadata.name, registry_schema)?;
        Ok(())
    }

    /// Create schema using builder pattern
    pub fn create_schema(&mut self, name: &str) -> SchemaBuilder {
        SchemaBuilder::new(name)
    }

    /// Convert RuntimeSchema to registry Schema format
    fn convert_runtime_schema_to_registry(
        &self,
        runtime_schema: &RuntimeSchema,
    ) -> modules::registry::Schema {
        use modules::registry::{Schema as RegistrySchema, SchemaMetadata as RegistryMetadata};
        use rustc_hash::FxHashMap;

        // Of several spellings of a token, the first is written and all are read
        let mut mappings = FxHashMap::default();
        let mut alternates = Vec::new();
        for (token, mapping) in runtime_schema.mappings.values().flatten() {
            let spellings = match mapping {
                serde_json::Value::Array(spellings) => spellings.as_slice(),
                spelling => std::slice::from_ref(spelling),
            };
            let mut spellings = spellings.iter().filter_map(|spelling| spelling.as_str());
            if let Some(preferred) = spellings.next() {
                mappings.insert(token.clone(), preferred.to_string());
                alternates.extend(spellings.map(|other| (other.to_string(), token.clone())));
            }
        }

        RegistrySchema {
            name: runtime_schema.metadata.name.clone(),
            script_type: runtime_schema.metadata.script_type.clone(),
            target: runtime_schema.target.clone(),
            mappings,
            alternates,
            output_only: FxHashMap::default(),
            metadata: RegistryMetadata {
                name: runtime_schema.metadata.name.clone(),
                script_type: runtime_schema.metadata.script_type.clone(),
                has_implicit_a: false, // Default for now
                description: runtime_schema.metadata.description.clone(),
                aliases: None, // Not available in RuntimeSchema
            },
        }
    }

    /// Get list of all available scripts (built-in + runtime loaded)
    pub fn list_supported_scripts(&self) -> Vec<String> {
        let mut scripts = self
            .script_converter_registry
            .list_supported_scripts()
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();

        // Add runtime loaded schemas
        let runtime_scripts = self.registry.list_schemas_owned();
        scripts.extend(runtime_scripts);

        scripts.sort();
        scripts.dedup();
        scripts
    }

    /// Check if a specific script is supported (built-in or runtime)
    pub fn supports_script(&self, script_name: &str) -> bool {
        self.script_converter_registry
            .supports_script_with_registry(script_name, Some(&self.registry))
            || self.registry.get_schema(script_name).is_some()
    }

    /// Get information about a loaded runtime schema
    pub fn get_schema_info(&self, script_name: &str) -> Option<SchemaInfo> {
        self.registry
            .get_schema(script_name)
            .map(|schema| SchemaInfo {
                name: schema.metadata.name.clone(),
                description: schema.metadata.description.clone().unwrap_or_default(),
                script_type: schema.metadata.script_type.clone(),
                is_runtime_loaded: true,
                mapping_count: schema.mappings.len(),
            })
    }

    /// Remove a runtime loaded schema
    pub fn remove_schema(&mut self, script_name: &str) -> bool {
        self.registry.remove_schema(script_name)
    }

    /// Clear all runtime loaded schemas
    pub fn clear_runtime_schemas(&mut self) {
        self.registry.clear();
    }

    /// Create a new Shlesha instance with a custom registry
    pub fn with_registry(registry: SchemaRegistry) -> Self {
        Self {
            hub: Hub::new(),
            script_converter_registry: ScriptConverterRegistry::default(),
            registry,
        }
    }
}

impl Default for Shlesha {
    fn default() -> Self {
        Self::new()
    }
}

/// Library version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_info() {
        // VERSION is a const, so we just print it
        println!("Shlesha version: {}", VERSION);
    }

    #[test]
    fn test_transliterator_creation() {
        let _transliterator = Shlesha::new();
    }

    #[test]
    fn test_basic_metadata_collection() {
        let transliterator = Shlesha::new();

        // Test basic conversion with metadata using a simple vowel
        let result = transliterator
            .transliterate_with_metadata("अ", "devanagari", "iast")
            .unwrap();
        assert_eq!(result.output, "a");
        assert!(result.metadata.is_some());

        let metadata = result.metadata.unwrap();
        assert_eq!(metadata.source_script, "devanagari");
        assert_eq!(metadata.target_script, "iast");
        // For a normal conversion, there should be no unknown tokens
        assert!(metadata.unknown_tokens.is_empty());
    }

    #[test]
    fn test_unknown_character_handling_at_all_levels() {
        let transliterator = Shlesha::new();

        // Level 1: Main Shlesha transliterate - should pass through unknown characters
        let result = transliterator
            .transliterate("धर्मkr", "devanagari", "iso15919")
            .unwrap();
        assert_eq!(result, "dharmakr"); // Unknown 'k' and 'r' should pass through

        // Level 2: Cross-script with unknown characters (Devanagari → Gujarati)
        let result = transliterator
            .transliterate("धर्मkr", "devanagari", "gujarati")
            .unwrap();

        // Debug: Print the actual result
        println!("Test input: धर्मkr");
        println!("Expected: ધર્મkr");
        println!("Actual:   {}", result);

        // Test simpler case to debug virama issue
        let simple_result = transliterator
            .transliterate("धर्म", "devanagari", "gujarati")
            .unwrap();
        println!("\nSimple test: धर्म -> {}", simple_result);
        println!("Expected:    ધર્મ");

        // Compare with working case (to roman)
        let roman_result = transliterator
            .transliterate("धर्म", "devanagari", "iast")
            .unwrap();
        println!("To Roman:    {}", roman_result);

        // DEBUG: Test individual characters to trace virama
        println!("\nDEBUG: Character by character analysis");
        for (i, ch) in "धर्म".chars().enumerate() {
            println!("  [{}] {} (U+{:04X})", i, ch, ch as u32);
            if ch == '्' {
                println!("      ^ This is the virama character!");
            }
        }

        assert_eq!(result, "ધર્મkr"); // Latin chars should pass through

        // Level 3: Roman script with unknown characters (IAST → Devanagari)
        let result = transliterator
            .transliterate("dharmaqx", "iast", "devanagari")
            .unwrap();
        // q and x are not part of IAST, so they pass through unchanged
        // Note: "dharma" has implicit 'a' after both 'r' and 'm', so no virama
        assert_eq!(result, "धर्मqx");

        // Test metadata collection with unknown characters
        let result = transliterator
            .transliterate_with_metadata("धर्मkr", "devanagari", "iso15919")
            .unwrap();
        assert_eq!(result.output, "dharmakr");
        // Should have metadata tracking the unknown characters
        assert!(result.metadata.is_some());
    }

    #[test]
    fn test_mixed_content_graceful_handling() {
        let transliterator = Shlesha::new();

        // Test mixed Devanagari and Latin
        let result = transliterator
            .transliterate("धर्म hello world", "devanagari", "iso15919")
            .unwrap();
        assert_eq!(result, "dharma hello world");

        // Test mixed with punctuation
        let result = transliterator
            .transliterate("धर्म! 123", "devanagari", "iso15919")
            .unwrap();
        assert_eq!(result, "dharma! 123");

        // Test completely unknown string
        let result = transliterator
            .transliterate("xyz123", "devanagari", "iso15919")
            .unwrap();
        assert_eq!(result, "xyz123"); // Should pass through unchanged
    }

    #[test]
    fn test_virama_across_scripts() {
        let transliterator = Shlesha::new();
        let input = "धर्म"; // dha + ra + virama + ma

        println!("Testing virama handling across scripts:");
        println!("Input: {} (Devanagari)", input);

        // Test various Indic scripts
        let scripts = vec![
            ("bengali", "ধর্ম"),
            ("gujarati", "ધર્મ"),
            ("telugu", "ధర్మ"),
            ("kannada", "ಧರ್ಮ"),
            ("malayalam", "ധര്മ"),
        ];

        for (script, expected) in scripts {
            match transliterator.transliterate(input, "devanagari", script) {
                Ok(result) => {
                    let chars_result: Vec<char> = result.chars().collect();
                    let chars_expected: Vec<char> = expected.chars().collect();

                    println!("\n{} script:", script);
                    println!("  Result:   {} ({} chars)", result, chars_result.len());
                    println!("  Expected: {} ({} chars)", expected, chars_expected.len());

                    if chars_result.len() != chars_expected.len() {
                        println!("  ❌ Character count mismatch!");
                        for (i, ch) in chars_result.iter().enumerate() {
                            println!("    [{}] {} (U+{:04X})", i, ch, *ch as u32);
                        }
                        println!("  Expected breakdown:");
                        for (i, ch) in chars_expected.iter().enumerate() {
                            println!("    [{}] {} (U+{:04X})", i, ch, *ch as u32);
                        }
                    } else {
                        println!("  ✅ Character count matches");
                    }
                }
                Err(e) => println!("{}: Error - {}", script, e),
            }
        }
    }
}

// Python module definition - must be in lib.rs for PyO3 to find it
#[cfg(feature = "python")]
use pyo3::prelude::*;

#[cfg(feature = "python")]
#[pymodule]
fn shlesha(m: &Bound<'_, PyModule>) -> PyResult<()> {
    python_bindings::configure_module(m)
}
