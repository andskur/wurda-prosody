use wurda_prosody::{BUILTIN_RULE_PACK, Prosody, ProsodyError};

#[test]
fn builtin_loads_and_lists_gem_pro() {
    let prosody = Prosody::builtin();
    assert_eq!(prosody.rule_pack_version(), "2026.12.1");
    assert_eq!(prosody.languages(), vec!["gem-pro"]);
}

#[test]
fn from_rule_pack_round_trips_builtin_bytes() {
    let prosody = Prosody::from_rule_pack(BUILTIN_RULE_PACK).expect("valid builtin pack");
    assert_eq!(prosody.rule_pack_version(), "2026.12.1");
    assert_eq!(prosody.languages(), vec!["gem-pro"]);
}

#[test]
fn from_rule_pack_rejects_bad_magic_and_hash() {
    let err = Prosody::from_rule_pack(b"BADMAGIC").expect_err("bad magic");
    assert!(matches!(err, ProsodyError::RulePack { .. }));

    let mut corrupted = BUILTIN_RULE_PACK.to_vec();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0xff;
    let err = Prosody::from_rule_pack(&corrupted).expect_err("hash mismatch");
    assert!(matches!(err, ProsodyError::RulePack { .. }));
}
