//! Authoring tools: TOML parsing, JSON Schema validation, and rule pack compilation.

use std::fmt;
use std::fs;
use std::path::Path;

use jsonschema::{Draft, JSONSchema};
use serde::Deserialize;

use crate::error::ProsodyError;
use crate::model::{LanguageRulesFile, MetreRulesFile, PackMetadataFile, RulePackPayload};
use crate::rulepack::{encode_rule_pack, validate_payload};

const SCHEMA_PACK: &str = include_str!("../../schemas/pack.schema.json");
const SCHEMA_LANGUAGE: &str = include_str!("../../schemas/language.schema.json");
const SCHEMA_METRE: &str = include_str!("../../schemas/metre.schema.json");

/// Kind of prosody authoring data file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// Built-in pack metadata (`pack.toml`).
    Pack,
    /// Per-language prosody rules (`<lang>.toml`).
    Language,
    /// Declarative metre definition (`metres/<id>.toml`).
    Metre,
}

impl FileKind {
    fn schema_str(self) -> &'static str {
        match self {
            Self::Pack => SCHEMA_PACK,
            Self::Language => SCHEMA_LANGUAGE,
            Self::Metre => SCHEMA_METRE,
        }
    }
}

/// Classification of an authoring or compilation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthoringErrorKind {
    /// Input failed TOML syntax or typed deserialization.
    TomlParse,
    /// Input failed JSON Schema validation.
    SchemaValidation,
    /// Input failed structural integrity checks.
    Integrity,
    /// Reading authoring inputs from disk failed.
    Io,
    /// Encoding the compiled rule pack failed.
    RulePack,
}

/// Error returned by schema validation, TOML loading, or rule pack compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthoringError {
    /// Category of the failure.
    pub kind: AuthoringErrorKind,
    /// Input file name where the failure occurred.
    pub file: String,
    /// Offending field or JSON pointer path.
    pub field: String,
    /// Human-readable error message.
    pub message: String,
}

impl AuthoringError {
    fn new(
        kind: AuthoringErrorKind,
        file: impl Into<String>,
        field: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            file: file.into(),
            field: field.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for AuthoringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}: {}", self.file, self.field, self.message)
    }
}

impl std::error::Error for AuthoringError {}

impl From<ProsodyError> for AuthoringError {
    fn from(err: ProsodyError) -> Self {
        Self::new(
            AuthoringErrorKind::RulePack,
            "rule_pack",
            "pack",
            err.to_string(),
        )
    }
}

/// Parses and validates `pack.toml` against `schemas/pack.schema.json`.
pub fn parse_pack(file: &str, toml_src: &str) -> Result<PackMetadataFile, AuthoringError> {
    parse_and_validate(FileKind::Pack, file, toml_src)
}

/// Parses and validates a language rule TOML file against `schemas/language.schema.json`.
pub fn parse_language(file: &str, toml_src: &str) -> Result<LanguageRulesFile, AuthoringError> {
    parse_and_validate(FileKind::Language, file, toml_src)
}

/// Parses and validates a metre definition TOML file against `schemas/metre.schema.json`.
pub fn parse_metre(file: &str, toml_src: &str) -> Result<MetreRulesFile, AuthoringError> {
    parse_and_validate(FileKind::Metre, file, toml_src)
}

/// Loads all language rule files and optional `metres/*.toml` files from `data_dir` and compiles
/// a `WURDAPP\0` binary rule pack.
pub fn compile_rule_pack_from_dir(
    data_dir: &Path,
    content_version: &str,
) -> Result<Vec<u8>, AuthoringError> {
    let mut entries = fs::read_dir(data_dir)
        .map_err(|err| AuthoringError::new(AuthoringErrorKind::Io, "data", "dir", err.to_string()))?
        .filter_map(|res| res.ok().map(|e| e.path()))
        .filter(|path| {
            path.is_file()
                && path.extension().and_then(|s| s.to_str()) == Some("toml")
                && path.file_name().and_then(|s| s.to_str()) != Some("pack.toml")
        })
        .collect::<Vec<_>>();
    entries.sort();

    let mut languages = Vec::with_capacity(entries.len());
    for path in entries {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("language.toml")
            .to_owned();
        let src = fs::read_to_string(&path).map_err(|err| {
            AuthoringError::new(
                AuthoringErrorKind::Io,
                name.clone(),
                "file",
                err.to_string(),
            )
        })?;
        let parsed = parse_language(&name, &src)?;
        let stem = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| {
            AuthoringError::new(
                AuthoringErrorKind::Integrity,
                name.clone(),
                "language",
                "language file name must have a UTF-8 stem",
            )
        })?;
        if stem != parsed.language {
            return Err(AuthoringError::new(
                AuthoringErrorKind::Integrity,
                name,
                "language",
                format!(
                    "filename stem '{}' does not match language '{}'",
                    stem, parsed.language
                ),
            ));
        }
        languages.push(parsed);
    }
    languages.sort_by(|a, b| a.language.cmp(&b.language));

    let mut metres = Vec::new();
    let metres_dir = data_dir.join("metres");
    if metres_dir.is_dir() {
        let mut metre_entries = fs::read_dir(&metres_dir)
            .map_err(|err| {
                AuthoringError::new(
                    AuthoringErrorKind::Io,
                    "data/metres",
                    "dir",
                    err.to_string(),
                )
            })?
            .filter_map(|res| res.ok().map(|e| e.path()))
            .filter(|path| {
                path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("toml")
            })
            .collect::<Vec<_>>();
        metre_entries.sort();

        for path in metre_entries {
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("metre.toml")
                .to_owned();
            let src = fs::read_to_string(&path).map_err(|err| {
                AuthoringError::new(
                    AuthoringErrorKind::Io,
                    name.clone(),
                    "file",
                    err.to_string(),
                )
            })?;
            let parsed = parse_metre(&name, &src)?;
            let stem = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| {
                AuthoringError::new(
                    AuthoringErrorKind::Integrity,
                    name.clone(),
                    "id",
                    "metre file name must have a UTF-8 stem",
                )
            })?;
            if stem != parsed.id {
                return Err(AuthoringError::new(
                    AuthoringErrorKind::Integrity,
                    name,
                    "id",
                    format!(
                        "filename stem '{}' does not match metre id '{}'",
                        stem, parsed.id
                    ),
                ));
            }
            metres.push(parsed);
        }
    }
    metres.sort_by(|a, b| a.id.cmp(&b.id));

    let payload = RulePackPayload { languages, metres };
    validate_payload(&payload).map_err(|(field, msg)| {
        AuthoringError::new(AuthoringErrorKind::Integrity, "data", field, msg)
    })?;
    Ok(encode_rule_pack(content_version, &payload)?)
}

fn parse_and_validate<T: for<'de> Deserialize<'de>>(
    kind: FileKind,
    file: &str,
    toml_src: &str,
) -> Result<T, AuthoringError> {
    let value: toml::Value = toml::from_str(toml_src).map_err(|err| {
        AuthoringError::new(AuthoringErrorKind::TomlParse, file, "toml", err.to_string())
    })?;
    let json = serde_json::to_value(&value).map_err(|err| {
        AuthoringError::new(
            AuthoringErrorKind::SchemaValidation,
            file,
            "json",
            err.to_string(),
        )
    })?;
    let schema_json: serde_json::Value =
        serde_json::from_str(kind.schema_str()).map_err(|err| {
            AuthoringError::new(
                AuthoringErrorKind::SchemaValidation,
                file,
                "schema",
                err.to_string(),
            )
        })?;
    let validator = JSONSchema::options()
        .with_draft(Draft::Draft202012)
        .compile(&schema_json)
        .map_err(|err| {
            AuthoringError::new(
                AuthoringErrorKind::SchemaValidation,
                file,
                "schema",
                err.to_string(),
            )
        })?;
    if let Err(errors) = validator.validate(&json) {
        let msgs: Vec<String> = errors
            .map(|e| format!("{} ({})", e, e.instance_path))
            .collect();
        return Err(AuthoringError::new(
            AuthoringErrorKind::SchemaValidation,
            file,
            "schema",
            msgs.join("; "),
        ));
    }
    toml::from_str(toml_src).map_err(|err| {
        AuthoringError::new(AuthoringErrorKind::TomlParse, file, "toml", err.to_string())
    })
}
