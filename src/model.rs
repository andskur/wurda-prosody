//! Serde-serializable prosody rule pack data model.

use std::collections::BTreeMap;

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
    /// Base lowercase vowel characters (without diacritics).
    pub vowels: Vec<String>,
    /// Vowel sequences treated as single diphthong nuclei.
    pub diphthongs: Vec<String>,
    /// Length and circumflex replacements applied under loose rhyme matching.
    pub length_strip: BTreeMap<String, String>,
    /// Character normalisation replacements applied before prefix, stave, and rime extraction.
    pub normalise: BTreeMap<String, String>,
    /// Consonant clusters that alliterate only with themselves (for example `sp`, `st`, `sk`).
    pub self_alliterating_clusters: Vec<String>,
    /// Initial consonant clusters mapped to a shared stave (for example `hw -> h`, `kw -> k`).
    pub cluster_staves: BTreeMap<String, String>,
    /// Unstressed prefixes eligible for skipping on verbs.
    pub verb_prefixes: Vec<String>,
    /// Unstressed prefixes eligible for skipping on non-verbs.
    pub other_prefixes: Vec<String>,
    /// Minimum number of base alphabetic letters required after skipping a prefix.
    pub min_remainder_len: u16,
    /// Initial sounds treated as lost before a vowel when `norse` mode is enabled.
    pub norse_lost_initial: Vec<String>,
}

/// Serialized payload stored inside a `WURDAPP\0` binary rule pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulePackPayload {
    /// Loaded per-language rule sets sorted by language code.
    pub languages: Vec<LanguageRulesFile>,
}
