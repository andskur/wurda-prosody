//! Serde-serializable prosody rule pack data model and runtime value types.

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

/// Options controlling prefix skipping, stave matching, and rhyme relaxation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProsodyOptions {
    /// Whether unstressed prefix skipping is enabled (default `true`).
    pub prefix_skip: bool,
    /// Whether vowel staves must match the same base vowel or diphthong (default `false`).
    pub same_vowel: bool,
    /// Whether Old Norse initial-loss rules apply before vowels (default `false`).
    pub norse: bool,
    /// Whether rhyme extraction/matching ignores vowel length and truncates codas to 1 letter.
    pub loose: bool,
}

impl Default for ProsodyOptions {
    fn default() -> Self {
        Self {
            prefix_skip: true,
            same_vowel: false,
            norse: false,
            loose: false,
        }
    }
}

/// Normalised stressed remainder of a lemma together with any skipped unstressed prefix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stressed {
    /// Language code under which the remainder was resolved.
    pub language: String,
    /// Normalised lemma text starting at the stressed syllable.
    pub remainder: String,
    /// Skipped unstressed prefix string, if one was stripped.
    pub skipped_prefix: Option<String>,
}

/// Extracted alliteration stave of a stressed syllable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stave {
    /// Vowel or diphthong stave with diacritics stripped.
    Vowel(String),
    /// Single consonant, mapped cluster stave, or self-alliterating cluster.
    Consonant(String),
}

/// Extracted rhyme nucleus and post-vocalic coda of a stressed syllable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rime {
    /// Stressed vowel or diphthong nucleus.
    pub nucleus: String,
    /// Consonants immediately following the nucleus up to the next vowel or token end.
    pub coda: String,
}

/// Skaldic internal rhyme (*hending*) matching mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RhymeKind {
    /// *Aðalhending*: same nucleus and same coda.
    Full,
    /// *Skothending*: same non-empty coda and different nucleus.
    Half,
}
