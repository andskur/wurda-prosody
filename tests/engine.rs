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

    assert_eq!(
        stressed("gastiz", false, opts, &["hauzijaną"]).skipped_prefix,
        None
    );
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

    for blocked in ["ananą", "gāną", "ana handų ganganą"] {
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
        language: "non".to_owned(),
        remainder: "harjaz".to_owned(),
        skipped_prefix: None,
    };
    let r = Rime {
        nucleus: "a".to_owned(),
        coda: "r".to_owned(),
    };

    assert!(matches!(
        p.stressed_part("non", "harjaz", false, opts, |_| false),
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
        p.rhymes("non", &r, &r, RhymeKind::Full, opts),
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

fn arb_stave() -> impl Strategy<Value = Stave> {
    prop_oneof![
        "[a-z]{1,2}".prop_map(Stave::Vowel),
        "[a-z]{1,2}".prop_map(Stave::Consonant)
    ]
}

fn arb_rime() -> impl Strategy<Value = Rime> {
    ("[aeiouāēīōūêôǫǭ]{1,2}", "[bcdfghjklmnprstvwzþ]{0,3}")
        .prop_map(|(nucleus, coda)| Rime { nucleus, coda })
}

proptest! {
    #[test]
    fn alliterates_is_symmetric(a in arb_stave(), b in arb_stave()) {
        let p = engine();
        for same_vowel in [false, true] {
            for norse in [false, true] {
                let opts = ProsodyOptions { prefix_skip: true, same_vowel, norse, loose: false };
                prop_assert_eq!(p.alliterates(&a, &b, opts), p.alliterates(&b, &a, opts));
            }
        }
    }

    #[test]
    fn rhymes_is_symmetric(a in arb_rime(), b in arb_rime()) {
        let p = engine();
        for kind in [RhymeKind::Full, RhymeKind::Half] {
            for loose in [false, true] {
                let opts = ProsodyOptions { prefix_skip: true, same_vowel: false, norse: false, loose };
                prop_assert_eq!(
                    p.rhymes(LANG, &a, &b, kind, opts).expect("ok"),
                    p.rhymes(LANG, &b, &a, kind, opts).expect("ok")
                );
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
        }
    }
}
