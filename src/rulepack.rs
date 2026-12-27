//! Binary rule pack codec (`WURDAPP\0`) and structural integrity checks.
//!
//! # Binary Layout
//!
//! All multi-byte header integers use little-endian byte order:
//!
//! - `0..8`: magic bytes (`b"WURDAPP\0"`)
//! - `8..10`: `format_major` (`u16` LE, currently `3`)
//! - `10..12`: `format_minor` (`u16` LE, currently `0`)
//! - `12..14`: `content_version_len` (`u16` LE, `1..=64`)
//! - `14..(14 + len)`: `content_version` (UTF-8 date-plus-counter, e.g. `2026.12.3`)
//! - next 32 bytes: `payload_sha256` (SHA-256 digest of raw `payload` bytes)
//! - next 4 bytes: `payload_len` (`u32` LE, capped at [`MAX_RULE_PACK_PAYLOAD_BYTES`])
//! - remaining `payload_len` bytes: `postcard`-encoded [`RulePackPayload`]

use std::collections::BTreeSet;

use sha2::{Digest, Sha256};
use unicode_normalization::is_nfc;

use crate::error::ProsodyError;
use crate::model::{DATA_FORMAT_VERSION, LanguageRulesFile, MetreRulesFile, RulePackPayload};

/// Magic bytes identifying a Wurda Prosody rule pack.
pub const RULE_PACK_MAGIC: &[u8; 8] = b"WURDAPP\0";

/// Current supported binary rule pack major version.
pub const RULE_PACK_FORMAT_MAJOR: u16 = 3;

/// Current supported binary rule pack minor version.
pub const RULE_PACK_FORMAT_MINOR: u16 = 0;

/// Maximum allowed byte length of `content_version`.
pub const MAX_CONTENT_VERSION_LEN: usize = 64;

/// Maximum permitted decoded payload size (1 MiB) to guard against oversized packs.
pub const MAX_RULE_PACK_PAYLOAD_BYTES: usize = 1024 * 1024;

/// Decoded prosody rule pack header and verified payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedRulePack {
    /// Binary pack format major version.
    pub format_major: u16,
    /// Binary pack format minor version.
    pub format_minor: u16,
    /// Rule pack content version string.
    pub content_version: String,
    /// Verified payload contents.
    pub payload: RulePackPayload,
}

/// Encodes a validated payload into the `WURDAPP\0` binary rule pack format.
#[cfg_attr(not(feature = "authoring"), allow(dead_code))]
pub(crate) fn encode_rule_pack(
    content_version: &str,
    payload: &RulePackPayload,
) -> Result<Vec<u8>, ProsodyError> {
    if !is_valid_content_version(content_version) || content_version.len() > MAX_CONTENT_VERSION_LEN
    {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "content_version: expected YYYY.MM.COUNTER (1..={MAX_CONTENT_VERSION_LEN} bytes), got '{content_version}'"
            ),
        });
    }
    let version_len = u16::try_from(content_version.len()).map_err(|_| ProsodyError::RulePack {
        detail: "content_version: length overflow".to_owned(),
    })?;

    let payload_bytes = postcard::to_stdvec(payload).map_err(|err| ProsodyError::RulePack {
        detail: format!("payload: postcard encode failure: {err}"),
    })?;
    if payload_bytes.len() > MAX_RULE_PACK_PAYLOAD_BYTES {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "payload_len: payload ({} bytes) exceeds limit {MAX_RULE_PACK_PAYLOAD_BYTES}",
                payload_bytes.len()
            ),
        });
    }
    let payload_len = u32::try_from(payload_bytes.len()).map_err(|_| ProsodyError::RulePack {
        detail: "payload_len: payload exceeds u32 maximum".to_owned(),
    })?;
    let hash = Sha256::digest(&payload_bytes);

    let total_len = 8 + 2 + 2 + 2 + content_version.len() + 32 + 4 + payload_bytes.len();
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(RULE_PACK_MAGIC);
    out.extend_from_slice(&RULE_PACK_FORMAT_MAJOR.to_le_bytes());
    out.extend_from_slice(&RULE_PACK_FORMAT_MINOR.to_le_bytes());
    out.extend_from_slice(&version_len.to_le_bytes());
    out.extend_from_slice(content_version.as_bytes());
    out.extend_from_slice(&hash);
    out.extend_from_slice(&payload_len.to_le_bytes());
    out.extend_from_slice(&payload_bytes);
    Ok(out)
}

/// Decodes and verifies a `WURDAPP\0` binary rule pack from an in-memory byte slice.
pub fn decode_rule_pack(bytes: &[u8]) -> Result<DecodedRulePack, ProsodyError> {
    let mut cursor = 0usize;

    let magic = read_exact(bytes, &mut cursor, 8, "magic")?;
    if magic != RULE_PACK_MAGIC {
        return Err(ProsodyError::RulePack {
            detail: "magic: bad header, expected WURDAPP\\0".to_owned(),
        });
    }

    let format_major = read_u16(bytes, &mut cursor, "format_major")?;
    let format_minor = read_u16(bytes, &mut cursor, "format_minor")?;
    if format_major != RULE_PACK_FORMAT_MAJOR {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "format_major: unsupported version {format_major} (supported: {RULE_PACK_FORMAT_MAJOR})"
            ),
        });
    }

    let version_len = usize::from(read_u16(bytes, &mut cursor, "content_version_len")?);
    if version_len == 0 || version_len > MAX_CONTENT_VERSION_LEN {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "content_version_len: expected 1..={MAX_CONTENT_VERSION_LEN}, got {version_len}"
            ),
        });
    }
    let version_bytes = read_exact(bytes, &mut cursor, version_len, "content_version")?;
    let content_version = std::str::from_utf8(version_bytes)
        .map(str::to_owned)
        .map_err(|err| ProsodyError::RulePack {
            detail: format!("content_version: invalid UTF-8: {err}"),
        })?;
    if !is_valid_content_version(&content_version) {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "content_version: expected YYYY.MM.COUNTER format, got '{content_version}'"
            ),
        });
    }

    let expected_hash = read_exact(bytes, &mut cursor, 32, "payload_sha256")?;
    let payload_len = read_u32(bytes, &mut cursor, "payload_len")? as usize;
    if payload_len > MAX_RULE_PACK_PAYLOAD_BYTES {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "payload_len: {payload_len} bytes exceeds maximum {MAX_RULE_PACK_PAYLOAD_BYTES}"
            ),
        });
    }

    let remaining = bytes.len().saturating_sub(cursor);
    if remaining < payload_len {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "payload: truncated data, expected {payload_len} bytes, got {remaining}"
            ),
        });
    }
    if remaining > payload_len {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "payload: unexpected trailing bytes, expected {payload_len} bytes, got {remaining}"
            ),
        });
    }

    let payload_bytes = &bytes[cursor..];
    let actual_hash = Sha256::digest(payload_bytes);
    if actual_hash.as_slice() != expected_hash {
        return Err(ProsodyError::RulePack {
            detail: "payload_sha256: hash mismatch".to_owned(),
        });
    }

    let (payload, unconsumed) = postcard::take_from_bytes::<RulePackPayload>(payload_bytes)
        .map_err(|err| ProsodyError::RulePack {
            detail: format!("payload: postcard decode failure: {err}"),
        })?;
    if !unconsumed.is_empty() {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "payload: {} trailing unconsumed bytes in postcard stream",
                unconsumed.len()
            ),
        });
    }

    validate_payload(&payload).map_err(|(field, detail)| ProsodyError::RulePack {
        detail: format!("{field}: {detail}"),
    })?;

    Ok(DecodedRulePack {
        format_major,
        format_minor,
        content_version,
        payload,
    })
}

pub(crate) fn validate_payload(payload: &RulePackPayload) -> Result<(), (String, String)> {
    if payload.languages.is_empty() {
        return Err((
            "languages".to_owned(),
            "rule pack must contain at least one language".to_owned(),
        ));
    }
    let mut seen_langs = BTreeSet::new();
    for (idx, lang) in payload.languages.iter().enumerate() {
        validate_language(lang)
            .map_err(|(field, msg)| (format!("languages[{idx}].{field}"), msg))?;
        if !seen_langs.insert(lang.language.as_str()) {
            return Err((
                format!("languages[{idx}].language"),
                format!("duplicate language '{}'", lang.language),
            ));
        }
    }

    let mut seen_metres = BTreeSet::new();
    for (idx, metre) in payload.metres.iter().enumerate() {
        validate_metre(metre, &seen_langs)
            .map_err(|(field, msg)| (format!("metres[{idx}].{field}"), msg))?;
        if !seen_metres.insert(metre.id.as_str()) {
            return Err((
                format!("metres[{idx}].id"),
                format!("duplicate metre '{}'", metre.id),
            ));
        }
    }
    Ok(())
}

pub(crate) fn validate_language(lang: &LanguageRulesFile) -> Result<(), (String, String)> {
    if lang.format_version != DATA_FORMAT_VERSION {
        return Err((
            "format_version".to_owned(),
            format!(
                "expected format_version {DATA_FORMAT_VERSION}, got {}",
                lang.format_version
            ),
        ));
    }
    if lang.language.trim().is_empty() {
        return Err((
            "language".to_owned(),
            "language code must not be empty".to_owned(),
        ));
    }
    if !is_nfc(&lang.language) {
        return Err((
            "language".to_owned(),
            format!("language code '{}' must be Unicode NFC", lang.language),
        ));
    }
    if !is_valid_language_code(&lang.language) {
        return Err((
            "language".to_owned(),
            format!(
                "language code '{}' must match ^[a-z]{{2,3}}(-[a-z0-9]+)*$",
                lang.language
            ),
        ));
    }
    if lang.vowels.is_empty() {
        return Err((
            "vowels".to_owned(),
            "vowels list must not be empty".to_owned(),
        ));
    }
    let mut vowel_set = BTreeSet::new();
    for (idx, v) in lang.vowels.iter().enumerate() {
        if v.chars().count() != 1
            || !is_nfc(v)
            || !v.chars().all(|c| c.is_alphabetic() && !c.is_uppercase())
        {
            return Err((
                format!("vowels[{idx}]"),
                format!("vowel '{v}' must be a single lowercase NFC alphabetic letter"),
            ));
        }
        if !vowel_set.insert(v.as_str()) {
            return Err((format!("vowels[{idx}]"), format!("duplicate vowel '{v}'")));
        }
    }
    validate_unique_strings("long_vowels", &lang.long_vowels, 1, true)?;
    validate_unique_strings("diphthongs", &lang.diphthongs, 2, false)?;
    for (idx, d) in lang.diphthongs.iter().enumerate() {
        if !d.chars().all(|c| {
            let mut buf = [0u8; 4];
            let letter: &str = c.encode_utf8(&mut buf);
            vowel_set.contains(letter) || lang.long_vowels.iter().any(|v| v == letter)
        }) {
            return Err((
                format!("diphthongs[{idx}]"),
                format!("diphthong '{d}' must contain only declared vowels"),
            ));
        }
    }
    validate_unique_strings("short_diphthongs", &lang.short_diphthongs, 2, true)?;
    for (idx, d) in lang.short_diphthongs.iter().enumerate() {
        if !lang.diphthongs.contains(d) {
            return Err((
                format!("short_diphthongs[{idx}]"),
                format!("short diphthong '{d}' must also be listed in diphthongs"),
            ));
        }
    }
    let prefixes: Vec<String> = lang
        .verse_prefixes
        .iter()
        .map(|rule| rule.prefix.clone())
        .collect();
    validate_unique_strings("verse_prefixes", &prefixes, 1, true)?;
    for (idx, rule) in lang.verse_prefixes.iter().enumerate() {
        let field = format!("verse_prefixes[{idx}].words");
        validate_unique_strings(&field, &rule.words, 1, true)?;
        if let Some(word) = rule.words.iter().find(|w| {
            w.strip_prefix(rule.prefix.as_str())
                .is_none_or(str::is_empty)
        }) {
            return Err((
                field,
                format!("'{word}' must begin with the prefix '{}'", rule.prefix),
            ));
        }
        if rule.source.trim().is_empty() {
            return Err((
                format!("verse_prefixes[{idx}].source"),
                "source citation must not be empty".to_owned(),
            ));
        }
    }
    if !(1..=64).contains(&lang.min_remainder_len) {
        return Err((
            "min_remainder_len".to_owned(),
            format!(
                "min_remainder_len must be in 1..=64, got {}",
                lang.min_remainder_len
            ),
        ));
    }
    for (k, v) in &lang.normalise {
        if k.is_empty() || !is_nfc(k) {
            return Err((
                "normalise".to_owned(),
                format!("normalise key '{k}' must be non-empty Unicode NFC"),
            ));
        }
        if !is_nfc(v) {
            return Err((
                "normalise".to_owned(),
                format!("normalise value '{v}' for '{k}' must be Unicode NFC"),
            ));
        }
    }
    for (k, v) in &lang.length_strip {
        if k.is_empty() || !is_nfc(k) {
            return Err((
                "length_strip".to_owned(),
                format!("length_strip key '{k}' must be non-empty Unicode NFC"),
            ));
        }
        if v.is_empty() || !is_nfc(v) {
            return Err((
                "length_strip".to_owned(),
                format!("length_strip value '{v}' for '{k}' must be non-empty Unicode NFC"),
            ));
        }
    }
    validate_unique_strings(
        "self_alliterating_clusters",
        &lang.self_alliterating_clusters,
        2,
        true,
    )?;
    let self_allit_set: BTreeSet<&str> = lang
        .self_alliterating_clusters
        .iter()
        .map(String::as_str)
        .collect();
    for (k, v) in &lang.cluster_staves {
        if k.chars().count() < 2 || !is_nfc(k) || !is_lowercase(k) {
            return Err((
                "cluster_staves".to_owned(),
                format!("cluster_staves key '{k}' must be lowercase NFC with length >= 2"),
            ));
        }
        if self_allit_set.contains(k.as_str()) {
            return Err((
                "cluster_staves".to_owned(),
                format!(
                    "cluster '{k}' must not appear in both cluster_staves and self_alliterating_clusters"
                ),
            ));
        }
        if v.is_empty() || !is_nfc(v) || !is_lowercase(v) {
            return Err((
                "cluster_staves".to_owned(),
                format!("cluster_staves value '{v}' for '{k}' must be non-empty lowercase NFC"),
            ));
        }
    }
    validate_unique_strings("verb_prefixes", &lang.verb_prefixes, 1, true)?;
    validate_unique_strings("other_prefixes", &lang.other_prefixes, 1, true)?;
    validate_unique_strings("norse_lost_initial", &lang.norse_lost_initial, 1, true)?;
    validate_unique_strings(
        "vowel_alliterating_glides",
        &lang.vowel_alliterating_glides,
        1,
        true,
    )?;
    validate_unique_strings(
        "rhyme_ignored_suffix_consonants",
        &lang.rhyme_ignored_suffix_consonants,
        1,
        true,
    )?;
    validate_unique_strings("rhyme_ignored_glides", &lang.rhyme_ignored_glides, 1, true)?;
    for (idx, eq) in lang.rhyme_vowel_equivalences.iter().enumerate() {
        if eq.vowels.len() < 2 {
            return Err((
                format!("rhyme_vowel_equivalences[{idx}].vowels"),
                "equivalence group must list at least two vowels".to_owned(),
            ));
        }
        validate_unique_strings(
            &format!("rhyme_vowel_equivalences[{idx}].vowels"),
            &eq.vowels,
            1,
            true,
        )?;
        if eq.source.trim().is_empty() {
            return Err((
                format!("rhyme_vowel_equivalences[{idx}].source"),
                "source citation must not be empty".to_owned(),
            ));
        }
        if eq.note.trim().is_empty() {
            return Err((
                format!("rhyme_vowel_equivalences[{idx}].note"),
                "assumption note must not be empty".to_owned(),
            ));
        }
    }
    for (idx, group) in lang.unstressed_word_groups.iter().enumerate() {
        if group.group.trim().is_empty() {
            return Err((
                format!("unstressed_word_groups[{idx}].group"),
                "group name must not be empty".to_owned(),
            ));
        }
        if group.source.trim().is_empty() {
            return Err((
                format!("unstressed_word_groups[{idx}].source"),
                "source citation must not be empty".to_owned(),
            ));
        }
        if group.words.is_empty() {
            return Err((
                format!("unstressed_word_groups[{idx}].words"),
                "words list must not be empty".to_owned(),
            ));
        }
        validate_unique_strings(
            &format!("unstressed_word_groups[{idx}].words"),
            &group.words,
            1,
            true,
        )?;
    }
    for (idx, rule) in lang.merged_words.iter().enumerate() {
        if rule.forms.len() != 2 || rule.forms.iter().any(|f| f.trim().is_empty()) {
            return Err((
                format!("merged_words[{idx}].forms"),
                "merged_words entry must have exactly two non-empty forms".to_owned(),
            ));
        }
        if rule.merged.trim().is_empty() {
            return Err((
                format!("merged_words[{idx}].merged"),
                "merged form must not be empty".to_owned(),
            ));
        }
        if rule.source.trim().is_empty() {
            return Err((
                format!("merged_words[{idx}].source"),
                "source citation must not be empty".to_owned(),
            ));
        }
    }
    Ok(())
}

pub(crate) fn validate_metre(
    metre: &MetreRulesFile,
    known_langs: &BTreeSet<&str>,
) -> Result<(), (String, String)> {
    if metre.format_version != DATA_FORMAT_VERSION {
        return Err((
            "format_version".to_owned(),
            format!(
                "expected format_version {DATA_FORMAT_VERSION}, got {}",
                metre.format_version
            ),
        ));
    }
    if !is_valid_metre_id(&metre.id) {
        return Err((
            "id".to_owned(),
            format!("metre id '{}' must match ^[a-z][a-z0-9_]*$", metre.id),
        ));
    }
    if metre.name.trim().is_empty() {
        return Err(("name".to_owned(), "metre name must not be empty".to_owned()));
    }
    if metre.description.trim().is_empty() {
        return Err((
            "description".to_owned(),
            "metre description must not be empty".to_owned(),
        ));
    }
    if metre.native_languages.is_empty() {
        return Err((
            "native_languages".to_owned(),
            "native_languages must not be empty".to_owned(),
        ));
    }
    let mut seen_native = BTreeSet::new();
    for (idx, lang) in metre.native_languages.iter().enumerate() {
        if !seen_native.insert(lang.as_str()) {
            return Err((
                format!("native_languages[{idx}]"),
                format!("duplicate native language '{lang}'"),
            ));
        }
        if !known_langs.contains(lang.as_str()) {
            return Err((
                format!("native_languages[{idx}]"),
                format!("unknown native language '{lang}'"),
            ));
        }
    }
    if !(1..=32).contains(&metre.stanza_lines) {
        return Err((
            "stanza_lines".to_owned(),
            format!("stanza_lines must be in 1..=32, got {}", metre.stanza_lines),
        ));
    }
    if metre.lines.is_empty() {
        return Err((
            "lines".to_owned(),
            "metre must declare at least one line rule".to_owned(),
        ));
    }
    for (idx, line) in metre.lines.iter().enumerate() {
        if line.min_stresses == 0 || line.min_stresses > line.max_stresses {
            return Err((
                format!("lines[{idx}].min_stresses"),
                "min_stresses must be >= 1 and <= max_stresses".to_owned(),
            ));
        }
        if line.min_positions == 0 || line.max_positions.is_some_and(|mx| line.min_positions > mx) {
            return Err((
                format!("lines[{idx}].min_positions"),
                "min_positions must be >= 1 and <= max_positions when bounded".to_owned(),
            ));
        }
        if line.min_staves == 0 || line.min_staves > line.max_staves {
            return Err((
                format!("lines[{idx}].min_staves"),
                "min_staves must be >= 1 and <= max_staves".to_owned(),
            ));
        }
        if line.rhythm_source.trim().is_empty() || line.stave_source.trim().is_empty() {
            return Err((
                format!("lines[{idx}]"),
                "rhythm_source and stave_source must not be empty".to_owned(),
            ));
        }
    }
    if metre.sources.is_empty() || metre.sources.iter().any(|s| s.trim().is_empty()) {
        return Err((
            "sources".to_owned(),
            "metre must declare at least one non-empty source".to_owned(),
        ));
    }
    Ok(())
}

fn validate_unique_strings(
    field: &str,
    items: &[String],
    min_chars: usize,
    require_lowercase: bool,
) -> Result<(), (String, String)> {
    let mut seen = BTreeSet::new();
    for (idx, item) in items.iter().enumerate() {
        if item.chars().count() < min_chars || !is_nfc(item) {
            return Err((
                format!("{field}[{idx}]"),
                format!("value '{item}' must be Unicode NFC with at least {min_chars} characters"),
            ));
        }
        if require_lowercase && !is_lowercase(item) {
            return Err((
                format!("{field}[{idx}]"),
                format!("value '{item}' must be lowercase"),
            ));
        }
        if !seen.insert(item.as_str()) {
            return Err((
                format!("{field}[{idx}]"),
                format!("duplicate value '{item}'"),
            ));
        }
    }
    Ok(())
}

fn is_lowercase(s: &str) -> bool {
    s.chars().all(|c| !c.is_uppercase())
}

fn is_valid_metre_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub(crate) fn is_valid_language_code(code: &str) -> bool {
    let mut parts = code.split('-');
    let Some(primary) = parts.next() else {
        return false;
    };
    let valid_primary =
        (2..=3).contains(&primary.len()) && primary.bytes().all(|b| b.is_ascii_lowercase());
    valid_primary
        && parts.all(|subtag| {
            !subtag.is_empty()
                && subtag
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

pub(crate) fn is_valid_content_version(v: &str) -> bool {
    let mut parts = v.split('.');
    let (Some(year), Some(month), Some(counter), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    year.len() == 4
        && year.bytes().all(|b| b.is_ascii_digit())
        && month.len() == 2
        && month.bytes().all(|b| b.is_ascii_digit())
        && matches!(month.parse::<u8>(), Ok(1..=12))
        && !counter.is_empty()
        && !counter.starts_with('0')
        && counter.bytes().all(|b| b.is_ascii_digit())
}

fn read_exact<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    len: usize,
    field: &str,
) -> Result<&'a [u8], ProsodyError> {
    let end = cursor.saturating_add(len);
    if end > bytes.len() {
        return Err(ProsodyError::RulePack {
            detail: format!(
                "{field}: truncated header, needed {end} bytes, got {}",
                bytes.len()
            ),
        });
    }
    let slice = &bytes[*cursor..end];
    *cursor = end;
    Ok(slice)
}

fn read_u16(bytes: &[u8], cursor: &mut usize, field: &str) -> Result<u16, ProsodyError> {
    let raw = read_exact(bytes, cursor, 2, field)?;
    Ok(u16::from_le_bytes([raw[0], raw[1]]))
}

fn read_u32(bytes: &[u8], cursor: &mut usize, field: &str) -> Result<u32, ProsodyError> {
    let raw = read_exact(bytes, cursor, 4, field)?;
    Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
}
