//! Runtime [`Prosody`] engine loaded from compiled `WURDAPP\0` rule packs.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::error::ProsodyError;
use crate::model::LanguageRulesFile;
use crate::rulepack::decode_rule_pack;

/// Built-in compiled `WURDAPP\0` prosody rule pack bytes.
pub const BUILTIN_RULE_PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/builtin.wurda-pp"));

static BUILTIN_INSTANCE: OnceLock<Prosody> = OnceLock::new();

/// Pure, thread-safe prosody engine holding compiled per-language rule sets.
#[derive(Debug, Clone)]
pub struct Prosody {
    content_version: String,
    languages: BTreeMap<String, LanguageRulesFile>,
}

impl Prosody {
    /// Returns the built-in Prosody engine compiled from `data/`.
    pub fn builtin() -> &'static Self {
        BUILTIN_INSTANCE.get_or_init(|| match Self::from_rule_pack(BUILTIN_RULE_PACK) {
            Ok(instance) => instance,
            Err(err) => {
                // Built-in bytes are verified by build.rs at compile time.
                unreachable!("invalid built-in prosody rule pack: {err}")
            }
        })
    }

    /// Loads and verifies a Prosody engine from a `WURDAPP\0` binary rule pack.
    pub fn from_rule_pack(bytes: &[u8]) -> Result<Self, ProsodyError> {
        let decoded = decode_rule_pack(bytes)?;
        let mut languages = BTreeMap::new();
        for lang in decoded.payload.languages {
            languages.insert(lang.language.clone(), lang);
        }
        Ok(Self {
            content_version: decoded.content_version,
            languages,
        })
    }

    /// Returns the content version string (`YYYY.MM.COUNTER`) of the loaded rule pack.
    pub fn rule_pack_version(&self) -> &str {
        &self.content_version
    }

    /// Returns sorted language codes present in the loaded rule pack.
    pub fn languages(&self) -> Vec<&str> {
        self.languages.keys().map(String::as_str).collect()
    }
}
