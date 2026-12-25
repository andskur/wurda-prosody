//! Serde-serializable prosody rule pack data model and runtime value types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Expected TOML `format_version` for prosody data files.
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

/// Group of vowel characters treated as equivalent in early skaldic full rhyme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RhymeEquivalenceGroup {
    /// Equivalent vowel graphemes (for example `["a", "ǫ"]`).
    pub vowels: Vec<String>,
    /// Scholarly source citation.
    pub source: String,
    /// Plain-English assumption note emitted when this equivalence matches.
    pub note: String,
}

/// Cited list of words normally treated as unstressed for a word class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnstressedWordGroup {
    /// Word class group name (for example `"pronouns"`, `"prepositions"`).
    pub group: String,
    /// Scholarly source citation.
    pub source: String,
    /// Lowercase NFC word forms belonging to this group.
    pub words: Vec<String>,
}

/// Enclitic fusion rule reducing two orthographic words into one metrical form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MergedWordRule {
    /// Two-word source sequence (for example `["sá", "er"]`).
    pub forms: Vec<String>,
    /// Merged metrical form (for example `"sás"`).
    pub merged: String,
    /// Scholarly source citation.
    pub source: String,
}

/// Prefix that is always unstressed, so verse checking takes the stave from the syllable after it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersePrefixRule {
    /// Prefix after normalisation (for example `"ge"`).
    pub prefix: String,
    /// Scholarly source citation.
    pub source: String,
    /// Normalised words with this prefix. Empty when the rule holds for every word.
    #[serde(default)]
    pub words: Vec<String>,
}

/// Per-language prosody rule definitions (`data/<lang>.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageRulesFile {
    /// Data file schema format version.
    pub format_version: u16,
    /// Language code (for example `"gem-pro"`, `"non"`).
    pub language: String,
    /// Base lowercase vowel characters (NFC single alphabetic letters).
    pub vowels: Vec<String>,
    /// Vowel graphemes counted as inherently long in syllable weight calculation.
    #[serde(default)]
    pub long_vowels: Vec<String>,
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
    /// Initial glides that always alliterate with vowels in verse checking (for example `["j"]` in Old Norse).
    #[serde(default)]
    pub vowel_alliterating_glides: Vec<String>,
    /// Trailing inflectional/derivational consonants ignorable in verse rhyme coda matching.
    #[serde(default)]
    pub rhyme_ignored_suffix_consonants: Vec<String>,
    /// Post-consonantal glides ignorable in verse rhyme coda matching.
    #[serde(default)]
    pub rhyme_ignored_glides: Vec<String>,
    /// Early skaldic vowel equivalences allowed in full rhyme with an explicit assumption note.
    #[serde(default)]
    pub rhyme_vowel_equivalences: Vec<RhymeEquivalenceGroup>,
    /// Cited groups of normally unstressed words.
    #[serde(default)]
    pub unstressed_word_groups: Vec<UnstressedWordGroup>,
    /// Enclitic word-merging rules (for example `sá er -> sás`).
    #[serde(default)]
    pub merged_words: Vec<MergedWordRule>,
    /// Members of `diphthongs` that count as short in syllable weight (for example Old English `ea`).
    #[serde(default)]
    pub short_diphthongs: Vec<String>,
    /// Always unstressed prefixes that verse checking skips without a dictionary.
    #[serde(default)]
    pub verse_prefixes: Vec<VersePrefixRule>,
    /// Source for letting a finite verb stand before the head stave. Empty when not allowed.
    #[serde(default)]
    pub yielding_verb_source: String,
}

/// Historical period classification of a metre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetrePeriod {
    /// Common Germanic / early runic period.
    ProtoGermanic,
    /// Old Norse Eddic or skaldic period.
    OldNorse,
}

/// Structural role of a line inside a metre's stanza pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineRole {
    /// First half-line (or odd line) carrying supporting staves.
    OnVerse,
    /// Second half-line (or even line) carrying the head stave.
    OffVerse,
    /// Independent self-alliterating full line (*Vollzeile*).
    FullLine,
}

/// Internal rhyme (*hending*) requirement for a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineRhymeRule {
    /// No internal rhyme required.
    #[default]
    None,
    /// *Skothending* (same non-empty coda, different vowel).
    Half,
    /// *Aðalhending* (same vowel, same coda).
    Full,
    /// Either *skothending* or *aðalhending* accepted (early skaldic odd-line usage).
    HalfOrFull,
}

/// Severity when a required line-internal rhyme is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissingRhymeSeverity {
    /// Missing rhyme fails the line (`does_not_fit`).
    #[default]
    Miss,
    /// Missing rhyme degrades the verdict to `close` (early skaldic odd lines).
    Close,
}

/// Required line-ending cadence pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CadenceRule {
    /// No cadence constraint.
    #[default]
    Any,
    /// Final stressed syllable followed by one unstressed syllable (trochaic).
    Trochaic,
    /// Bugge's rule for *ljóðaháttr* full lines: avoid ending in a plain heavy trochee.
    BuggeFullLine,
}

/// Whole-stanza rhythm predominance rule (used to distinguish *fornyrðislag* and *málaháttr*).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StanzaRhythmRule {
    /// At least half of resolved half-lines have 4 or fewer metrical positions.
    PredominantlyFour,
    /// At least half of resolved half-lines have 5 or more metrical positions.
    PredominantlyFivePlus,
}

/// Rule specification for one line slot in a metre's repeating pattern.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetreLineRule {
    /// Structural role of the line.
    pub role: LineRole,
    /// Minimum expected stressed syllables.
    pub min_stresses: u8,
    /// Maximum expected stressed syllables.
    pub max_stresses: u8,
    /// Minimum metrical positions after resolution.
    pub min_positions: u8,
    /// Optional maximum metrical positions after resolution (`None` means no upper limit).
    #[serde(default)]
    pub max_positions: Option<u8>,
    /// Minimum alliterating staves required on this line.
    pub min_staves: u8,
    /// Maximum alliterating staves normally allowed on this line.
    pub max_staves: u8,
    /// Whether the head stave must fall on the first stressed syllable.
    #[serde(default)]
    pub head_stave_first_stress: bool,
    /// Line-internal rhyme requirement.
    #[serde(default)]
    pub rhyme: LineRhymeRule,
    /// Severity if a required rhyme is absent.
    #[serde(default)]
    pub rhyme_missing_severity: MissingRhymeSeverity,
    /// Whether the second rhyming syllable must occupy the second-to-last syllable.
    #[serde(default)]
    pub rhyme_second_penultimate: bool,
    /// Source citation for the rhyme rule, if applicable.
    #[serde(default)]
    pub rhyme_source: Option<String>,
    /// Line-ending cadence requirement.
    #[serde(default)]
    pub cadence: CadenceRule,
    /// Source citation for the cadence rule, if applicable.
    #[serde(default)]
    pub cadence_source: Option<String>,
    /// Whether resolution is permitted on the final lift of the line.
    pub allow_resolution_in_final_lift: bool,
    /// Source citation for rhythm/position rules.
    pub rhythm_source: String,
    /// Source citation for alliteration rules.
    pub stave_source: String,
}

/// Declarative definition of a poetic metre (`data/metres/<id>.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetreRulesFile {
    /// Data file schema format version.
    pub format_version: u16,
    /// Stable snake_case metre identifier.
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Brief plain-English description.
    pub description: String,
    /// Historical period classification.
    pub period: MetrePeriod,
    /// Languages for which this metre is a form of the period.
    pub native_languages: Vec<String>,
    /// Expected number of lines in a complete stanza.
    pub stanza_lines: u16,
    /// Whether additional full lines are allowed after a full line (as in *galdralag*).
    pub allow_extra_full_lines: bool,
    /// Whether rhythm/syllable counts are evaluated for early (`gem-pro`) texts.
    pub judge_rhythm_in_early_languages: bool,
    /// Whether explicit line breaks are required before this metre may return `fits`.
    #[serde(default)]
    pub require_line_breaks_for_fits: bool,
    /// Optional companion metre ID for whole-stanza disambiguation.
    #[serde(default)]
    pub group_with: Option<String>,
    /// Optional whole-stanza rhythm predominance rule.
    #[serde(default)]
    pub stanza_rhythm: Option<StanzaRhythmRule>,
    /// Repeating sequence of line rules defining the stanza structure.
    pub lines: Vec<MetreLineRule>,
    /// List of scholarly source citations backing this metre definition.
    pub sources: Vec<String>,
}

/// Serialized payload stored inside a `WURDAPP\0` binary rule pack (format 3.0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulePackPayload {
    /// Loaded per-language rule sets sorted by language code.
    pub languages: Vec<LanguageRulesFile>,
    /// Loaded declarative metre rule files sorted by metre ID.
    pub metres: Vec<MetreRulesFile>,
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
