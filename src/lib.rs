#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Wurda Prosody engine crate.

pub mod error;
pub mod model;
mod prosody;
pub mod rulepack;

#[cfg(feature = "authoring")]
pub mod authoring;

pub use error::ProsodyError;
pub use model::{
    DATA_FORMAT_VERSION, LanguageRulesFile, PackMetadataFile, ProsodyOptions, RhymeKind, Rime,
    RulePackPayload, Stave, Stressed,
};
pub use prosody::{BUILTIN_RULE_PACK, Prosody};
pub use rulepack::{
    DecodedRulePack, MAX_CONTENT_VERSION_LEN, MAX_RULE_PACK_PAYLOAD_BYTES, RULE_PACK_FORMAT_MAJOR,
    RULE_PACK_FORMAT_MINOR, RULE_PACK_MAGIC, decode_rule_pack,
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
