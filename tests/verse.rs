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
    assert_eq!(kjolevik_auto.metres[0].verdict, Verdict::CannotTell);
    assert!(kjolevik_auto.metres[0].assumptions.iter().any(|a| {
        a.code == "division_not_given"
            && a.detail == "alliterates if divided like this; add line breaks to check it"
    }));
    assert_eq!(kjolevik_auto.metres[0].lines.len(), 3);
    assert_eq!(kjolevik_auto.metres[0].lines[2].role, LineRole::FullLine);

    // Lindholmen pattern: does not fit with given or chosen breaks (never promotes `ek` alone).
    let lindholmen = check(
        "gem-pro",
        &["ek erilaz sa wilagaz", "hateka"],
        true,
        Some("germanic_long_line"),
    );
    assert_eq!(lindholmen.metres[0].verdict, Verdict::DoesNotFit);

    let lindholmen_auto = check(
        "gem-pro",
        &["ek erilaz sa wilagaz hateka"],
        false,
        Some("germanic_long_line"),
    );
    assert_eq!(lindholmen_auto.metres[0].verdict, Verdict::DoesNotFit);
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
fn voluspa_3_fits_fornyrdislag_and_not_malahattr_independent_of_filter() {
    // Bugge (1867, p. 1), Norrœn fornkvæði (public domain), Vǫluspá 3
    let lines = &[
        "Ár var alda",
        "þar er Ymir bygði",
        "vara sandr né sær",
        "né svalar unnir",
        "jǫrð fannsk æva",
        "né upphiminn",
        "gap var ginnunga",
        "en gras hvergi",
    ];
    let all = check("non", lines, true, None);
    let f_all = all
        .metres
        .iter()
        .find(|m| m.metre_id == "fornyrdislag")
        .unwrap();
    let m_all = all
        .metres
        .iter()
        .find(|m| m.metre_id == "malahattr")
        .unwrap();
    let f_only = check("non", lines, true, Some("fornyrdislag")).metres[0].clone();
    let m_only = check("non", lines, true, Some("malahattr")).metres[0].clone();

    assert_eq!(f_all.verdict, Verdict::Fits, "{:#?}", f_all.lines);
    assert_eq!(f_only.verdict, f_all.verdict);
    assert_eq!(m_all.verdict, Verdict::DoesNotFit, "{:#?}", m_all.lines);
    assert_eq!(m_only.verdict, m_all.verdict);
}

#[test]
fn atlamal_1_fits_malahattr_and_not_fornyrdislag_independent_of_filter() {
    // Bugge (1867, p. 292), Norrœn fornkvæði (public domain), Atlamál 1
    let lines = &[
        "Frétt hefir ǫld ófu",
        "þá er endr um gørðu",
        "seggir samkundu",
        "sú var nýtt fæstum",
        "Œxtu einmæli",
        "yggt var þeim síðan",
        "ok it sama sonum Gjúka",
        "er váru sannráðnir",
    ];
    let all = check("non", lines, true, None);
    let mala_all = all
        .metres
        .iter()
        .find(|m| m.metre_id == "malahattr")
        .unwrap();
    let f_all = all
        .metres
        .iter()
        .find(|m| m.metre_id == "fornyrdislag")
        .unwrap();
    let mala_only = check("non", lines, true, Some("malahattr")).metres[0].clone();
    let f_only = check("non", lines, true, Some("fornyrdislag")).metres[0].clone();

    assert_eq!(mala_all.verdict, Verdict::Fits, "{:#?}", mala_all.lines);
    assert_eq!(mala_only.verdict, mala_all.verdict);
    assert_eq!(f_all.verdict, Verdict::DoesNotFit, "{:#?}", f_all.lines);
    assert_eq!(f_only.verdict, f_all.verdict);
    assert!(
        mala_all
            .assumptions
            .iter()
            .any(|a| a.code == "pronoun_or_particle_carries_stave" && a.detail.contains("sú")),
        "expected sú promotion assumption, got {:?}",
        mala_all.assumptions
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
    assert_eq!(swapped.metres[0].verdict, Verdict::DoesNotFit);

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
    assert_eq!(prose.metres[0].verdict, Verdict::DoesNotFit);
}

#[test]
fn eggja_side_c_fits_long_line_and_whole_c_does_not_fit() {
    // Marold (2011, pp. 92-93, open access via DiVA), Eggja (N KJ101) C-1 and C-2.
    let prosody = Prosody::builtin();
    let particle = |t: &str| VerseWord {
        text: t.to_owned(),
        pos: Some(WordPos::Particle),
        stress: None,
        entry_id: None,
    };
    let c1 = prosody
        .check_verse(&VerseInput {
            language: "non".to_owned(),
            lines: vec![
                vec![
                    particle("nis"),
                    VerseWord::plain("sólu"),
                    VerseWord::plain("sótt"),
                ],
                vec![
                    particle("ok"),
                    particle("ni"),
                    VerseWord::plain("sakse"),
                    VerseWord::plain("stain"),
                    VerseWord::plain("skorinn"),
                ],
            ],
            line_breaks_given: true,
            metre: Some("germanic_long_line".to_owned()),
        })
        .expect("eggja non");
    assert_eq!(
        c1.metres[0].verdict,
        Verdict::Fits,
        "{:#?}",
        c1.metres[0].lines
    );
    assert_eq!(c1.metres[0].lines[1].head_stave.as_deref(), Some("s"));

    let c1_gem = prosody
        .check_verse(&VerseInput {
            language: "gem-pro".to_owned(),
            lines: vec![
                vec![
                    particle("nis"),
                    VerseWord::plain("solu"),
                    VerseWord::plain("sot"),
                ],
                vec![
                    particle("ok"),
                    particle("ni"),
                    VerseWord::plain("sakse"),
                    VerseWord::plain("stain"),
                    VerseWord::plain("skorinn"),
                ],
            ],
            line_breaks_given: true,
            metre: Some("germanic_long_line".to_owned()),
        })
        .expect("eggja gem-pro");
    assert_eq!(c1_gem.metres[0].verdict, Verdict::Fits);
    assert_eq!(c1_gem.metres[0].lines[1].head_stave.as_deref(), Some("s"));
    assert!(
        c1_gem.metres[0]
            .assumptions
            .iter()
            .any(|a| a.code == "rhythm_not_judged"
                && a.detail.contains("Alliteration alone does not prove verse"))
    );

    // Plain-text gem-pro (no manual particle tags) also fits because `ni` and `nis` are in gem-pro.toml.
    let c1_gem_plain = check(
        "gem-pro",
        &["nis solu sot", "ok ni sakse stain skorinn"],
        true,
        Some("germanic_long_line"),
    );
    assert_eq!(c1_gem_plain.metres[0].verdict, Verdict::Fits);
    assert_eq!(
        c1_gem_plain.metres[0].lines[1].head_stave.as_deref(),
        Some("s")
    );

    // Classical Old Norse (`non`) does NOT include archaic `ni`/`nis` (uses `né`).
    let c1_non_plain = check(
        "non",
        &["nis sólu sótt", "ok ni sakse stain skorinn"],
        true,
        Some("germanic_long_line"),
    );
    assert_eq!(c1_non_plain.metres[0].verdict, Verdict::DoesNotFit);

    // Whole side C reading (adding C-2 from Marold 2011, pp. 92-93) does not fit.
    let full_c = prosody
        .check_verse(&VerseInput {
            language: "non".to_owned(),
            lines: vec![
                vec![
                    particle("nis"),
                    VerseWord::plain("sólu"),
                    VerseWord::plain("sótt"),
                ],
                vec![
                    particle("ok"),
                    particle("ni"),
                    VerseWord::plain("sakse"),
                    VerseWord::plain("stain"),
                    VerseWord::plain("skorinn"),
                ],
                vec![
                    particle("ni"),
                    VerseWord::plain("witi"),
                    VerseWord::plain("mannr"),
                ],
                vec![
                    VerseWord::plain("nǫkdan"),
                    particle("is"),
                    VerseWord::plain("niþ"),
                    VerseWord::plain("rīnʀ"),
                ],
                vec![
                    particle("ni"),
                    VerseWord::plain("wiltiʀ"),
                    VerseWord::plain("mænnʀ"),
                    VerseWord::plain("lǣgis"),
                ],
            ],
            line_breaks_given: true,
            metre: Some("germanic_long_line".to_owned()),
        })
        .expect("eggja full C");
    assert_eq!(full_c.metres[0].verdict, Verdict::DoesNotFit);
}

#[test]
fn auto_division_512_words_all_metres_bounded_and_fast() {
    use std::time::Instant;

    let words = vec!["hestar"; MAX_VERSE_WORDS].join(" ");
    let start = Instant::now();
    let res = check("non", &[&words], false, None);
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_secs_f64() < 2.0,
        "512-word auto division took too long: {elapsed:?}"
    );
    for m in &res.metres {
        // Either mathematically pruned as too long for the stanza (DoesNotFit) or stopped when
        // the division search work budget ran out (CannotTell with explicit reason).
        if m.verdict == Verdict::CannotTell {
            assert!(
                m.assumptions
                    .iter()
                    .any(|a| a.code == "division_search_budget_exhausted"),
                "missing budget exhaustion note for {}",
                m.metre_id
            );
        } else {
            assert_eq!(m.verdict, Verdict::DoesNotFit, "{}", m.metre_id);
        }
    }

    // 48 short 1-syllable words mixing stressed and unstressed tokens fit inside both the
    // suffix-sum and stress-count ceilings and hit the node budget directly, proving the
    // recursion budget itself stops exponential blow-up.
    let short_words = vec!["da ek ok"; 16].join(" ");
    let start_short = Instant::now();
    let short_res = check("non", &[&short_words], false, Some("fornyrdislag"));
    let elapsed_short = start_short.elapsed();
    assert!(
        elapsed_short.as_secs_f64() < 2.0,
        "48-word fornyrdislag auto division took too long: {elapsed_short:?}"
    );
    assert_eq!(short_res.metres[0].verdict, Verdict::CannotTell);
    assert!(
        short_res.metres[0]
            .assumptions
            .iter()
            .any(|a| a.code == "division_search_budget_exhausted")
    );
}

#[test]
fn galdralag_requires_extra_full_line_and_havamal_149_fits() {
    // Hávamál 77 (6 lines, no extra full line) must not fit galdralag.
    let hav77_gald = check(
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
        Some("galdralag"),
    );
    assert_eq!(hav77_gald.metres[0].verdict, Verdict::DoesNotFit);
    assert!(
        hav77_gald.metres[0]
            .assumptions
            .iter()
            .any(|a| a.code == "galdralag_extra_full_line_missing")
    );

    // Hávamál 77 with line breaks removed must not fit malahattr either.
    let hav77_mala_auto = check(
        "non",
        &[
            "Deyr fé deyja frændr deyr sjálfr it sama ek veit einn at aldri deyr dómr um dauðan hvern",
        ],
        false,
        Some("malahattr"),
    );
    assert_ne!(hav77_mala_auto.metres[0].verdict, Verdict::Fits);

    // Bugge (1867, p. 62), Norrœn fornkvæði (public domain), Hávamál 149.
    let hav149_gald = check(
        "non",
        &[
            "Þat kann ek it fjórða",
            "ef mér fyrðar bera",
            "bǫnd at boglimum",
            "svá ek gel",
            "at ek ganga má",
            "sprettr mér af fótum fjǫturr",
            "en af hǫndum hapt",
        ],
        true,
        Some("galdralag"),
    );
    assert_eq!(
        hav149_gald.metres[0].verdict,
        Verdict::Fits,
        "{:#?}",
        hav149_gald.metres[0]
    );
}

#[test]
fn long_early_text_reports_partial_match_and_unmatched_text_within_bounds() {
    let long_text = "dagaz beraną landą watar skipą faraną kuningaz stainaz ek hlewagastiz holtijaz horna tawido wulfaz swerdą nahtz brōþēr sunuz mōder fadēr";
    let res = check("gem-pro", &[long_text], false, Some("germanic_long_line"));
    let m = &res.metres[0];
    assert_eq!(m.verdict, Verdict::CannotTell);
    assert_eq!(m.division, DivisionMode::ChosenByWurda);
    assert!(m.assumptions.iter().any(|a| a.code == "division_not_given"));
    assert!(m.assumptions.iter().any(|a| a.code == "unmatched_text"));
    assert!(m.lines.len() >= 2 && m.lines.len() <= 3);
    for line in &m.lines {
        assert!(
            line.resolved_syllables <= 8,
            "line exceeded 8 syllables: {:?}",
            line
        );
        assert!(
            !line.stressed_words.is_empty() && line.stressed_words.len() <= 4,
            "unexpected stressed_words count: {:?}",
            line
        );
    }
}

#[test]
fn one_word_input_returns_cannot_tell() {
    let res = check("non", &["Deyr"], true, None);
    for m in &res.metres {
        assert_eq!(m.verdict, Verdict::CannotTell, "{}", m.metre_id);
        assert!(m.assumptions.iter().any(|a| a.code == "too_few_words"));
    }
    let gem = check("gem-pro", &["horna"], true, Some("germanic_long_line"));
    assert_eq!(gem.metres[0].verdict, Verdict::CannotTell);
    assert!(
        gem.metres[0]
            .assumptions
            .iter()
            .any(|a| a.code == "too_few_words")
    );
    assert!(
        gem.metres[0]
            .assumptions
            .iter()
            .any(|a| a.code == "rhythm_not_judged")
    );
}

#[test]
fn single_near_position_miss_is_close_and_two_misses_is_does_not_fit() {
    // Modify Háttatal 1 line 1 to add 1 extra syllable (8 raw -> 7 resolved, 1 above 6).
    let one_near = check(
        "non",
        &["Lætr sá er Hákon of heitir", "hann rekkir lið bannat"],
        true,
        Some("drottkvaett"),
    );
    assert_eq!(
        one_near.metres[0].verdict,
        Verdict::Close,
        "{:#?}",
        one_near.metres[0].lines
    );
    assert!(
        one_near.metres[0].lines[0]
            .rules
            .iter()
            .any(|r| r.reason_code == "position_count_near" && r.status == RuleStatus::Miss)
    );

    // Two lines each off by 1 position -> DoesNotFit.
    let two_near = check(
        "non",
        &["Lætr sá er Hákon of heitir", "hann rekkir um lið bannat"],
        true,
        Some("drottkvaett"),
    );
    assert_eq!(two_near.metres[0].verdict, Verdict::DoesNotFit);
}

#[test]
fn unstressed_light_disyllable_does_not_resolve_and_fails_trochaic_cadence() {
    // `fyrir` is an unstressed preposition of two light syllables (fy-rir):
    // must NOT resolve (2 raw == 2 resolved) and must FAIL trochaic cadence.
    let res = check(
        "non",
        &["folginn liggr þar fyrir", "flestr vissi þat fyrir"],
        true,
        Some("drottkvaett"),
    );
    assert_eq!(res.metres[0].lines[0].raw_syllables, 6);
    assert_eq!(res.metres[0].lines[0].resolved_syllables, 6);
    assert!(
        res.metres[0].lines[0]
            .rules
            .iter()
            .any(|r| r.reason_code == "missing_trochaic_cadence" && r.status == RuleStatus::Miss)
    );
}

#[test]
fn stanza_rhythm_never_upgrades_misses_and_is_filter_independent() {
    let lines = &["hestar hestar hestar hestar hestar hestar"; 8];
    let all = check("non", lines, true, None);
    let m_all = all
        .metres
        .iter()
        .find(|m| m.metre_id == "malahattr")
        .unwrap();
    let f_all = all
        .metres
        .iter()
        .find(|m| m.metre_id == "fornyrdislag")
        .unwrap();
    let m_only = check("non", lines, true, Some("malahattr")).metres[0].clone();
    let f_only = check("non", lines, true, Some("fornyrdislag")).metres[0].clone();
    assert_eq!(m_all.verdict, Verdict::DoesNotFit);
    assert_eq!(m_only.verdict, Verdict::DoesNotFit);
    assert_eq!(f_all.verdict, Verdict::DoesNotFit);
    assert_eq!(f_only.verdict, Verdict::DoesNotFit);

    // Balanced 4/4 stanza: 4 half-lines with 4 positions, 4 with 5 positions -> both fit with ambiguity note.
    let balanced = &[
        "Ár var alda",
        "þar er Ymir bygði",
        "vara sandr né sær",
        "né svalar unnir",
        "jǫrð fannsk æva",
        "né upphiminn",
        "seggir samkundu",
        "sú var nýtt fæstum",
    ];
    let bal_all = check("non", balanced, true, None);
    let bal_f = bal_all
        .metres
        .iter()
        .find(|m| m.metre_id == "fornyrdislag")
        .unwrap();
    let bal_m = bal_all
        .metres
        .iter()
        .find(|m| m.metre_id == "malahattr")
        .unwrap();
    let bal_f_only = check("non", balanced, true, Some("fornyrdislag")).metres[0].clone();
    let bal_m_only = check("non", balanced, true, Some("malahattr")).metres[0].clone();
    assert_eq!(bal_f.verdict, bal_f_only.verdict);
    assert_eq!(bal_m.verdict, bal_m_only.verdict);
    assert!(
        bal_f
            .assumptions
            .iter()
            .any(|a| a.code == "stanza_ambiguous_fornyrdislag_malahattr")
    );
    assert!(
        bal_m
            .assumptions
            .iter()
            .any(|a| a.code == "stanza_ambiguous_fornyrdislag_malahattr")
    );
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
