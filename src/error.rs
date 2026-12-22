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
    /// Requested metre ID is not present in the loaded rule pack.
    UnknownMetre {
        /// Unknown metre identifier.
        id: String,
    },
    /// Verse input exceeded a documented hard limit.
    InputTooLarge {
        /// Name of the exceeded bound.
        limit_name: &'static str,
        /// Observed size.
        actual: usize,
        /// Maximum permitted size.
        max: usize,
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
            Self::UnknownMetre { .. } => "unknown_metre",
            Self::InputTooLarge { .. } => "input_too_large",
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
            Self::UnknownMetre { id } => {
                write!(f, "unknown_metre: metre '{id}' not found")
            }
            Self::InputTooLarge {
                limit_name,
                actual,
                max,
            } => {
                write!(
                    f,
                    "input_too_large: {limit_name} ({actual}) exceeds maximum {max}"
                )
            }
            Self::RulePack { detail } => write!(f, "rule_pack: {detail}"),
        }
    }
}

impl std::error::Error for ProsodyError {}
