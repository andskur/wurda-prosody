#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Wurda Prosody engine crate.

pub mod error;
pub mod model;
mod prosody;
pub mod rulepack;
pub mod verse;

#[cfg(feature = "authoring")]
pub mod authoring;

pub use error::ProsodyError;
pub use model::{
    CadenceRule, DATA_FORMAT_VERSION, LanguageRulesFile, LineRhymeRule, LineRole, MergedWordRule,
    MetreLineRule, MetrePeriod, MetreRulesFile, MissingRhymeSeverity, PackMetadataFile,
    ProsodyOptions, RhymeEquivalenceGroup, RhymeKind, Rime, RulePackPayload, Stave, Stressed,
    UnstressedWordGroup, VersePrefixRule,
};
pub use prosody::{BUILTIN_RULE_PACK, Prosody};
pub use rulepack::{
    DecodedRulePack, MAX_CONTENT_VERSION_LEN, MAX_RULE_PACK_PAYLOAD_BYTES, RULE_PACK_FORMAT_MAJOR,
    RULE_PACK_FORMAT_MINOR, RULE_PACK_MAGIC, decode_rule_pack,
};
pub use verse::{
    Assumption, DivisionMode, LineAnalysis, MAX_AUTO_DIVISION_STATES, MAX_VERSE_CHARS,
    MAX_VERSE_LINES, MAX_VERSE_WORDS, MetreResult, MetreSummary, RhymePair, RuleOutcome,
    RuleStatus, StaveOccurrence, StressMark, UsageLabel, Verdict, VerseCheckResult, VerseInput,
    VerseWord, WordPos,
};

/// Returns the crate version string.
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::{Prosody, version};

    #[test]
    fn version_is_non_empty() {
        assert!(!version().is_empty());
    }

    #[test]
    fn prosody_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Prosody>();
    }
}
