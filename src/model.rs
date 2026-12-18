//! Serde-serializable prosody rule pack data model.

use serde::{Deserialize, Serialize};

/// Expected TOML `format_version` for v1 prosody data files.
pub const DATA_FORMAT_VERSION: u16 = 1;

/// Metadata in `data/pack.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackMetadataFile {
    /// Data file schema format version.
    pub format_version: u16,
    /// Rule pack content version (`YYYY.MM.COUNTER`).
    pub content_version: String,
}

/// Per-language prosody rule definitions (`data/<lang>.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageRulesFile {
    /// Data file schema format version.
    pub format_version: u16,
    /// Language code (for example `"gem-pro"`).
    pub language: String,
}

/// Serialized payload stored inside a `WURDAPP\0` binary rule pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulePackPayload {
    /// Loaded per-language rule sets sorted by language code.
    pub languages: Vec<LanguageRulesFile>,
}
