use std::collections::BTreeMap;

use proptest::prelude::*;
use sha2::{Digest, Sha256};
use wurda_prosody::{
    BUILTIN_RULE_PACK, DATA_FORMAT_VERSION, LanguageRulesFile, MAX_RULE_PACK_PAYLOAD_BYTES,
    Prosody, ProsodyError, RULE_PACK_FORMAT_MAJOR, RULE_PACK_FORMAT_MINOR, RULE_PACK_MAGIC,
    RulePackPayload, decode_rule_pack,
};

fn build_pack(
    magic: &[u8; 8],
    format_major: u16,
    format_minor: u16,
    content_version: &[u8],
    payload_bytes: &[u8],
    declared_payload_len: Option<u32>,
) -> Vec<u8> {
    let hash = Sha256::digest(payload_bytes);
    let version_len = u16::try_from(content_version.len()).expect("version len fits in u16");
    let payload_len = declared_payload_len
        .unwrap_or_else(|| u32::try_from(payload_bytes.len()).expect("payload len fits in u32"));
    let mut out = Vec::new();
    out.extend_from_slice(magic);
    out.extend_from_slice(&format_major.to_le_bytes());
    out.extend_from_slice(&format_minor.to_le_bytes());
    out.extend_from_slice(&version_len.to_le_bytes());
    out.extend_from_slice(content_version);
    out.extend_from_slice(&hash);
    out.extend_from_slice(&payload_len.to_le_bytes());
    out.extend_from_slice(payload_bytes);
    out
}

fn valid_payload_bytes(languages: Vec<LanguageRulesFile>) -> Vec<u8> {
    postcard::to_stdvec(&RulePackPayload {
        languages,
        metres: Vec::new(),
    })
    .expect("serialize test payload")
}

fn default_lang(code: &str, format_version: u16) -> LanguageRulesFile {
    LanguageRulesFile {
        format_version,
        language: code.to_owned(),
        vowels: vec!["a", "e", "i", "o", "u"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        long_vowels: Vec::new(),
        diphthongs: vec!["ai", "au", "eu", "iu"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        length_strip: BTreeMap::from([("ā".to_owned(), "a".to_owned())]),
        normalise: BTreeMap::from([("ƕ".to_owned(), "hw".to_owned())]),
        self_alliterating_clusters: vec!["sp", "st", "sk"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        cluster_staves: BTreeMap::from([("hw".to_owned(), "h".to_owned())]),
        verb_prefixes: vec!["ga".to_owned()],
        other_prefixes: vec!["ga".to_owned()],
        min_remainder_len: 3,
        norse_lost_initial: vec!["j".to_owned()],
        vowel_alliterating_glides: Vec::new(),
        rhyme_ignored_suffix_consonants: Vec::new(),
        rhyme_ignored_glides: Vec::new(),
        rhyme_vowel_equivalences: Vec::new(),
        unstressed_word_groups: Vec::new(),
        merged_words: Vec::new(),
        short_diphthongs: Vec::new(),
        verse_prefixes: Vec::new(),
        yielding_verb_source: String::new(),
    }
}

#[test]
fn builtin_loads_and_lists_gem_pro() {
    let prosody = Prosody::builtin();
    assert_eq!(prosody.rule_pack_version(), "2026.12.6");
    assert_eq!(prosody.languages(), vec!["ang", "gem-pro", "non"]);
    assert_eq!(prosody.metres().len(), 6);
}

#[test]
fn from_rule_pack_round_trips_builtin_bytes() {
    let prosody = Prosody::from_rule_pack(BUILTIN_RULE_PACK).expect("valid builtin pack");
    assert_eq!(prosody.rule_pack_version(), "2026.12.6");
    assert_eq!(prosody.languages(), vec!["ang", "gem-pro", "non"]);

    let decoded = decode_rule_pack(BUILTIN_RULE_PACK).expect("decode builtin pack");
    assert_eq!(decoded.format_major, RULE_PACK_FORMAT_MAJOR);
    assert_eq!(decoded.format_major, 3);
    assert_eq!(decoded.format_minor, RULE_PACK_FORMAT_MINOR);
    assert_eq!(decoded.content_version, "2026.12.6");
    assert_eq!(decoded.payload.languages.len(), 3);
    assert_eq!(decoded.payload.languages[1].language, "gem-pro");
    assert_eq!(decoded.payload.languages[2].language, "non");
    assert_eq!(decoded.payload.metres.len(), 6);
}

#[test]
fn toml_data_files_match_builtin_pack() {
    let pack_src = include_str!("../data/pack.toml");
    let lang_src = include_str!("../data/gem-pro.toml");

    let pack_val: toml::Value = toml::from_str(pack_src).expect("valid pack.toml");
    let lang_val: toml::Value = toml::from_str(lang_src).expect("valid gem-pro.toml");

    let prosody = Prosody::builtin();
    assert_eq!(
        pack_val["content_version"].as_str(),
        Some(prosody.rule_pack_version())
    );
    assert_eq!(
        pack_val["format_version"].as_integer(),
        Some(i64::from(DATA_FORMAT_VERSION))
    );
    assert_eq!(lang_val["language"].as_str(), Some("gem-pro"));
    assert_eq!(
        lang_val["format_version"].as_integer(),
        Some(i64::from(DATA_FORMAT_VERSION))
    );
}

#[test]
fn from_rule_pack_rejects_bad_magic_and_hash() {
    let err = Prosody::from_rule_pack(b"BADMAGIC").expect_err("bad magic");
    assert!(matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("magic")));

    let mut corrupted = BUILTIN_RULE_PACK.to_vec();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0xff;
    let err = Prosody::from_rule_pack(&corrupted).expect_err("hash mismatch");
    assert!(
        matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("payload_sha256"))
    );
}

#[test]
fn decode_rule_pack_rejects_every_truncation_and_trailing_bytes() {
    for len in 0..BUILTIN_RULE_PACK.len() {
        let err =
            decode_rule_pack(&BUILTIN_RULE_PACK[..len]).expect_err("truncated rule pack must fail");
        assert!(
            matches!(err, ProsodyError::RulePack { .. }),
            "len {len}: unexpected error {err}"
        );
    }

    let mut with_trailing = BUILTIN_RULE_PACK.to_vec();
    with_trailing.push(0x00);
    let err = decode_rule_pack(&with_trailing).expect_err("trailing byte must fail");
    assert!(matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("trailing")));
}

#[test]
fn decode_rule_pack_rejects_header_and_size_errors() {
    let payload = valid_payload_bytes(vec![default_lang("gem-pro", DATA_FORMAT_VERSION)]);

    // Wrong format_major (old v1, v3, unknown v99)
    for bad_ver_num in [1u16, RULE_PACK_FORMAT_MAJOR + 1, 99] {
        let bad_major = build_pack(
            RULE_PACK_MAGIC,
            bad_ver_num,
            RULE_PACK_FORMAT_MINOR,
            b"2026.12.4",
            &payload,
            None,
        );
        let err = decode_rule_pack(&bad_major).expect_err("wrong major");
        assert!(
            matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("format_major")),
            "major {bad_ver_num}: {err}"
        );
    }

    // content_version_len == 0
    let zero_ver = build_pack(
        RULE_PACK_MAGIC,
        RULE_PACK_FORMAT_MAJOR,
        RULE_PACK_FORMAT_MINOR,
        b"",
        &payload,
        None,
    );
    let err = decode_rule_pack(&zero_ver).expect_err("empty content_version");
    assert!(
        matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("content_version_len"))
    );

    // content_version_len > 64
    let long_ver = [b'1'; 65];
    let over_ver = build_pack(
        RULE_PACK_MAGIC,
        RULE_PACK_FORMAT_MAJOR,
        RULE_PACK_FORMAT_MINOR,
        &long_ver,
        &payload,
        None,
    );
    let err = decode_rule_pack(&over_ver).expect_err("oversized content_version");
    assert!(
        matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("content_version_len"))
    );

    // Invalid UTF-8 in content_version
    let non_utf8_ver = build_pack(
        RULE_PACK_MAGIC,
        RULE_PACK_FORMAT_MAJOR,
        RULE_PACK_FORMAT_MINOR,
        &[0xff, 0xfe],
        &payload,
        None,
    );
    let err = decode_rule_pack(&non_utf8_ver).expect_err("non-utf8 content_version");
    assert!(
        matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("content_version"))
    );

    // Invalid content_version formats
    for bad in [
        "2026.13.1",
        "2026.00.1",
        "2026.12.01",
        "2026.12",
        "26.12.1",
        "not-a-version",
    ] {
        let pack = build_pack(
            RULE_PACK_MAGIC,
            RULE_PACK_FORMAT_MAJOR,
            RULE_PACK_FORMAT_MINOR,
            bad.as_bytes(),
            &payload,
            None,
        );
        let err = decode_rule_pack(&pack).expect_err("invalid content_version format");
        assert!(
            matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("content_version")),
            "{bad}: {err}"
        );
    }

    // Oversized declared payload_len > MAX_RULE_PACK_PAYLOAD_BYTES
    let oversized_len = u32::try_from(MAX_RULE_PACK_PAYLOAD_BYTES + 1).expect("fits u32");
    let oversized = build_pack(
        RULE_PACK_MAGIC,
        RULE_PACK_FORMAT_MAJOR,
        RULE_PACK_FORMAT_MINOR,
        b"2026.12.2",
        &payload,
        Some(oversized_len),
    );
    let err = decode_rule_pack(&oversized).expect_err("oversized payload_len");
    assert!(matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("payload_len")));

    // Trailing unconsumed byte inside postcard stream (with valid SHA-256)
    let mut padded_payload = payload;
    padded_payload.push(0x42);
    let padded = build_pack(
        RULE_PACK_MAGIC,
        RULE_PACK_FORMAT_MAJOR,
        RULE_PACK_FORMAT_MINOR,
        b"2026.12.2",
        &padded_payload,
        None,
    );
    let err = decode_rule_pack(&padded).expect_err("unconsumed postcard trailing byte");
    assert!(matches!(err, ProsodyError::RulePack { ref detail } if detail.contains("unconsumed")));
}

#[test]
fn decode_rule_pack_rejects_payload_validation_errors() {
    let mut empty_vowels = default_lang("gem-pro", DATA_FORMAT_VERSION);
    empty_vowels.vowels.clear();

    let mut bad_diphthong = default_lang("gem-pro", DATA_FORMAT_VERSION);
    bad_diphthong.diphthongs = vec!["ax".to_owned()];

    let mut zero_min_len = default_lang("gem-pro", DATA_FORMAT_VERSION);
    zero_min_len.min_remainder_len = 0;

    let mut dup_prefix = default_lang("gem-pro", DATA_FORMAT_VERSION);
    dup_prefix.verb_prefixes = vec!["ga".to_owned(), "ga".to_owned()];

    let mut over_min_len = default_lang("gem-pro", DATA_FORMAT_VERSION);
    over_min_len.min_remainder_len = 65;

    let mut non_nfc_norm_key = default_lang("gem-pro", DATA_FORMAT_VERSION);
    non_nfc_norm_key
        .normalise
        .insert("a\u{0304}".to_owned(), "a".to_owned());

    let mut non_nfc_norm_val = default_lang("gem-pro", DATA_FORMAT_VERSION);
    non_nfc_norm_val
        .normalise
        .insert("x".to_owned(), "a\u{0304}".to_owned());

    let mut empty_len_key = default_lang("gem-pro", DATA_FORMAT_VERSION);
    empty_len_key
        .length_strip
        .insert(String::new(), "a".to_owned());

    let mut non_nfc_len_key = default_lang("gem-pro", DATA_FORMAT_VERSION);
    non_nfc_len_key
        .length_strip
        .insert("a\u{0304}".to_owned(), "a".to_owned());

    let mut empty_len_val = default_lang("gem-pro", DATA_FORMAT_VERSION);
    empty_len_val
        .length_strip
        .insert("ā".to_owned(), String::new());

    let mut non_nfc_len_val = default_lang("gem-pro", DATA_FORMAT_VERSION);
    non_nfc_len_val
        .length_strip
        .insert("ō".to_owned(), "o\u{0328}".to_owned());

    let mut upper_cluster_key = default_lang("gem-pro", DATA_FORMAT_VERSION);
    upper_cluster_key
        .cluster_staves
        .insert("HW".to_owned(), "h".to_owned());

    let mut short_cluster_key = default_lang("gem-pro", DATA_FORMAT_VERSION);
    short_cluster_key
        .cluster_staves
        .insert("h".to_owned(), "h".to_owned());

    let mut empty_cluster_val = default_lang("gem-pro", DATA_FORMAT_VERSION);
    empty_cluster_val
        .cluster_staves
        .insert("hl".to_owned(), String::new());

    let mut upper_self_allit = default_lang("gem-pro", DATA_FORMAT_VERSION);
    upper_self_allit
        .self_alliterating_clusters
        .push("SP".to_owned());

    let mut short_self_allit = default_lang("gem-pro", DATA_FORMAT_VERSION);
    short_self_allit
        .self_alliterating_clusters
        .push("s".to_owned());

    let mut overlap_cluster = default_lang("gem-pro", DATA_FORMAT_VERSION);
    overlap_cluster
        .cluster_staves
        .insert("st".to_owned(), "s".to_owned());

    let mut upper_norse = default_lang("gem-pro", DATA_FORMAT_VERSION);
    upper_norse.norse_lost_initial = vec!["J".to_owned()];

    let mut dup_norse = default_lang("gem-pro", DATA_FORMAT_VERSION);
    dup_norse.norse_lost_initial = vec!["j".to_owned(), "j".to_owned()];

    let cases = [
        ("empty languages", vec![], "languages"),
        (
            "duplicate language",
            vec![
                default_lang("gem-pro", DATA_FORMAT_VERSION),
                default_lang("gem-pro", DATA_FORMAT_VERSION),
            ],
            "duplicate language",
        ),
        (
            "wrong data format_version",
            vec![default_lang("gem-pro", DATA_FORMAT_VERSION + 1)],
            "format_version",
        ),
        (
            "empty language code",
            vec![default_lang("", DATA_FORMAT_VERSION)],
            "language",
        ),
        (
            "whitespace padded language code",
            vec![default_lang(" gem-pro ", DATA_FORMAT_VERSION)],
            "language",
        ),
        (
            "uppercase newline language code",
            vec![default_lang("GEM PRO\n", DATA_FORMAT_VERSION)],
            "language",
        ),
        (
            "single letter language code",
            vec![default_lang("a", DATA_FORMAT_VERSION)],
            "language",
        ),
        (
            "double hyphen language code",
            vec![default_lang("gem--pro", DATA_FORMAT_VERSION)],
            "language",
        ),
        (
            "trailing hyphen language code",
            vec![default_lang("gem-pro-", DATA_FORMAT_VERSION)],
            "language",
        ),
        ("empty vowels", vec![empty_vowels], "vowels"),
        ("bad diphthong", vec![bad_diphthong], "diphthongs"),
        (
            "zero min_remainder_len",
            vec![zero_min_len],
            "min_remainder_len",
        ),
        (
            "min_remainder_len 65",
            vec![over_min_len],
            "min_remainder_len",
        ),
        ("non-NFC normalise key", vec![non_nfc_norm_key], "normalise"),
        (
            "non-NFC normalise value",
            vec![non_nfc_norm_val],
            "normalise",
        ),
        (
            "empty length_strip key",
            vec![empty_len_key],
            "length_strip",
        ),
        (
            "non-NFC length_strip key",
            vec![non_nfc_len_key],
            "length_strip",
        ),
        (
            "empty length_strip value",
            vec![empty_len_val],
            "length_strip",
        ),
        (
            "non-NFC length_strip value",
            vec![non_nfc_len_val],
            "length_strip",
        ),
        (
            "uppercase cluster_staves key",
            vec![upper_cluster_key],
            "cluster_staves",
        ),
        (
            "one-letter cluster_staves key",
            vec![short_cluster_key],
            "cluster_staves",
        ),
        (
            "empty cluster_staves value",
            vec![empty_cluster_val],
            "cluster_staves",
        ),
        (
            "uppercase self_alliterating_clusters",
            vec![upper_self_allit],
            "self_alliterating_clusters",
        ),
        (
            "one-letter self_alliterating_clusters",
            vec![short_self_allit],
            "self_alliterating_clusters",
        ),
        (
            "overlapping cluster_staves and self_alliterating_clusters",
            vec![overlap_cluster],
            "both cluster_staves and self_alliterating_clusters",
        ),
        (
            "uppercase norse_lost_initial",
            vec![upper_norse],
            "norse_lost_initial",
        ),
        (
            "duplicate norse_lost_initial",
            vec![dup_norse],
            "norse_lost_initial",
        ),
        ("duplicate verb prefix", vec![dup_prefix], "verb_prefixes"),
    ];

    for (label, langs, expected_substr) in cases {
        let payload = valid_payload_bytes(langs);
        let pack = build_pack(
            RULE_PACK_MAGIC,
            RULE_PACK_FORMAT_MAJOR,
            RULE_PACK_FORMAT_MINOR,
            b"2026.12.2",
            &payload,
            None,
        );
        let err = decode_rule_pack(&pack).expect_err(label);
        assert!(
            matches!(err, ProsodyError::RulePack { ref detail } if detail.contains(expected_substr)),
            "{label}: unexpected error {err}"
        );
    }
}

#[cfg(feature = "authoring")]
mod authoring_tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use wurda_prosody::authoring::{
        AuthoringErrorKind, compile_rule_pack_from_dir, parse_language, parse_pack,
    };

    const VALID_LANG_BODY: &str = "\
vowels = [\"a\", \"e\", \"i\", \"o\", \"u\"]
diphthongs = [\"ai\"]
self_alliterating_clusters = [\"st\"]
verb_prefixes = [\"ga\"]
other_prefixes = [\"ga\"]
min_remainder_len = 3
norse_lost_initial = [\"j\"]
[normalise]
[length_strip]
[cluster_staves]
";

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "wurda-prosody-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn parse_pack_rejects_schema_and_unknown_fields() {
        let ok = parse_pack(
            "pack.toml",
            "format_version = 1\ncontent_version = \"2026.12.2\"\n",
        )
        .expect("valid pack.toml");
        assert_eq!(ok.content_version, "2026.12.2");

        let bad_ver = parse_pack(
            "pack.toml",
            "format_version = 1\ncontent_version = \"2026.13.1\"\n",
        )
        .expect_err("invalid content_version must fail schema");
        assert_eq!(bad_ver.kind, AuthoringErrorKind::SchemaValidation);

        let unknown = parse_pack(
            "pack.toml",
            "format_version = 1\ncontent_version = \"2026.12.2\"\nextra = true\n",
        )
        .expect_err("unknown field must fail schema");
        assert_eq!(unknown.kind, AuthoringErrorKind::SchemaValidation);

        let bad_toml = parse_pack("pack.toml", "not = valid = toml")
            .expect_err("invalid toml syntax must fail");
        assert_eq!(bad_toml.kind, AuthoringErrorKind::TomlParse);
    }

    #[test]
    fn parse_language_rejects_malformed_codes_and_unknown_fields() {
        let ok = parse_language(
            "gem-pro.toml",
            &format!("format_version = 1\nlanguage = \"gem-pro\"\n{VALID_LANG_BODY}"),
        )
        .expect("valid language toml");
        assert_eq!(ok.language, "gem-pro");

        for bad in [
            format!("format_version = 1\nlanguage = \" gem-pro \"\n{VALID_LANG_BODY}"),
            format!("format_version = 1\nlanguage = \"GEM-PRO\"\n{VALID_LANG_BODY}"),
            format!("format_version = 1\nlanguage = \"a\"\n{VALID_LANG_BODY}"),
            format!("format_version = 2\nlanguage = \"gem-pro\"\n{VALID_LANG_BODY}"),
            format!("format_version = 1\n{VALID_LANG_BODY}"),
            format!("format_version = 1\nlanguage = \"gem-pro\"\nextra = 1\n{VALID_LANG_BODY}"),
            "format_version = 1\nlanguage = \"gem-pro\"\nvowels = [\"a\"]\n".to_owned(),
        ] {
            let err =
                parse_language("bad.toml", &bad).expect_err("invalid language must fail schema");
            assert_eq!(err.kind, AuthoringErrorKind::SchemaValidation, "{bad}");
        }
    }

    #[test]
    fn compile_rule_pack_from_dir_rejects_filename_mismatch_and_empty_dir() {
        let empty_dir = unique_temp_dir("empty");
        fs::write(
            empty_dir.join("pack.toml"),
            "format_version = 1\ncontent_version = \"2026.12.2\"\n",
        )
        .expect("write pack.toml");
        let empty_err =
            compile_rule_pack_from_dir(&empty_dir, "2026.12.2").expect_err("empty data dir");
        assert_eq!(empty_err.kind, AuthoringErrorKind::Integrity);
        let _ = fs::remove_dir_all(&empty_dir);

        let mismatch_dir = unique_temp_dir("mismatch");
        fs::write(
            mismatch_dir.join("pack.toml"),
            "format_version = 1\ncontent_version = \"2026.12.2\"\n",
        )
        .expect("write pack.toml");
        fs::write(
            mismatch_dir.join("wrong-name.toml"),
            format!("format_version = 1\nlanguage = \"gem-pro\"\n{VALID_LANG_BODY}"),
        )
        .expect("write wrong-name.toml");
        let mismatch_err =
            compile_rule_pack_from_dir(&mismatch_dir, "2026.12.2").expect_err("filename mismatch");
        assert_eq!(mismatch_err.kind, AuthoringErrorKind::Integrity);
        assert!(mismatch_err.message.contains("does not match language"));
        let _ = fs::remove_dir_all(&mismatch_dir);
    }
}

proptest! {
    #[test]
    fn decode_rule_pack_never_panics_on_arbitrary_bytes(data in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = decode_rule_pack(&data);
    }

    #[test]
    fn decode_rule_pack_never_panics_on_mutated_builtin(
        idx in 0usize..BUILTIN_RULE_PACK.len(),
        xor in 1u8..=u8::MAX,
    ) {
        let mut mutated = BUILTIN_RULE_PACK.to_vec();
        mutated[idx] ^= xor;
        let _ = decode_rule_pack(&mutated);
    }
}
