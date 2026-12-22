use std::collections::BTreeSet;

use proptest::prelude::*;
use wurda_prosody::{Prosody, ProsodyError, ProsodyOptions, RhymeKind, Rime, Stave, Stressed};

const LANG: &str = "gem-pro";

fn engine() -> &'static Prosody {
    Prosody::builtin()
}

fn stressed(lemma: &str, is_verb: bool, opts: ProsodyOptions, lemmas: &[&str]) -> Stressed {
    let set: BTreeSet<&str> = lemmas.iter().copied().collect();
    engine()
        .stressed_part(LANG, lemma, is_verb, opts, |cand| set.contains(cand))
        .expect("valid lang")
        .expect("non-affix lemma")
}

fn stave_of(lemma: &str, opts: ProsodyOptions) -> Stave {
    let s = stressed(lemma, false, opts, &[]);
    engine()
        .stave(&s, opts)
        .expect("valid lang")
        .expect("stave")
}

fn rime_of(lemma: &str, opts: ProsodyOptions) -> Rime {
    let s = stressed(lemma, false, opts, &[]);
    engine().rime(&s, opts).expect("valid lang").expect("rime")
}

#[test]
fn alliteration_pairs_and_flags() {
    let p = engine();
    let opts = ProsodyOptions::default();

    for (a, b) in [
        ("harjaz", "hildiz"),
        ("harjaz", "hrabnaz"),
        ("harjaz", "hlaibaz"),
        ("harjaz", "hwītaz"),
        ("harjaz", "hnīwaną"),
        ("kwenǭ", "karjaną"),
        ("stainaz", "stīgijaną"),
        ("stainaz", "stīganą"),
        ("arjaz", "ebnaz"),
        ("arjaz", "aihtiz"),
    ] {
        assert!(
            p.alliterates(&stave_of(a, opts), &stave_of(b, opts), opts),
            "{a}/{b}"
        );
    }
    for (a, b) in [
        ("stainaz", "swerdą"),
        ("stainaz", "spadô"),
        ("stainaz", "skalō"),
        ("spadô", "skalō"),
        ("jērą", "arjaz"),
        ("jērą", "ebnaz"),
    ] {
        assert!(
            !p.alliterates(&stave_of(a, opts), &stave_of(b, opts), opts),
            "{a}/{b}"
        );
    }

    assert_eq!(stave_of("harjaz", opts), Stave::Consonant("h".to_owned()));
    assert_eq!(stave_of("stainaz", opts), Stave::Consonant("st".to_owned()));
    assert_eq!(stave_of("kwenǭ", opts), Stave::Consonant("k".to_owned()));
    assert_eq!(stave_of("arjaz", opts), Stave::Vowel("a".to_owned()));
    assert_eq!(stave_of("aihtiz", opts), Stave::Vowel("ai".to_owned()));

    let same = ProsodyOptions {
        same_vowel: true,
        ..opts
    };
    assert!(!p.alliterates(&stave_of("arjaz", same), &stave_of("ebnaz", same), same));
    assert!(!p.alliterates(&stave_of("arjaz", same), &stave_of("aihtiz", same), same));
    assert!(p.alliterates(&stave_of("arjaz", same), &stave_of("āraz", same), same));
    // Long vowel followed by i/u is hiatus in both stave and rime.
    assert_eq!(stave_of("āiz", same), Stave::Vowel("a".to_owned()));
    assert_eq!(
        rime_of("āiz", opts),
        Rime {
            nucleus: "ā".to_owned(),
            coda: String::new(),
        }
    );
    assert!(p.alliterates(&stave_of("āiz", same), &stave_of("arjaz", same), same));
    assert!(!p.alliterates(&stave_of("āiz", same), &stave_of("aihtiz", same), same));

    let norse = ProsodyOptions {
        norse: true,
        ..opts
    };
    assert_eq!(stave_of("jērą", norse), Stave::Vowel("e".to_owned()));
    assert!(p.alliterates(&stave_of("jērą", norse), &stave_of("arjaz", norse), norse));
    assert!(p.alliterates(&stave_of("jērą", norse), &stave_of("ebnaz", norse), norse));
    assert_eq!(stave_of("jrab", norse), Stave::Consonant("j".to_owned()));

    let norse_same = ProsodyOptions {
        norse: true,
        same_vowel: true,
        ..opts
    };
    assert!(p.alliterates(
        &stave_of("jērą", norse_same),
        &stave_of("ebnaz", norse_same),
        norse_same
    ));
    assert!(!p.alliterates(
        &stave_of("jērą", norse_same),
        &stave_of("arjaz", norse_same),
        norse_same
    ));
}

#[test]
fn normalisation_and_prefix_skipping() {
    let p = engine();
    let opts = ProsodyOptions::default();

    assert_eq!(stressed("*ƀanđǥ", false, opts, &[]).remainder, "bandg");
    assert_eq!(stave_of("*ƀanđǥ", opts), Stave::Consonant("b".to_owned()));
    assert_eq!(stressed("*ƕĪtaz", false, opts, &[]).remainder, "hwītaz");
    assert_eq!(stave_of("*ƕĪtaz", opts), Stave::Consonant("h".to_owned()));
    assert_eq!(
        rime_of("*ƕĪtaz", opts),
        Rime {
            nucleus: "ī".to_owned(),
            coda: "t".to_owned()
        }
    );
    assert_eq!(stressed("*hē₂r", false, opts, &[]).remainder, "hēr");
    assert_eq!(
        rime_of("*hē₂r", opts),
        Rime {
            nucleus: "ē".to_owned(),
            coda: "r".to_owned()
        }
    );
    assert_eq!(
        stave_of("ginn(ij)az", opts),
        Stave::Consonant("g".to_owned())
    );
    assert_eq!(
        rime_of("ginn(ij)az", opts),
        Rime {
            nucleus: "i".to_owned(),
            coda: "nn".to_owned()
        }
    );

    let gahauz = stressed("gahauzijaną", true, opts, &["hauzijaną"]);
    assert_eq!(gahauz.skipped_prefix.as_deref(), Some("ga"));
    assert_eq!(
        p.stave(&gahauz, opts).expect("ok"),
        Some(Stave::Consonant("h".to_owned()))
    );
    assert_eq!(
        p.rime(&gahauz, opts).expect("ok"),
        Some(Rime {
            nucleus: "au".to_owned(),
            coda: "z".to_owned()
        })
    );

    let gast = stressed("gastiz", false, opts, &["hauzijaną"]);
    assert_eq!(gast.skipped_prefix, None);
    assert_eq!(
        p.stave(&gast, opts).expect("ok"),
        Some(Stave::Consonant("g".to_owned()))
    );
    assert_eq!(p.normalise(LANG, "*Þunraz").expect("ok"), "þunraz");
    assert_eq!(p.normalise(LANG, "*hē₂r").expect("ok"), "hēr");
    assert_eq!(p.normalise(LANG, "*ƕītaz").expect("ok"), "hwītaz");
    assert_eq!(
        stressed("gaburþiz", false, opts, &["burþiz"])
            .skipped_prefix
            .as_deref(),
        Some("ga")
    );
    assert_eq!(
        stressed("fraberaną", false, opts, &["beraną"]).skipped_prefix,
        None
    );
    assert_eq!(
        stressed("andabindaną", false, opts, &["bindaną", "abindaną"]).skipped_prefix,
        None
    );

    for (word, prefix, root) in [
        ("andabindaną", "anda", "bindaną"),
        ("andbindaną", "and", "bindaną"),
        ("anabeudaną", "ana", "beudaną"),
        ("fraberaną", "fra", "beraną"),
        ("gahauzijaną", "ga", "hauzijaną"),
        ("bibindaną", "bi", "bindaną"),
        ("uzberaną", "uz", "beraną"),
        ("atberaną", "at", "beraną"),
    ] {
        let s = stressed(word, true, opts, &[root, "abindaną"]);
        assert_eq!(s.skipped_prefix.as_deref(), Some(prefix), "{word}");
        assert_eq!(s.remainder, root);
    }

    for blocked in [
        "ananą",
        "gāną",
        "ana handų ganganą",
        "ga-hauz",
        "ga\u{0331}bind",
    ] {
        let s = p
            .stressed_part(LANG, blocked, true, opts, |_| true)
            .expect("ok")
            .expect("some");
        assert_eq!(s.skipped_prefix, None, "{blocked}");
    }

    let no_skip = ProsodyOptions {
        prefix_skip: false,
        ..opts
    };
    let unskipped = stressed("gahauzijaną", true, no_skip, &["hauzijaną"]);
    assert_eq!(unskipped.skipped_prefix, None);
    assert_eq!(
        p.stave(&unskipped, no_skip).expect("ok"),
        Some(Stave::Consonant("g".to_owned()))
    );
}

#[test]
fn rhyme_full_half_and_loose_rules() {
    let p = engine();
    let opts = ProsodyOptions::default();

    for (a, b) in [
        ("harjaz", "warjaz"),
        ("harjaz", "farjaną"),
        ("harjaz", "karjaną"),
        ("harjaz", "swarjaną"),
        ("harjaz", "arjaz"),
        ("harjaz", "hwarjaz"),
        ("haitaną", "baitaz"),
    ] {
        assert!(
            p.rhymes(
                LANG,
                &rime_of(a, opts),
                &rime_of(b, opts),
                RhymeKind::Full,
                opts
            )
            .expect("ok"),
            "{a}/{b}"
        );
    }
    for (a, b) in [
        ("haitaną", "hatizą"),
        ("haitaną", "hataz"),
        ("harjaz", "hārjaz"),
        ("harjaz", "hurjaz"),
    ] {
        assert!(
            !p.rhymes(
                LANG,
                &rime_of(a, opts),
                &rime_of(b, opts),
                RhymeKind::Full,
                opts
            )
            .expect("ok"),
            "{a}/{b}"
        );
    }
    for (a, b) in [
        ("harjaz", "hurjaz"),
        ("harjaz", "burjaną"),
        ("harjaz", "spurjaną"),
        ("harjaz", "sturjô"),
    ] {
        assert!(
            p.rhymes(
                LANG,
                &rime_of(a, opts),
                &rime_of(b, opts),
                RhymeKind::Half,
                opts
            )
            .expect("ok"),
            "{a}/{b}"
        );
    }
    for (a, b) in [("harjaz", "warjaz"), ("þū", "sa"), ("bēaną", "blōaną")] {
        assert!(
            !p.rhymes(
                LANG,
                &rime_of(a, opts),
                &rime_of(b, opts),
                RhymeKind::Half,
                opts
            )
            .expect("ok"),
            "{a}/{b}"
        );
    }

    let loose = ProsodyOptions {
        loose: true,
        ..opts
    };
    assert_eq!(
        rime_of("harjaz", loose),
        Rime {
            nucleus: "a".to_owned(),
            coda: "r".to_owned()
        }
    );
    for cand in [
        "hardaz", "harduz", "garþaz", "gardaz", "barnaz", "barną", "hārą",
    ] {
        let from_strict = p
            .rhymes(
                LANG,
                &rime_of("harjaz", opts),
                &rime_of(cand, opts),
                RhymeKind::Full,
                loose,
            )
            .expect("ok");
        let from_loose = p
            .rhymes(
                LANG,
                &rime_of("harjaz", loose),
                &rime_of(cand, loose),
                RhymeKind::Full,
                loose,
            )
            .expect("ok");
        assert!(from_strict, "harjaz/{cand}");
        assert_eq!(from_strict, from_loose);
    }
    assert_eq!(rime_of("ǭr", loose).nucleus, "ǫ");
    assert_eq!(rime_of("ą̄r", loose).nucleus, "ą");
    assert_eq!(rime_of("ǫ̂r", loose).nucleus, "ǫ");
    assert!(
        !p.rhymes(
            LANG,
            &rime_of("ǭr", opts),
            &rime_of("or", opts),
            RhymeKind::Full,
            loose
        )
        .expect("ok")
    );
    assert!(
        p.rhymes(
            LANG,
            &rime_of("ǭr", opts),
            &rime_of("ǫr", opts),
            RhymeKind::Full,
            loose
        )
        .expect("ok")
    );
}

#[test]
fn errors_none_returns_and_punctuation_guards() {
    let p = engine();
    let opts = ProsodyOptions::default();
    let bad = Stressed {
        language: "xx-unknown".to_owned(),
        remainder: "harjaz".to_owned(),
        skipped_prefix: None,
    };
    let r = Rime {
        nucleus: "a".to_owned(),
        coda: "r".to_owned(),
    };

    assert!(matches!(
        p.stressed_part("xx-unknown", "harjaz", false, opts, |_| false),
        Err(ProsodyError::UnknownLanguage { .. })
    ));
    assert!(matches!(
        p.stave(&bad, opts),
        Err(ProsodyError::UnknownLanguage { .. })
    ));
    assert!(matches!(
        p.rime(&bad, opts),
        Err(ProsodyError::UnknownLanguage { .. })
    ));
    assert!(matches!(
        p.rhymes("xx-unknown", &r, &r, RhymeKind::Full, opts),
        Err(ProsodyError::UnknownLanguage { .. })
    ));

    for ignored in ["-āną", "ga-", "*-ǫ̂", "-", "", "*", "   "] {
        assert_eq!(
            p.stressed_part(LANG, ignored, false, opts, |_| true)
                .expect("ok"),
            None,
            "{ignored:?}"
        );
    }
    let vowelless = stressed("str", false, opts, &[]);
    assert_eq!(
        p.stave(&vowelless, opts).expect("ok"),
        Some(Stave::Consonant("st".to_owned()))
    );
    assert_eq!(p.rime(&vowelless, opts).expect("ok"), None);

    // Non-alphabetic leading char yields no stave; internal hyphen stops coda scan.
    let digit_lead = Stressed {
        language: LANG.to_owned(),
        remainder: "1har".to_owned(),
        skipped_prefix: None,
    };
    assert_eq!(p.stave(&digit_lead, opts).expect("ok"), None);
    let hyphen_coda = Stressed {
        language: LANG.to_owned(),
        remainder: "ar-jaz".to_owned(),
        skipped_prefix: None,
    };
    assert_eq!(
        p.rime(&hyphen_coda, opts).expect("ok"),
        Some(Rime {
            nucleus: "a".to_owned(),
            coda: "r".to_owned()
        })
    );
}

#[test]
fn root_key_extraction_and_guards() {
    let p = engine();
    let opts = ProsodyOptions::default();

    for (lemma, expected) in [
        ("harjaz", Some("harj")),
        ("haitaną", Some("hait")),
        ("arjaz", Some("arj")),
        ("hwarjaz", Some("hwarj")),
        ("weraz", Some("wer")),
        ("wēraz", Some("wēr")),
        ("*ƕĪtaz", Some("hwīt")),
        ("*hē₂r", Some("hēr")),
        ("ginn(ij)az", Some("ginn")),
        ("str", None),
    ] {
        let s = stressed(lemma, false, opts, &[]);
        assert_eq!(p.root_key(&s).expect("ok").as_deref(), expected, "{lemma}");
    }

    let andaswarjana = stressed("andaswarjaną", true, opts, &["swarjaną"]);
    assert_eq!(andaswarjana.skipped_prefix.as_deref(), Some("anda"));
    assert_eq!(
        p.root_key(&andaswarjana).expect("ok").as_deref(),
        Some("swarj")
    );

    let gahaita = stressed("gahaitą", false, opts, &["haitą"]);
    assert_eq!(gahaita.skipped_prefix.as_deref(), Some("ga"));
    assert_eq!(p.root_key(&gahaita).expect("ok").as_deref(), Some("hait"));

    let hand_built = Stressed {
        language: LANG.to_owned(),
        remainder: "*Harjabrandaz".to_owned(),
        skipped_prefix: None,
    };
    assert_eq!(
        p.root_key(&hand_built).expect("ok").as_deref(),
        Some("harj")
    );

    let digit_lead = Stressed {
        language: LANG.to_owned(),
        remainder: "1har".to_owned(),
        skipped_prefix: None,
    };
    assert_eq!(p.root_key(&digit_lead).expect("ok"), None);

    let hyphen_coda = Stressed {
        language: LANG.to_owned(),
        remainder: "ar-jaz".to_owned(),
        skipped_prefix: None,
    };
    assert_eq!(p.root_key(&hyphen_coda).expect("ok").as_deref(), Some("ar"));

    let bad = Stressed {
        language: "xx-unknown".to_owned(),
        remainder: "harjaz".to_owned(),
        skipped_prefix: None,
    };
    assert!(matches!(
        p.root_key(&bad),
        Err(ProsodyError::UnknownLanguage { .. })
    ));
}

#[test]
fn same_root_matching_and_directionality() {
    let p = engine();
    let opts = ProsodyOptions::default();

    let harjaz = stressed("harjaz", false, opts, &[]);
    let arjaz = stressed("arjaz", false, opts, &[]);
    let haitana = stressed("haitaną", true, opts, &[]);

    for (label, query, cand) in [
        (
            "harjaz/Harjabrandaz",
            &harjaz,
            stressed("Harjabrandaz", false, opts, &[]),
        ),
        (
            "harjaz/harjōną",
            &harjaz,
            stressed("harjōną", true, opts, &[]),
        ),
        (
            "harjaz/harjafulką",
            &harjaz,
            stressed("harjafulką", false, opts, &[]),
        ),
        (
            "arjaz/arjōstaz",
            &arjaz,
            stressed("arjōstaz", false, opts, &[]),
        ),
        ("arjaz/arjōzô", &arjaz, stressed("arjōzô", false, opts, &[])),
        ("arjaz/arjaną", &arjaz, stressed("arjaną", true, opts, &[])),
        (
            "haitaną/haitanaz",
            &haitana,
            stressed("haitanaz", false, opts, &[]),
        ),
        (
            "haitaną/haitandz",
            &haitana,
            stressed("haitandz", false, opts, &[]),
        ),
        (
            "haitaną/haitaz",
            &haitana,
            stressed("haitaz", false, opts, &[]),
        ),
        (
            "haitaną/gahaitą",
            &haitana,
            stressed("gahaitą", false, opts, &["haitą"]),
        ),
        (
            "haitaną/uzhaitaną",
            &haitana,
            stressed("uzhaitaną", true, opts, &["haitaną"]),
        ),
        ("harjaz/harjaz", &harjaz, harjaz.clone()),
    ] {
        assert!(p.same_root(query, &cand).expect("ok"), "{label}");
    }

    for (label, query, cand) in [
        (
            "harjaz/hwarjaz",
            &harjaz,
            stressed("hwarjaz", false, opts, &[]),
        ),
        (
            "harjaz/andaswarjaną",
            &harjaz,
            stressed("andaswarjaną", true, opts, &["swarjaną"]),
        ),
        (
            "harjaz/warjaz",
            &harjaz,
            stressed("warjaz", false, opts, &[]),
        ),
        ("harjaz/arjaz", &harjaz, arjaz.clone()),
        (
            "harjaz/Hlūdaharjaz",
            &harjaz,
            stressed("Hlūdaharjaz", false, opts, &[]),
        ),
        (
            "weraz/wēraz",
            &stressed("weraz", false, opts, &[]),
            stressed("wēraz", false, opts, &[]),
        ),
        (
            "bą/bą̄r",
            &stressed("bą", false, opts, &[]),
            stressed("bą̄r", false, opts, &[]),
        ),
        (
            "str/straz",
            &stressed("str", false, opts, &[]),
            stressed("straz", false, opts, &[]),
        ),
    ] {
        assert!(!p.same_root(query, &cand).expect("ok"), "{label}");
    }

    let kara = stressed("karą", false, opts, &[]);
    let karjana = stressed("karjaną", true, opts, &[]);
    assert!(p.same_root(&kara, &karjana).expect("ok"));
    assert!(!p.same_root(&karjana, &kara).expect("ok"));

    let bad = Stressed {
        language: "xx-unknown".to_owned(),
        remainder: "harjaz".to_owned(),
        skipped_prefix: None,
    };
    assert!(matches!(
        p.same_root(&bad, &harjaz),
        Err(ProsodyError::UnknownLanguage { .. })
    ));
    assert!(matches!(
        p.same_root(&harjaz, &bad),
        Err(ProsodyError::UnknownLanguage { .. })
    ));
}

fn arb_lemma() -> impl Strategy<Value = String> {
    let onset = prop_oneof![
        "", "h", "hw", "hl", "hr", "hn", "kw", "st", "sp", "sk", "w", "j", "g", "b", "f", "s", "þ",
        "ga", "bi", "fra"
    ];
    let nucleus = prop_oneof![
        "a", "e", "i", "o", "u", "ai", "au", "eu", "iu", "ā", "ē", "ī", "ō", "ū", "ê", "ô", "ǫ",
        "ǭ", "ą̄", "į̄", "ų̄", "ǫ̂", "āi"
    ];
    let coda = prop_oneof!["", "r", "rj", "rd", "t", "st", "n", "nn", "l", "z"];
    let ending = prop_oneof!["", "az", "iz", "uz", "aną", "ijaną", "ō", "ą", "ô"];
    (onset, nucleus, coda, ending).prop_map(|(o, n, c, e)| format!("{o}{n}{c}{e}"))
}

proptest! {
    #[test]
    fn alliterates_is_symmetric(a in arb_lemma(), b in arb_lemma()) {
        let p = engine();
        for prefix_skip in [false, true] {
            for same_vowel in [false, true] {
                for norse in [false, true] {
                    let opts = ProsodyOptions { prefix_skip, same_vowel, norse, loose: false };
                    let (Ok(Some(sa)), Ok(Some(sb))) = (
                        p.stressed_part(LANG, &a, true, opts, |_| false),
                        p.stressed_part(LANG, &b, true, opts, |_| false),
                    ) else {
                        continue;
                    };
                    if let (Ok(Some(sta)), Ok(Some(stb))) = (p.stave(&sa, opts), p.stave(&sb, opts)) {
                        prop_assert_eq!(p.alliterates(&sta, &stb, opts), p.alliterates(&stb, &sta, opts));
                    }
                }
            }
        }
    }

    #[test]
    fn rhymes_is_symmetric(a in arb_lemma(), b in arb_lemma()) {
        let p = engine();
        for kind in [RhymeKind::Full, RhymeKind::Half] {
            for loose in [false, true] {
                let opts = ProsodyOptions { prefix_skip: true, same_vowel: false, norse: false, loose };
                let (Ok(Some(sa)), Ok(Some(sb))) = (
                    p.stressed_part(LANG, &a, true, opts, |_| false),
                    p.stressed_part(LANG, &b, true, opts, |_| false),
                ) else {
                    continue;
                };
                if let (Ok(Some(ra)), Ok(Some(rb))) = (p.rime(&sa, opts), p.rime(&sb, opts)) {
                    prop_assert_eq!(
                        p.rhymes(LANG, &ra, &rb, kind, opts).expect("ok"),
                        p.rhymes(LANG, &rb, &ra, kind, opts).expect("ok")
                    );
                    let strict = ProsodyOptions { loose: false, ..opts };
                    if let (Ok(Some(sra)), Ok(Some(srb))) = (p.rime(&sa, strict), p.rime(&sb, strict)) {
                        prop_assert_eq!(
                            p.rhymes(LANG, &sra, &srb, kind, opts).expect("ok"),
                            p.rhymes(LANG, &srb, &sra, kind, opts).expect("ok")
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn same_root_is_reflexive_when_root_key_exists(a in arb_lemma()) {
        let p = engine();
        let opts = ProsodyOptions::default();
        if let Ok(Some(sa)) = p.stressed_part(LANG, &a, true, opts, |_| false) {
            let has_key = p.root_key(&sa).expect("ok").is_some();
            prop_assert_eq!(p.same_root(&sa, &sa).expect("ok"), has_key);
        }
    }

    #[test]
    fn same_root_matches_root_key_prefix(a in arb_lemma(), b in arb_lemma()) {
        let p = engine();
        let opts = ProsodyOptions::default();
        let (Ok(Some(sa)), Ok(Some(sb))) = (
            p.stressed_part(LANG, &a, true, opts, |_| false),
            p.stressed_part(LANG, &b, true, opts, |_| false),
        ) else {
            return Ok(());
        };
        let same = p.same_root(&sa, &sb).expect("ok");
        match p.root_key(&sa).expect("ok") {
            None => prop_assert!(!same),
            Some(key) => {
                if same {
                    prop_assert!(sb.remainder.starts_with(&key));
                }
            }
        }
    }

    #[test]
    fn engine_never_panics_on_arbitrary_utf8(input in ".*") {
        let p = engine();
        let opts = ProsodyOptions::default();
        if let Ok(Some(s)) = p.stressed_part(LANG, &input, true, opts, |_| false) {
            let _ = p.stave(&s, opts);
            let _ = p.rime(&s, opts);
            let _ = p.root_key(&s);
            let _ = p.same_root(&s, &s);
        }
    }
}

#[cfg(feature = "authoring")]
#[test]
fn prosody_options_serde_defaults() {
    let empty: ProsodyOptions = serde_json::from_str("{}").expect("default options");
    assert_eq!(empty, ProsodyOptions::default());
    let partial: ProsodyOptions =
        serde_json::from_str("{\"norse\":true}").expect("partial options");
    assert!(partial.prefix_skip);
    assert!(partial.norse);
    assert!(!partial.same_vowel);
    assert!(!partial.loose);
}
