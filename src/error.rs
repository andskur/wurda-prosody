//! Error types for the Wurda Prosody engine.

use std::fmt;

/// Runtime error returned by the Prosody engine.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProsodyError {
    /// Requested language code is not present in the loaded rule pack.
    UnknownLanguage {
        /// Unknown language code.
        id: String,
    },
    /// Rule pack binary failed magic, version, hash, decode, or integrity checks.
    RulePack {
        /// Human-readable description naming the offending header or payload field.
        detail: String,
    },
}

impl ProsodyError {
    /// Returns the stable machine-readable error code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnknownLanguage { .. } => "unknown_language",
            Self::RulePack { .. } => "rule_pack",
        }
    }
}

impl fmt::Display for ProsodyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownLanguage { id } => {
                write!(f, "unknown_language: language '{id}' not found")
            }
            Self::RulePack { detail } => write!(f, "rule_pack: {detail}"),
        }
    }
}

impl std::error::Error for ProsodyError {}
