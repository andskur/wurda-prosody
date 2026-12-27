//! Permanent deterministic chance-control test for verse metre checks.
//!
//! Uses a fixed-seed PRNG (`SplitMix64`) with zero Rundata text:
//! - Old Norse (`non`) pool is drawn strictly from the public-domain texts
//!   already used in `tests/verse.rs` and `docs/verse.md`.
//! - Proto-Germanic (`gem-pro`) pool consists of reconstructed lexicon lemmas
//!   and common unstressed words.

use std::time::Instant;

use wurda_prosody::{Prosody, Verdict, VerseInput, VerseWord};

const SEED: u64 = 0x5755_5244_415F_3536;

#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn gen_range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.gen_range(i + 1);
            items.swap(i, j);
        }
    }
}

const VOLUSPA_3: &[&str] = &[
    "Ár var alda",
    "þar er Ymir bygði",
    "vara sandr né sær",
    "né svalar unnir",
    "jǫrð fannsk æva",
    "né upphiminn",
    "gap var ginnunga",
    "en gras hvergi",
];

const ATLAMAL_1: &[&str] = &[
    "Frétt hefir ǫld ófu",
    "þá er endr um gørðu",
    "seggir samkundu",
    "sú var nýtt fæstum",
    "Œxtu einmæli",
    "yggt var þeim síðan",
    "ok it sama sonum Gjúka",
    "er váru sannráðnir",
];

const HAVAMAL_77: &[&str] = &[
    "Deyr fé",
    "deyja frændr",
    "deyr sjálfr it sama",
    "ek veit einn",
    "at aldri deyr",
    "dómr um dauðan hvern",
];

// Bugge (1867, p. 62), Norrœn fornkvæði (public domain), Hávamál 149 (galdralag).
const HAVAMAL_149: &[&str] = &[
    "Þat kann ek it fjórða",
    "ef mér fyrðar bera",
    "bǫnd at boglimum",
    "svá ek gel",
    "at ek ganga má",
    "sprettr mér af fótum fjǫturr",
    "en af hǫndum hapt",
];

// Söderberg & Brate (1900-1906, public domain) / O'Donoghue (2023), Karlevi stanza.
const KARLEVI: &[&str] = &[
    "Folginn liggr hinns fylgðu",
    "flestr vissi þat mestar",
    "dæðir dolga Þrúðar",
    "draugr í þeimsi haugi",
    "Munat reið-Viðurr ráða",
    "rógstarkr í Danmörku",
    "Endils jörmungrundar",
    "ørgrandari landi",
];

// Sievers (1893, §60, p. 93, public domain), Háttatal 1 first half.
const HATTATAL_1_HALF: &[&str] = &[
    "Lætr sá er Hákon heitir",
    "hann rekkir lið bannat",
    "jǫrð kann frelsa fyrðum",
    "friðrofs konungr ofsa",
];

// Brate (1911, pp. 233-236, public domain) / Nordström (2023, pp. 17-18), Rök Theodoric stanza.
const ROK_THEODORIC: &[&str] = &[
    "Rēð Þiauðrikr",
    "hinn þurmōði",
    "stilliʀ flutna",
    "strąndu Hræiðmaraʀ",
    "sitiʀ nū garuʀ",
    "ą̄ guta sīnum",
    "skialdi uƀ fatlaðʀ",
    "skati Mǣringa",
];

const GEM_PRO_POOL: &[&str] = &[
    "wulfaz",
    "dagaz",
    "horną",
    "gastiz",
    "harjaz",
    "erlaz",
    "rūnō",
    "swerdą",
    "stainaz",
    "kurną",
    "walhaz",
    "beraną",
    "faraną",
    "gebaną",
    "tawjaną",
    "wurkijaną",
    "satjaną",
    "faihijaną",
    "haitaną",
    "hlaaiwidō",
    "maguz",
    "mannz",
    "mōder",
    "fadēr",
    "brōþēr",
    "sunuz",
    "nahtz",
    "landą",
    "watar",
    "fōr",
    "gōdaz",
    "langaz",
    "aldaz",
    "berhtaz",
    "blōdą",
    "dōmaz",
    "ehwaz",
    "frawjô",
    "gildą",
    "handuz",
    "hūsą",
    "īsą",
    "jērą",
    "kuningaz",
    "līfą",
    "mundō",
    "namô",
    "ōþalą",
    "rīkiją",
    "skipą",
    "staliz",
    "skildiz",
    "spōaną",
    "trewą",
    "þewaz",
    "uraz",
    "winiz",
    "ek",
    "sa",
    "an",
    "ok",
    "ni",
    "at",
    "bi",
    "ef",
];

fn build_non_pool() -> Vec<&'static str> {
    let mut pool = Vec::new();
    for stanza in [
        VOLUSPA_3,
        ATLAMAL_1,
        HAVAMAL_77,
        HAVAMAL_149,
        KARLEVI,
        HATTATAL_1_HALF,
        ROK_THEODORIC,
    ] {
        for line in stanza {
            pool.extend(line.split_whitespace());
        }
    }
    pool
}

fn check_verdict(
    prosody: &Prosody,
    lang: &str,
    metre: &str,
    lines: Vec<Vec<VerseWord>>,
    line_breaks_given: bool,
) -> Verdict {
    prosody
        .check_verse(&VerseInput {
            language: lang.to_owned(),
            lines,
            line_breaks_given,
            metre: Some(metre.to_owned()),
        })
        .expect("check_verse succeeds")
        .metres[0]
        .verdict
}

fn to_lines(stanza: &[&str]) -> Vec<Vec<VerseWord>> {
    stanza
        .iter()
        .map(|l| l.split_whitespace().map(VerseWord::plain).collect())
        .collect()
}

fn random_lines(rng: &mut Rng, pool: &[&str], counts: &[usize]) -> Vec<Vec<VerseWord>> {
    counts
        .iter()
        .map(|&len| {
            (0..len)
                .map(|_| VerseWord::plain(pool[rng.gen_range(pool.len())]))
                .collect()
        })
        .collect()
}

fn shuffled_stanza(rng: &mut Rng, stanza: &[&str], keep_line_breaks: bool) -> Vec<Vec<VerseWord>> {
    let mut words: Vec<&str> = stanza.iter().flat_map(|l| l.split_whitespace()).collect();
    rng.shuffle(&mut words);
    if !keep_line_breaks {
        return vec![words.into_iter().map(VerseWord::plain).collect()];
    }
    let mut idx = 0usize;
    stanza
        .iter()
        .map(|line| {
            let count = line.split_whitespace().count();
            let out = words[idx..idx + count]
                .iter()
                .copied()
                .map(VerseWord::plain)
                .collect();
            idx += count;
            out
        })
        .collect()
}

#[test]
fn chance_control_rates_and_positive_regressions() {
    let started = Instant::now();
    let prosody = Prosody::builtin();
    let non_pool = build_non_pool();
    let mut rng = Rng(SEED);

    // 1. Positive regressions that must remain intact.
    assert_eq!(
        check_verdict(prosody, "non", "fornyrdislag", to_lines(VOLUSPA_3), true),
        Verdict::Fits
    );
    assert_eq!(
        check_verdict(prosody, "non", "malahattr", to_lines(ATLAMAL_1), true),
        Verdict::Fits
    );
    assert_eq!(
        check_verdict(prosody, "non", "ljodahattr", to_lines(HAVAMAL_77), true),
        Verdict::Fits
    );
    assert_eq!(
        check_verdict(prosody, "non", "galdralag", to_lines(HAVAMAL_77), true),
        Verdict::DoesNotFit
    );
    assert_eq!(
        check_verdict(prosody, "non", "malahattr", to_lines(HAVAMAL_77), true),
        Verdict::DoesNotFit
    );
    assert_eq!(
        check_verdict(prosody, "non", "galdralag", to_lines(HAVAMAL_149), true),
        Verdict::Fits
    );
    assert_eq!(
        check_verdict(prosody, "non", "drottkvaett", to_lines(KARLEVI), true),
        Verdict::Fits
    );
    // Karlevi without line breaks still fits drottkvaett.
    let karlevi_flat = vec![
        KARLEVI
            .iter()
            .flat_map(|l| l.split_whitespace())
            .map(VerseWord::plain)
            .collect(),
    ];
    assert_eq!(
        check_verdict(prosody, "non", "drottkvaett", karlevi_flat, false),
        Verdict::Fits
    );

    // 2. Germanic long line (gem-pro): given breaks (record rate only) and chosen breaks (<= 5%).
    let mut gll_gem_2x2 = 0usize;
    for _ in 0..100 {
        if check_verdict(
            prosody,
            "gem-pro",
            "germanic_long_line",
            random_lines(&mut rng, GEM_PRO_POOL, &[2, 2]),
            true,
        ) == Verdict::Fits
        {
            gll_gem_2x2 += 1;
        }
    }
    let mut gll_gem_3x3 = 0usize;
    for _ in 0..100 {
        if check_verdict(
            prosody,
            "gem-pro",
            "germanic_long_line",
            random_lines(&mut rng, GEM_PRO_POOL, &[3, 3]),
            true,
        ) == Verdict::Fits
        {
            gll_gem_3x3 += 1;
        }
    }
    println!("germanic_long_line (gem-pro) given 2+2: {gll_gem_2x2}/100");
    println!("germanic_long_line (gem-pro) given 3+3: {gll_gem_3x3}/100");

    let mut gll_gem_auto = 0usize;
    let mut gll_gem_auto_total = 0usize;
    for len in [4usize, 6, 8, 12] {
        let mut len_fits = 0usize;
        for _ in 0..60 {
            gll_gem_auto_total += 1;
            if check_verdict(
                prosody,
                "gem-pro",
                "germanic_long_line",
                random_lines(&mut rng, GEM_PRO_POOL, &[len]),
                false,
            ) == Verdict::Fits
            {
                len_fits += 1;
                gll_gem_auto += 1;
            }
        }
        println!("germanic_long_line (gem-pro) chosen len={len}: {len_fits}/60");
    }
    assert_eq!(
        gll_gem_auto, 0,
        "germanic_long_line (gem-pro) chosen breaks must never return fits ({gll_gem_auto}/{gll_gem_auto_total})"
    );

    // 3. Germanic long line (non): given breaks (record rate) and chosen breaks (<= 5%).
    let mut gll_non_2x2 = 0usize;
    let mut gll_non_3x3 = 0usize;
    let mut gll_non_auto = 0usize;
    for _ in 0..100 {
        if check_verdict(
            prosody,
            "non",
            "germanic_long_line",
            random_lines(&mut rng, &non_pool, &[2, 2]),
            true,
        ) == Verdict::Fits
        {
            gll_non_2x2 += 1;
        }
        if check_verdict(
            prosody,
            "non",
            "germanic_long_line",
            random_lines(&mut rng, &non_pool, &[3, 3]),
            true,
        ) == Verdict::Fits
        {
            gll_non_3x3 += 1;
        }
        let len = [4usize, 6, 8, 12][rng.gen_range(4)];
        if check_verdict(
            prosody,
            "non",
            "germanic_long_line",
            random_lines(&mut rng, &non_pool, &[len]),
            false,
        ) == Verdict::Fits
        {
            gll_non_auto += 1;
        }
    }
    println!("germanic_long_line (non) given 2+2: {gll_non_2x2}/100");
    println!("germanic_long_line (non) given 3+3: {gll_non_3x3}/100");
    println!("germanic_long_line (non) chosen: {gll_non_auto}/100");
    assert!(gll_non_auto <= 5);

    // 4. Old Norse metres: 40 shuffled reference stanzas + 60 random word lists per mode.
    let specs: &[(&str, &[&str], &[usize])] = &[
        ("fornyrdislag", VOLUSPA_3, &[3, 3, 3, 3, 3, 3, 3, 3]),
        ("malahattr", ATLAMAL_1, &[3, 4, 3, 4, 3, 4, 4, 3]),
        ("ljodahattr", HAVAMAL_77, &[2, 2, 4, 3, 3, 4]),
        ("galdralag", HAVAMAL_149, &[4, 4, 3, 3, 4, 5, 4]),
        ("drottkvaett", KARLEVI, &[4, 4, 3, 4, 3, 3, 2, 2]),
    ];

    let mut exceeded = Vec::new();
    for &(metre_id, stanza, shape) in specs {
        let mut given_shuf_fits = 0usize;
        let mut given_rand_fits = 0usize;
        let mut auto_shuf_fits = 0usize;
        let mut auto_rand_fits = 0usize;

        for _ in 0..40 {
            if check_verdict(
                prosody,
                "non",
                metre_id,
                shuffled_stanza(&mut rng, stanza, true),
                true,
            ) == Verdict::Fits
            {
                given_shuf_fits += 1;
            }
            if check_verdict(
                prosody,
                "non",
                metre_id,
                shuffled_stanza(&mut rng, stanza, false),
                false,
            ) == Verdict::Fits
            {
                auto_shuf_fits += 1;
            }
        }
        let flat_len: usize = shape.iter().sum();
        for i in 0..60 {
            if check_verdict(
                prosody,
                "non",
                metre_id,
                random_lines(&mut rng, &non_pool, shape),
                true,
            ) == Verdict::Fits
            {
                given_rand_fits += 1;
            }
            // Mix full-stanza lengths and shorter fragments.
            let auto_len = if i < 40 {
                flat_len
            } else {
                [6usize, 8, 10, 12][i % 4]
            };
            if check_verdict(
                prosody,
                "non",
                metre_id,
                random_lines(&mut rng, &non_pool, &[auto_len]),
                false,
            ) == Verdict::Fits
            {
                auto_rand_fits += 1;
            }
        }

        let given_total = given_shuf_fits + given_rand_fits;
        let auto_total = auto_shuf_fits + auto_rand_fits;
        println!(
            "{metre_id} given: {given_total}/100 (shuffled {given_shuf_fits}/40, random {given_rand_fits}/60)"
        );
        println!(
            "{metre_id} chosen: {auto_total}/100 (shuffled {auto_shuf_fits}/40, random {auto_rand_fits}/60)"
        );
        if given_total > 5 {
            exceeded.push(format!("{metre_id} given: {given_total}/100"));
        }
        if auto_total > 5 {
            exceeded.push(format!("{metre_id} chosen: {auto_total}/100"));
        }
    }

    let elapsed = started.elapsed();
    println!("chance test elapsed: {elapsed:.2?}");
    assert!(
        exceeded.is_empty(),
        "chance controls exceeded 5%: {}",
        exceeded.join(", ")
    );
    assert!(
        elapsed.as_secs_f64() < 10.0,
        "chance test took too long: {elapsed:?}"
    );
}

/// Words from the Beowulf lines that Schipper (1910, §§33-35, pp. 46-54) quotes.
const ANG_POOL: &[&str] = &[
    "hwæt",
    "wē",
    "Gārdena",
    "in",
    "gēardagum",
    "lange",
    "hwīle",
    "him",
    "wæs",
    "līffrēa",
    "Scyldes",
    "eaferan",
    "Scedelandum",
    "þā",
    "Scyld",
    "gewāt",
    "tō",
    "hī",
    "hyne",
    "brimes",
    "faroðe",
    "īsig",
    "ond",
    "ūtfūs",
    "æðelinges",
    "fær",
    "on",
    "flōdes",
    "ǣht",
    "feor",
    "gewītan",
    "burgum",
    "Bēowulf",
    "Scyldinga",
    "gebād",
    "wintra",
    "worn",
    "ǣr",
    "onweg",
    "hwurfe",
];

#[test]
fn old_english_long_line_chance_rates() {
    let prosody = Prosody::builtin();
    let mut rng = Rng(SEED);
    let mut rate = |shape: &[usize], given: bool| {
        (0..100)
            .filter(|_| {
                let lines = random_lines(&mut rng, ANG_POOL, shape);
                check_verdict(prosody, "ang", "germanic_long_line", lines, given) == Verdict::Fits
            })
            .count()
    };
    // Two alliterating words are enough for a line whose break is given, so many random lines fit.
    // The bounds hold the measured rates (35 and 42) and catch rules that become looser.
    for (shape, bound) in [([2, 2], 45), ([3, 3], 52)] {
        let fits = rate(&shape, true);
        println!("germanic_long_line (ang) given {shape:?}: {fits}/100");
        assert!(fits <= bound, "given {shape:?}: {fits} of 100 fit");
    }
    let chosen: usize = [4usize, 6, 8, 12]
        .iter()
        .map(|&len| rate(&[len], false))
        .sum();
    assert_eq!(chosen, 0, "chosen breaks must never return fits");
}
