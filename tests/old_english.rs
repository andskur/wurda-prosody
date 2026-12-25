//! Old English rules checked on lines that Schipper (1910, §§18-35, pp. 24-54) quotes. The words
//! keep that edition's length marks. The poems are in the public domain.

use wurda_prosody::{
    MetreResult, Prosody, ProsodyOptions, RhymeKind, RuleStatus, StressMark, UsageLabel, Verdict,
    VerseInput, VerseWord, WordPos,
};

fn plain(half: &str) -> Vec<VerseWord> {
    half.split_whitespace().map(VerseWord::plain).collect()
}

fn check(on: Vec<VerseWord>, off: Vec<VerseWord>) -> MetreResult {
    Prosody::builtin()
        .check_verse(&VerseInput {
            language: "ang".to_owned(),
            lines: vec![on, off],
            line_breaks_given: true,
            metre: Some("germanic_long_line".to_owned()),
        })
        .expect("check_verse succeeds")
        .metres
        .remove(0)
}

const LINES: &[(&str, &str, &str, &str)] = &[
    ("Beowulf 1", "Hwæt! wē Gārdena", "in gēardagum", "g"),
    ("Beowulf 16", "lange hwīle.", "Him wæs līffrēa", "l"),
    ("Beowulf 19", "Scyldes eaferan", "Scedelandum in", "sc"),
    ("Beowulf 26", "him þā Scyld gewāt", "tō gescæphwīle", "sc"),
    ("Beowulf 28", "hī hyne þā ætbǣron", "tō brimes faroðe", "b"),
    ("Beowulf 33", "īsig ond ūtfūs", "æðelinges fær", "vowel:æ"),
    ("Beowulf 42", "on flōdes ǣht", "feor gewītan", "f"),
    ("Beowulf 53", "þā wæs on burgum", "Bēowulf Scyldinga", "b"),
    ("Beowulf 146", "hūsa sēlest.", "Wæs sēo hwīl micel", "h"),
    ("Beowulf 204", "hwētton higerōfne", "hǣl scēawedon", "h"),
    (
        "Beowulf 264",
        "gebād wintra worn",
        "ǣr hē onweg hwurfe",
        "w",
    ),
    ("Beowulf 1412", "hē fēara sum", "beforan gengde", "f"),
    ("Beowulf 1785", "Gēat wæs glædmōd,", "geong sōna tō", "g"),
    ("Beowulf 2115", "swā hē þǣrinne", "andlangne dæg", "vowel:a"),
    ("Genesis 162", "sīd ætsomne", "þā gesundrod wæs", "s"),
    ("Phoenix 71", "hālge under heofonum", "holtes frætwe", "h"),
];

#[test]
fn quoted_lines_fit_the_long_line() {
    for &(name, on, off, head) in LINES {
        let mut on = plain(on);
        if name == "Beowulf 28" {
            // The dictionary knows ætberan as æt- and beran.
            on[3].unstressed_prefix = Some("æt".to_owned());
        }
        let got = check(on, plain(off));
        assert_eq!(got.verdict, Verdict::Fits, "{name}: {got:?}");
        assert_eq!(got.usage, UsageLabel::PeriodForm);
        assert_eq!(got.lines[1].head_stave.as_deref(), Some(head), "{name}");
        assert!(
            got.assumptions
                .iter()
                .all(|a| a.code != "rhythm_not_judged")
        );
    }
}

#[test]
fn sc_and_plain_s_do_not_alliterate() {
    let got = check(plain("scyld gesette"), plain("sunnan ond mōnan"));
    // gesette carries the stave, scyld does not.
    assert_eq!(got.lines[0].staves.len(), 1);
    assert_eq!(got.lines[0].staves[0].word, "gesette");
    let got = check(plain("scyldas scearpe"), plain("sunnan ond mōnan"));
    assert_eq!(got.verdict, Verdict::DoesNotFit);
}

#[test]
fn prefix_from_the_caller_moves_the_stave() {
    // Beowulf 2126: bronde forbærnan, ne on bǣl hladan.
    let mut on = plain("sweord forbærnan");
    assert_eq!(
        check(on.clone(), plain("ne on bǣl hladan")).verdict,
        Verdict::DoesNotFit
    );
    on[1].unstressed_prefix = Some("for".to_owned());
    assert_eq!(check(on, plain("ne on bǣl hladan")).verdict, Verdict::Fits);

    // Some("") keeps a word whole, and a prefix that the word does not have changes nothing.
    let mut whole = plain("gesettan");
    whole[0].unstressed_prefix = Some(String::new());
    let got = check(whole, plain("gumena drēam"));
    assert_eq!(got.lines[0].staves[0].stave, "g");
}

#[test]
fn ge_is_a_prefix_only_before_a_stem() {
    for (word, stave) in [
        ("geong", "g"),
        ("geard", "g"),
        ("gelda", "g"),
        ("gewāt", "w"),
        ("gestōd", "st"),
        ("ġesceaft", "sc"),
    ] {
        let mut on = vec![VerseWord::plain(word)];
        on.push(VerseWord {
            stress: Some(StressMark::Unstressed),
            ..VerseWord::plain("þā")
        });
        let off = match stave {
            "g" => "gōd cyning",
            "w" => "wīs cyning",
            "st" => "stān ond wæter",
            _ => "scyld ond wæter",
        };
        let got = check(on, plain(off));
        assert_eq!(got.lines[0].staves[0].stave, stave, "{word}");
    }
}

#[test]
fn finite_verb_may_stand_before_the_head_stave() {
    // Beowulf 199: gōdne gegyrwan, cwæð hē gūðcyning.
    let on = plain("gōdne gegyrwan");
    let mut off = plain("cwæð hē gūðcyning");
    assert_eq!(check(on.clone(), off.clone()).verdict, Verdict::DoesNotFit);
    off[0].pos = Some(WordPos::Verb);
    off[2].pos = Some(WordPos::Noun);
    let got = check(on, off);
    assert_eq!(got.verdict, Verdict::Fits, "{got:?}");
    assert_eq!(got.lines[1].staves[0].word, "gūðcyning");
    assert!(
        got.assumptions
            .iter()
            .any(|a| a.code == "verb_before_head_stave")
    );

    // Beowulf 1441: the verb itself may carry the head stave.
    let mut off = plain("gyrede hine Bēowulf");
    off[0].pos = Some(WordPos::Verb);
    let got = check(plain("gryrelīcne gist."), off);
    assert_eq!(got.verdict, Verdict::Fits);
    assert_eq!(got.lines[1].staves[0].word, "gyrede");
}

#[test]
fn short_diphthongs_resolve_and_long_ones_do_not() {
    let detail = |r: &MetreResult| {
        r.lines[0]
            .rules
            .iter()
            .find(|x| x.rule == "positions")
            .map(|x| (x.status, x.detail.clone()))
    };
    // Ten syllables: three short stems resolve to seven positions, long stems stay at ten.
    let fits = check(plain("eaferan eaferan on eaferan"), plain("eald ond geong"));
    assert_eq!(detail(&fits).expect("positions").0, RuleStatus::Pass);
    let long = check(plain("ēaferan ēaferan on ēaferan"), plain("eald ond geong"));
    assert_eq!(detail(&long).expect("positions").0, RuleStatus::Miss);
}

#[test]
fn norse_metres_are_modern_use_for_old_english() {
    let res = Prosody::builtin()
        .check_verse(&VerseInput {
            language: "ang".to_owned(),
            lines: vec![plain("on flōdes ǣht"), plain("feor gewītan")],
            line_breaks_given: true,
            metre: None,
        })
        .expect("check_verse succeeds");
    assert_eq!(res.metres[0].metre_id, "germanic_long_line");
    for m in &res.metres[1..] {
        assert_eq!(m.usage, UsageLabel::ModernUse);
        assert_eq!(m.usage_note.as_deref(), Some("modern use of a Norse metre"));
    }
}

#[test]
fn single_words_alliterate_and_rhyme() {
    let p = Prosody::builtin();
    let opts = ProsodyOptions::default();
    let lemmas = ["bærnan", "standan", "writan", "ān"];
    let stave = |word: &str, verb: bool| {
        let s = p
            .stressed_part("ang", word, verb, opts, |c| lemmas.contains(&c))
            .expect("known language")
            .expect("stressed part");
        (
            s.skipped_prefix.clone(),
            p.stave(&s, opts).expect("stave").expect("stave"),
        )
    };
    let alliterate = |a: &str, b: &str| p.alliterates(&stave(a, false).1, &stave(b, false).1, opts);
    assert!(alliterate("cyning", "cræft"));
    assert!(alliterate("ċild", "cyning"));
    assert!(alliterate("ġēar", "gōd"));
    assert!(alliterate("hūs", "hlāford"));
    assert!(alliterate("æþeling", "īsiġ"));
    assert!(alliterate("sċip", "scyld"));
    assert!(!alliterate("sǣ", "stān"));
    assert_eq!(stave("forbærnan", true).0.as_deref(), Some("for"));
    // A noun keeps the stress on ofer-, a verb does not.
    assert_eq!(stave("oferstandan", true).0.as_deref(), Some("ofer"));
    assert_eq!(stave("oferstandan", false).0, None);

    let rime = |word: &str| {
        let s = p
            .stressed_part("ang", word, false, opts, |_| false)
            .expect("known language")
            .expect("stressed part");
        p.rime(&s, opts).expect("rime").expect("rime")
    };
    let full = |a, b| {
        p.rhymes("ang", &rime(a), &rime(b), RhymeKind::Full, opts)
            .expect("rhymes")
    };
    assert!(full("stān", "bān"));
    assert!(full("dēor", "bēor"));
    assert!(!full("dēor", "heort"));
}
