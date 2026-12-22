use proptest::prelude::*;
use wurda_prosody::{
    DivisionMode, LineRole, MAX_VERSE_CHARS, MAX_VERSE_LINES, MAX_VERSE_WORDS, Prosody,
    ProsodyError, ReviewStatus, RuleStatus, UsageLabel, Verdict, VerseInput, VerseWord, WordPos,
};

fn lines_from_strs(lines: &[&str]) -> Vec<Vec<VerseWord>> {
    lines
        .iter()
        .map(|l| l.split_whitespace().map(VerseWord::plain).collect())
        .collect()
}

fn check(
    lang: &str,
    lines: &[&str],
    line_breaks_given: bool,
    metre: Option<&str>,
) -> wurda_prosody::VerseCheckResult {
    let prosody = Prosody::builtin();
    prosody
        .check_verse(&VerseInput {
            language: lang.to_owned(),
            lines: lines_from_strs(lines),
            line_breaks_given,
            metre: metre.map(str::to_owned),
        })
        .expect("check_verse succeeds")
}

#[test]
fn lists_six_metres_and_marks_drottkvaett_pending() {
    let prosody = Prosody::builtin();
    let metres = prosody.metres();
    let ids: Vec<&str> = metres.iter().map(|m| m.id.as_str()).collect();
    assert!(ids.contains(&"germanic_long_line"));
    assert!(ids.contains(&"fornyrdislag"));
    assert!(ids.contains(&"malahattr"));
    assert!(ids.contains(&"ljodahattr"));
    assert!(ids.contains(&"galdralag"));
    assert!(ids.contains(&"drottkvaett"));

    let dk = metres
        .iter()
        .find(|m| m.id == "drottkvaett")
        .expect("drottkvaett");
    assert_eq!(dk.review, ReviewStatus::Pending);
    assert!(
        dk.review_note
            .as_deref()
            .is_some_and(|n| n.contains("Gade") && n.contains("Myrvoll"))
    );
}

#[test]
fn proto_germanic_orders_long_line_first_and_labels_later_metres_modern_use() {
    let res = check(
        "gem-pro",
        &["ek hlewagastiz holtijaz", "horna tawido"],
        true,
        None,
    );
    assert_eq!(res.metres[0].metre_id, "germanic_long_line");
    assert_eq!(res.metres[0].usage, UsageLabel::PeriodForm);
    assert_eq!(res.metres[0].verdict, Verdict::Fits);
    assert!(
        res.metres[0]
            .assumptions
            .iter()
            .any(|a| a.code == "rhythm_not_judged")
    );
    for m in &res.metres[1..] {
        assert_eq!(m.usage, UsageLabel::ModernUse, "{}", m.metre_id);
        assert_eq!(
            m.usage_note.as_deref(),
            Some("modern use of a later Norse metre")
        );
    }
}

#[test]
fn gem_pro_golden_long_line_cases_without_rundata_pack() {
    // Gallehus pattern (h, h / h)
    let gallehus = check(
        "gem-pro",
        &["ek hlewagastiz holtijaz", "horna tawido"],
        true,
        Some("germanic_long_line"),
    );
    let m = &gallehus.metres[0];
    assert_eq!(m.verdict, Verdict::Fits);
    assert_eq!(m.lines[1].head_stave.as_deref(), Some("h"));
    assert_eq!(m.lines[0].staves.len(), 2);

    // Rosseland pattern (vowels)
    let rosseland = check(
        "gem-pro",
        &["ek wagigaz irilaz", "agilamudon"],
        true,
        Some("germanic_long_line"),
    );
    assert_eq!(rosseland.metres[0].verdict, Verdict::Fits);
    assert!(
        rosseland.metres[0].lines[1]
            .head_stave
            .as_deref()
            .is_some_and(|s| s.starts_with("vowel:"))
    );

    // Tjurkö pattern (w, verb carries stave)
    let prosody = Prosody::builtin();
    let tjurko = prosody
        .check_verse(&VerseInput {
            language: "gem-pro".to_owned(),
            lines: vec![
                vec![
                    VerseWord {
                        text: "wurte".to_owned(),
                        pos: Some(WordPos::Verb),
                        stress: None,
                        entry_id: None,
                    },
                    VerseWord {
                        text: "runoz".to_owned(),
                        pos: Some(WordPos::Noun),
                        stress: None,
                        entry_id: None,
                    },
                ],
                vec![
                    VerseWord {
                        text: "an".to_owned(),
                        pos: Some(WordPos::Preposition),
                        stress: None,
                        entry_id: None,
                    },
                    VerseWord {
                        text: "walhakurne".to_owned(),
                        pos: Some(WordPos::Noun),
                        stress: None,
                        entry_id: None,
                    },
                ],
            ],
            line_breaks_given: true,
            metre: Some("germanic_long_line".to_owned()),
        })
        .expect("tjurko");
    assert_eq!(tjurko.metres[0].verdict, Verdict::Fits);
    assert_eq!(tjurko.metres[0].lines[1].head_stave.as_deref(), Some("w"));
    assert!(
        tjurko.metres[0]
            .assumptions
            .iter()
            .any(|a| a.code == "verb_carries_stave")
    );

    // Kjølevik pattern: given split fails, auto split finds long line + full line
    let kjolevik_bad = check(
        "gem-pro",
        &["ek hagustadaz hlaaiwido", "magu minino"],
        true,
        Some("germanic_long_line"),
    );
    assert_eq!(kjolevik_bad.metres[0].verdict, Verdict::DoesNotFit);

    let kjolevik_auto = check(
        "gem-pro",
        &["ek hagustadaz hlaaiwido magu minino"],
        false,
        Some("germanic_long_line"),
    );
    assert_eq!(
        kjolevik_auto.metres[0].division,
        DivisionMode::ChosenByWurda
    );
    assert_eq!(kjolevik_auto.metres[0].verdict, Verdict::Fits);
    assert_eq!(kjolevik_auto.metres[0].lines.len(), 3);
    assert_eq!(kjolevik_auto.metres[0].lines[2].role, LineRole::FullLine);

    // Lindholmen pattern: does not fit
    let lindholmen = check(
        "gem-pro",
        &["ek erilaz sa wilagaz", "hateka"],
        true,
        Some("germanic_long_line"),
    );
    assert_eq!(lindholmen.metres[0].verdict, Verdict::DoesNotFit);
}

#[test]
fn rok_theodoric_stanza_fits_fornyrdislag() {
    // Nordström (2023, pp. 17-18), normalised traditional reading of Rök lines 9-11
    let res = check(
        "non",
        &[
            "Rēð Þiauðrikr",
            "hinn þurmōði",
            "stilliʀ flutna",
            "strąndu Hræiðmaraʀ",
            "sitiʀ nū garuʀ",
            "ą̄ guta sīnum",
            "skialdi uƀ fatlaðʀ",
            "skati Mǣringa",
        ],
        true,
        Some("fornyrdislag"),
    );
    let m = &res.metres[0];
    assert_eq!(m.verdict, Verdict::Fits, "{:#?}", m.lines);
    assert!(!m.fragment);
}

#[test]
fn voluspa_3_fits_fornyrdislag() {
    // Bugge (1867), Norrœn fornkvæði (public domain), Vǫluspá 3
    let res = check(
        "non",
        &[
            "Ár var alda",
            "þar er Ymir bygði",
            "vara sandr né sær",
            "né svalar unnir",
            "jǫrð fannsk æva",
            "né upphiminn",
            "gap var ginnunga",
            "en gras hvergi",
        ],
        true,
        None,
    );
    let f = res
        .metres
        .iter()
        .find(|m| m.metre_id == "fornyrdislag")
        .unwrap();
    assert_eq!(f.verdict, Verdict::Fits, "{:#?}", f.lines);
}

#[test]
fn atlamal_1_fits_malahattr_with_su_promoted() {
    // Bugge (1867), Norrœn fornkvæði (public domain), Atlamál 1
    let res = check(
        "non",
        &[
            "Frétt hefir ǫld ófu",
            "þá er endr um gørðu",
            "seggir samkundu",
            "sú var nýtt fæstum",
            "Œxtu einmæli",
            "yggt var þeim síðan",
            "ok it sama sonum Gjúka",
            "er váru sannráðnir",
        ],
        true,
        None,
    );
    let mala = res
        .metres
        .iter()
        .find(|m| m.metre_id == "malahattr")
        .unwrap();
    assert_eq!(mala.verdict, Verdict::Fits, "{:#?}", mala.lines);
    assert!(
        mala.assumptions
            .iter()
            .any(|a| a.code == "pronoun_or_particle_carries_stave" && a.detail.contains("sú")),
        "expected sú promotion assumption, got {:?}",
        mala.assumptions
    );
}

#[test]
fn havamal_77_fits_ljodahattr() {
    // Bugge (1867), Norrœn fornkvæði (public domain), Hávamál 77
    let res = check(
        "non",
        &[
            "Deyr fé",
            "deyja frændr",
            "deyr sjálfr it sama",
            "ek veit einn",
            "at aldri deyr",
            "dómr um dauðan hvern",
        ],
        true,
        Some("ljodahattr"),
    );
    let m = &res.metres[0];
    assert_eq!(m.verdict, Verdict::Fits, "{:#?}", m.lines);
    assert!(!m.fragment);
    assert_eq!(m.lines[2].role, LineRole::FullLine);
    assert_eq!(m.lines[5].role, LineRole::FullLine);
}

#[test]
fn karlevi_whole_stanza_fits_drottkvaett_with_pending_review() {
    // O'Donoghue (2023, CC BY-SA 4.0) / Söderberg & Brate (1900-1906, public domain)
    let res = check(
        "non",
        &[
            "Folginn liggr hinns fylgðu",
            "flestr vissi þat mestar",
            "dæðir dolga Þrúðar",
            "draugr í þeimsi haugi",
            "Munat reið-Viðurr ráða",
            "rógstarkr í Danmörku",
            "Endils jörmungrundar",
            "ørgrandari landi",
        ],
        true,
        Some("drottkvaett"),
    );
    let m = &res.metres[0];
    assert_eq!(m.review, ReviewStatus::Pending);
    assert_eq!(m.verdict, Verdict::Fits, "{:#?}", m.lines);
    assert!(!m.fragment);
    // Line 5 (index 4): 7 raw syllables, 6 after resolution of Viðurr
    assert_eq!(m.lines[4].raw_syllables, 7);
    assert_eq!(m.lines[4].resolved_syllables, 6);
    // Line 6 (index 5): a : ǫ equivalence logged
    assert!(
        m.assumptions
            .iter()
            .any(|a| a.code == "rhyme_vowel_equivalence" && a.line_index == Some(5))
    );
}

#[test]
fn hattatal_1_first_half_fits_drottkvaett_with_hann_promoted_and_sa_er_merged() {
    // Sievers (1893, §60, p. 93, public domain), Háttatal 1 first half
    let res = check(
        "non",
        &[
            "Lætr sá er Hákon heitir",
            "hann rekkir lið bannat",
            "jǫrð kann frelsa fyrðum",
            "friðrofs konungr ofsa",
        ],
        true,
        Some("drottkvaett"),
    );
    let m = &res.metres[0];
    assert_eq!(m.review, ReviewStatus::Pending);
    assert!(m.fragment);
    assert_eq!(m.verdict, Verdict::Fits, "{:#?}", m.lines);
    assert_eq!(m.lines[0].raw_syllables, 7);
    assert_eq!(m.lines[0].resolved_syllables, 6);
    assert!(
        m.assumptions
            .iter()
            .any(|a| a.code == "merged_words" && a.detail.contains("sás"))
    );
    assert!(
        m.assumptions
            .iter()
            .any(|a| a.code == "pronoun_or_particle_carries_stave" && a.detail.contains("hann"))
    );
}

#[test]
fn missing_odd_line_rhyme_in_drottkvaett_is_close_not_does_not_fit() {
    // Replace line 1 rhyme so odd line has no skothending while alliteration and cadence still pass.
    let res = check(
        "non",
        &["Fagran liggr hinns fáðu", "flestr vissi þat mestar"],
        true,
        Some("drottkvaett"),
    );
    let m = &res.metres[0];
    assert_eq!(m.verdict, Verdict::Close, "{:#?}", m.lines);
    assert!(
        m.lines[0]
            .rules
            .iter()
            .any(|r| r.reason_code == "missing_odd_line_rhyme" && r.status == RuleStatus::Pass)
    );
}

#[test]
fn swapped_karlevi_and_prose_do_not_fit_drottkvaett() {
    let swapped = check(
        "non",
        &[
            "Folginn liggr hinns mestar",
            "flestr vissi þat fylgðu",
            "dæðir dolga Þrúðar",
            "draugr í þeimsi haugi",
            "Munat reið-Viðurr ráða",
            "rógstarkr í Danmörku",
            "Endils jörmungrundar",
            "ørgrandari landi",
        ],
        true,
        Some("drottkvaett"),
    );
    assert_ne!(swapped.metres[0].verdict, Verdict::Fits);

    let prose = check(
        "non",
        &[
            "Maðr nokkurr fór til borgar",
            "ok keypti sér mat ok drykk",
            "síðan gekk hann heim í hús sitt",
            "ok lagðisk til svefns um nóttina",
        ],
        true,
        Some("drottkvaett"),
    );
    assert_ne!(prose.metres[0].verdict, Verdict::Fits);
}

#[test]
fn bounds_are_enforced() {
    let prosody = Prosody::builtin();
    let too_many_lines = vec![vec![VerseWord::plain("a")]; MAX_VERSE_LINES + 1];
    let err = prosody
        .check_verse(&VerseInput {
            language: "non".to_owned(),
            lines: too_many_lines,
            line_breaks_given: true,
            metre: None,
        })
        .expect_err("too many lines");
    assert!(matches!(
        err,
        ProsodyError::InputTooLarge {
            limit_name: "lines",
            ..
        }
    ));

    let too_many_words = vec![vec![VerseWord::plain("a"); MAX_VERSE_WORDS + 1]];
    let err = prosody
        .check_verse(&VerseInput {
            language: "non".to_owned(),
            lines: too_many_words,
            line_breaks_given: true,
            metre: None,
        })
        .expect_err("too many words");
    assert!(matches!(
        err,
        ProsodyError::InputTooLarge {
            limit_name: "words",
            ..
        }
    ));

    let too_many_chars = vec![vec![VerseWord::plain("a".repeat(MAX_VERSE_CHARS + 1))]];
    let err = prosody
        .check_verse(&VerseInput {
            language: "non".to_owned(),
            lines: too_many_chars,
            line_breaks_given: true,
            metre: None,
        })
        .expect_err("too many chars");
    assert!(matches!(
        err,
        ProsodyError::InputTooLarge {
            limit_name: "chars",
            ..
        }
    ));
}

#[cfg(feature = "authoring")]
#[test]
fn adding_seventh_metre_toml_requires_no_code_changes() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};
    use wurda_prosody::authoring::compile_rule_pack_from_dir;

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("wurda-prosody-7th-metre-{nanos}"));
    fs::create_dir_all(dir.join("metres")).expect("mkdir");
    fs::write(
        dir.join("pack.toml"),
        "format_version = 1\ncontent_version = \"2026.12.9\"\n",
    )
    .expect("pack.toml");
    fs::write(dir.join("non.toml"), include_str!("../data/non.toml")).expect("non.toml");
    fs::write(
        dir.join("metres/test_couplet.toml"),
        r#"
format_version = 1
id = "test_couplet"
name = "Test couplet"
description = "Synthetic two-line metre proving data-driven extensibility."
period = "old_norse"
native_languages = ["non"]
review = "checked"
stanza_lines = 2
allow_extra_full_lines = false
judge_rhythm_in_early_languages = true
sources = ["Sievers 1893, §18.1, p. 36"]

[[lines]]
role = "on_verse"
min_stresses = 1
max_stresses = 4
min_positions = 2
max_positions = 8
min_staves = 1
max_staves = 2
cadence = "any"
allow_resolution_in_final_lift = true
rhythm_source = "Sievers 1893, §18.1, p. 36"
stave_source = "Sievers 1893, §18.1, p. 36"

[[lines]]
role = "off_verse"
min_stresses = 1
max_stresses = 4
min_positions = 2
max_positions = 8
min_staves = 1
max_staves = 1
head_stave_first_stress = true
cadence = "any"
allow_resolution_in_final_lift = true
rhythm_source = "Sievers 1893, §18.1, p. 36"
stave_source = "Sievers 1893, §18.1, p. 36"
"#,
    )
    .expect("test_couplet.toml");

    let bytes = compile_rule_pack_from_dir(&dir, "2026.12.9").expect("compile synthetic pack");
    let custom = Prosody::from_rule_pack(&bytes).expect("load synthetic pack");
    assert_eq!(custom.metres().len(), 1);
    assert_eq!(custom.metres()[0].id, "test_couplet");
    let res = custom
        .check_verse(&VerseInput {
            language: "non".to_owned(),
            lines: lines_from_strs(&["Deyr fé", "deyja frændr"]),
            line_breaks_given: true,
            metre: Some("test_couplet".to_owned()),
        })
        .expect("check synthetic metre");
    assert_eq!(res.metres[0].verdict, Verdict::Fits);
    let _ = fs::remove_dir_all(&dir);
}

proptest! {
    #[test]
    fn check_verse_never_panics_on_arbitrary_utf8(
        text in ".{0,120}",
        breaks in any::<bool>(),
    ) {
        let prosody = Prosody::builtin();
        let lines: Vec<Vec<VerseWord>> = text
            .lines()
            .map(|l| l.split_whitespace().map(VerseWord::plain).collect())
            .collect();
        let _ = prosody.check_verse(&VerseInput {
            language: "non".to_owned(),
            lines,
            line_breaks_given: breaks,
            metre: None,
        });
    }
}
