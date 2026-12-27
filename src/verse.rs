//! Pure, deterministic, bounded verse metre checker for old Germanic and Old Norse metres.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::error::ProsodyError;
use crate::model::{
    CadenceRule, LineRhymeRule, LineRole, MetreLineRule, MetreRulesFile, MissingRhymeSeverity,
    RhymeKind, StanzaRhythmRule, Stave,
};
use crate::prosody::{CompiledLanguageRules, Prosody, first_token_letters, strip_diacritics};

const EARLY_RHYTHM_NOT_JUDGED_DETAIL: &str = "For early runic and Proto-Germanic texts, only alliteration is judged; rhythm and syllable weight were not judged (Marold 2011, p. 86). Alliteration alone does not prove verse, because short texts can alliterate by chance.";

/// Maximum permitted character length across all words in a verse request.
pub const MAX_VERSE_CHARS: usize = 8_192;

/// Maximum permitted total word count in a verse request.
pub const MAX_VERSE_WORDS: usize = 512;

/// Maximum permitted line count in a verse request.
pub const MAX_VERSE_LINES: usize = 64;

/// Upper bound on states explored when choosing line divisions automatically.
pub const MAX_AUTO_DIVISION_STATES: usize = 4_096;

/// Optional part-of-speech hint supplied with a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WordPos {
    /// Noun.
    Noun,
    /// Proper noun / personal name.
    ProperNoun,
    /// Adjective.
    Adjective,
    /// Numeral.
    Numeral,
    /// Finite or non-finite verb.
    Verb,
    /// Adverb.
    Adverb,
    /// Pronoun or determiner.
    Pronoun,
    /// Preposition / adposition.
    Preposition,
    /// Conjunction.
    Conjunction,
    /// Particle.
    Particle,
    /// Auxiliary verb.
    Auxiliary,
    /// Other or unknown part of speech.
    Other,
}

/// Optional explicit stress override supplied by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StressMark {
    /// Force the word to be treated as stressed.
    Stressed,
    /// Force the word to be treated as unstressed.
    Unstressed,
}

/// One input word with optional lexical annotations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerseWord {
    /// Surface word text in normalised spelling.
    pub text: String,
    /// Optional part of speech (from caller or lexicon lookup).
    #[serde(default)]
    pub pos: Option<WordPos>,
    /// Optional manual stress mark.
    #[serde(default)]
    pub stress: Option<StressMark>,
    /// Optional stable lexicon entry ID.
    #[serde(default)]
    pub entry_id: Option<String>,
    /// Unstressed prefix found by the caller, in normalised spelling (for example `"for"` in
    /// Old English `forbærnan`). `Some("")` says that the word has none. `None` leaves the choice
    /// to the always unstressed prefixes in the language's rules.
    #[serde(default)]
    pub unstressed_prefix: Option<String>,
}

impl VerseWord {
    /// Creates an unannotated word.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            pos: None,
            stress: None,
            entry_id: None,
            unstressed_prefix: None,
        }
    }
}

/// Input to [`Prosody::check_verse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerseInput {
    /// Language code (for example `"gem-pro"` or `"non"`).
    pub language: String,
    /// Lines of words. If `line_breaks_given` is `false`, all words may be in one line.
    pub lines: Vec<Vec<VerseWord>>,
    /// Whether the caller supplied intentional line breaks.
    pub line_breaks_given: bool,
    /// Optional single metre ID to check; `None` checks every loaded metre.
    #[serde(default)]
    pub metre: Option<String>,
}

/// Four-valued verdict for a metre check. No single numeric score is returned anywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// All required rules pass (assumptions may still be noted).
    Fits,
    /// Only minor or historically attested deviations occur.
    Close,
    /// Core required rules fail.
    DoesNotFit,
    /// Insufficient input or unresolved information prevents a verdict.
    CannotTell,
}

/// Whether a metre belongs to the input language's historical period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageLabel {
    /// Metre is native to the language's historical period.
    PeriodForm,
    /// Later Norse metre applied to an earlier language (such as Proto-Germanic).
    ModernUse,
}

/// Source of line breaks used in an analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DivisionMode {
    /// Caller supplied the line breaks.
    Given,
    /// Engine selected line breaks automatically within its search bound.
    ChosenByWurda,
}

/// Outcome status of one rule check on a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleStatus {
    /// Rule passed.
    Pass,
    /// Rule failed.
    Miss,
    /// Rule was not judged (for example rhythm in early runic texts).
    Unknown,
}

/// Individual rule check outcome with a stable machine-readable reason code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleOutcome {
    /// Rule category (for example `"alliteration"`, `"positions"`, `"rhyme"`, `"cadence"`).
    pub rule: String,
    /// Pass, miss, or unknown.
    pub status: RuleStatus,
    /// Stable reason code.
    pub reason_code: String,
    /// Plain-English explanation.
    pub detail: String,
    /// Scholarly source backing the rule.
    pub source: String,
}

/// Explicit assumption or note recorded during checking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assumption {
    /// Optional 0-based line index where the assumption applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_index: Option<usize>,
    /// Stable assumption code.
    pub code: String,
    /// Plain-English note.
    pub detail: String,
}

/// One alliterating stave occurrence inside a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaveOccurrence {
    /// 0-based word index within the line.
    pub word_index: usize,
    /// Surface word text.
    pub word: String,
    /// Normalised stave value (for example `"h"`, `"st"`, `"vowel:a"`).
    pub stave: String,
    /// True if this word carries the head stave (*höfuðstafr*).
    pub is_head_stave: bool,
    /// True if a normally unstressed word was promoted to carry this stave.
    pub promoted: bool,
}

/// One internal rhyme (*hending*) pair inside a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RhymePair {
    /// Type of rhyme matched (`Full` or `Half`).
    pub kind: RhymeKind,
    /// 0-based index of the first word.
    pub first_word_index: usize,
    /// First word text.
    pub first_word: String,
    /// First rhyming syllable index inside the word.
    pub first_syllable: usize,
    /// Matched vowel+coda snippet for the first syllable.
    pub first_segment: String,
    /// 0-based index of the second word.
    pub second_word_index: usize,
    /// Second word text.
    pub second_word: String,
    /// Second rhyming syllable index inside the word.
    pub second_syllable: usize,
    /// Matched vowel+coda snippet for the second syllable.
    pub second_segment: String,
    /// Whether the second rhyming syllable occupies the second-to-last syllable of the line.
    pub second_is_penultimate: bool,
    /// True when matched using an early skaldic vowel equivalence (such as `a` : `ǫ`).
    pub used_vowel_equivalence: bool,
}

/// Detailed analysis for a single line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineAnalysis {
    /// 0-based line index.
    pub index: usize,
    /// Structural role assigned to this line.
    pub role: LineRole,
    /// Words assigned to this line.
    pub words: Vec<String>,
    /// Raw syllable count before resolution or word merging.
    pub raw_syllables: usize,
    /// Metrical position count after resolution and word merging.
    pub resolved_syllables: usize,
    /// Word indices treated as stressed.
    pub stressed_words: Vec<usize>,
    /// Alliterating staves participating in this line.
    pub staves: Vec<StaveOccurrence>,
    /// Head stave of this line (if off-verse).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_stave: Option<String>,
    /// Internal rhyme pairs found on this line.
    pub rhymes: Vec<RhymePair>,
    /// Individual rule outcomes for this line.
    pub rules: Vec<RuleOutcome>,
}

/// Result for one metre checked against the input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetreResult {
    /// Metre ID (for example `"drottkvaett"`).
    pub metre_id: String,
    /// Display name.
    pub metre_name: String,
    /// Period classification label.
    pub usage: UsageLabel,
    /// Human-readable usage note when `usage == UsageLabel::ModernUse`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_note: Option<String>,
    /// Four-valued verdict.
    pub verdict: Verdict,
    /// Whether the input is shorter than a full stanza.
    pub fragment: bool,
    /// Whether line breaks were given or chosen automatically.
    pub division: DivisionMode,
    /// Number of equally good divisions found when `division == DivisionMode::ChosenByWurda`.
    pub equally_good_divisions: usize,
    /// Explicit assumptions and notes recorded for this check.
    pub assumptions: Vec<Assumption>,
    /// Per-line analysis results.
    pub lines: Vec<LineAnalysis>,
}

/// Public summary metadata for a loaded metre definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetreSummary {
    /// Metre ID.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Plain-English description.
    pub description: String,
    /// Historical period string (`"proto_germanic"` or `"old_norse"`).
    pub period: String,
    /// Native language codes.
    pub native_languages: Vec<String>,
    /// Expected stanza line count.
    pub stanza_lines: u16,
    /// Rule sources.
    pub sources: Vec<String>,
}

/// Complete output of [`Prosody::check_verse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerseCheckResult {
    /// Language code checked.
    pub language: String,
    /// Rule pack content version used.
    pub rule_pack_version: String,
    /// Results ordered with period forms first, then modern-use later Norse metres.
    pub metres: Vec<MetreResult>,
}

#[derive(Debug, Clone)]
struct Syllable {
    syllable_in_word: usize,
    nucleus: String,
    coda_raw: String,
    is_long: bool,
    is_stressed_syllable: bool,
}

#[derive(Debug, Clone)]
struct PreparedWord {
    text: String,
    norm: String,
    pos: Option<WordPos>,
    explicit_stress: Option<StressMark>,
    unstressed_group: Option<String>,
    stave: Option<Stave>,
    syllables: Vec<Syllable>,
    prefix_syllables: usize,
    ends_heavy_trochee: bool,
}

impl PreparedWord {
    fn base_stressed(&self) -> (bool, bool) {
        if let Some(mark) = self.explicit_stress {
            return (mark == StressMark::Stressed, false);
        }
        if let Some(pos) = self.pos {
            let stressed = matches!(
                pos,
                WordPos::Noun
                    | WordPos::ProperNoun
                    | WordPos::Adjective
                    | WordPos::Numeral
                    | WordPos::Verb
                    | WordPos::Adverb
            );
            return (stressed, false);
        }
        if self.unstressed_group.is_some() {
            return (false, false);
        }
        (true, true) // assumed stressed
    }

    fn is_promotable(&self) -> bool {
        if self.explicit_stress == Some(StressMark::Unstressed) {
            return false;
        }
        if let Some(pos) = self.pos {
            return matches!(
                pos,
                WordPos::Pronoun
                    | WordPos::Preposition
                    | WordPos::Conjunction
                    | WordPos::Particle
                    | WordPos::Auxiliary
            );
        }
        self.unstressed_group.is_some()
    }

    fn is_verb(&self) -> bool {
        matches!(self.pos, Some(WordPos::Verb | WordPos::Auxiliary))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct DivisionRank {
    miss_count: usize,
    close_count: usize,
    unknown_count: usize,
    stave_miss_count: usize,
    rhyme_miss_count: usize,
    cadence_miss_count: usize,
    position_miss_count: usize,
    negative_matched_staves: isize,
    assumptions_count: usize,
}

impl Prosody {
    /// Returns summary metadata for all metres present in the loaded rule pack.
    pub fn metres(&self) -> Vec<MetreSummary> {
        self.metres
            .values()
            .map(|m| MetreSummary {
                id: m.id.clone(),
                name: m.name.clone(),
                description: m.description.clone(),
                period: match m.period {
                    crate::model::MetrePeriod::ProtoGermanic => "proto_germanic".to_owned(),
                    crate::model::MetrePeriod::OldNorse => "old_norse".to_owned(),
                },
                native_languages: m.native_languages.clone(),
                stanza_lines: m.stanza_lines,
                sources: m.sources.clone(),
            })
            .collect()
    }

    /// Checks a verse text against one or all loaded metres.
    pub fn check_verse(&self, input: &VerseInput) -> Result<VerseCheckResult, ProsodyError> {
        let lang_rules = self.language_rules(&input.language)?;
        validate_verse_bounds(input)?;

        let selected_metres: Vec<&MetreRulesFile> = match input.metre.as_deref() {
            Some(id) => {
                let m = self
                    .metres
                    .get(id)
                    .ok_or_else(|| ProsodyError::UnknownMetre { id: id.to_owned() })?;
                vec![m]
            }
            None => {
                let mut all: Vec<&MetreRulesFile> = self.metres.values().collect();
                all.sort_by(|a, b| {
                    let a_native = a.native_languages.iter().any(|l| l == &input.language);
                    let b_native = b.native_languages.iter().any(|l| l == &input.language);
                    b_native
                        .cmp(&a_native)
                        .then_with(|| a.stanza_lines.cmp(&b.stanza_lines))
                        .then_with(|| a.id.cmp(&b.id))
                });
                all
            }
        };

        let non_empty_lines: Vec<Vec<VerseWord>> = input
            .lines
            .iter()
            .map(|line| {
                line.iter()
                    .filter(|w| !clean_word_text(&w.text).is_empty())
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .filter(|line| !line.is_empty())
            .collect();

        let mut results = Vec::with_capacity(selected_metres.len());
        for metre in selected_metres {
            let result = evaluate_metre(
                lang_rules,
                &input.language,
                metre,
                &non_empty_lines,
                input.line_breaks_given,
            );
            results.push(result);
        }

        Ok(VerseCheckResult {
            language: input.language.clone(),
            rule_pack_version: self.rule_pack_version().to_owned(),
            metres: results,
        })
    }
}

fn validate_verse_bounds(input: &VerseInput) -> Result<(), ProsodyError> {
    if input.lines.len() > MAX_VERSE_LINES {
        return Err(ProsodyError::InputTooLarge {
            limit_name: "lines",
            actual: input.lines.len(),
            max: MAX_VERSE_LINES,
        });
    }
    let mut total_words = 0usize;
    let mut total_chars = 0usize;
    for line in &input.lines {
        total_words = total_words.saturating_add(line.len());
        if total_words > MAX_VERSE_WORDS {
            return Err(ProsodyError::InputTooLarge {
                limit_name: "words",
                actual: total_words,
                max: MAX_VERSE_WORDS,
            });
        }
        for word in line {
            total_chars = total_chars.saturating_add(word.text.chars().count());
            if total_chars > MAX_VERSE_CHARS {
                return Err(ProsodyError::InputTooLarge {
                    limit_name: "chars",
                    actual: total_chars,
                    max: MAX_VERSE_CHARS,
                });
            }
        }
    }
    Ok(())
}

fn evaluate_metre(
    lang: &CompiledLanguageRules,
    lang_code: &str,
    metre: &MetreRulesFile,
    lines: &[Vec<VerseWord>],
    line_breaks_given: bool,
) -> MetreResult {
    let is_native = metre.native_languages.iter().any(|l| l == lang_code);
    let is_early = lang_code == "gem-pro";
    let usage = if is_native {
        UsageLabel::PeriodForm
    } else {
        UsageLabel::ModernUse
    };
    let usage_note = if is_native {
        None
    } else {
        Some(if is_early {
            "modern use of a later Norse metre".to_owned()
        } else {
            "modern use of a Norse metre".to_owned()
        })
    };

    if lines.is_empty() {
        return MetreResult {
            metre_id: metre.id.clone(),
            metre_name: metre.name.clone(),
            usage,
            usage_note,
            verdict: Verdict::CannotTell,
            fragment: true,
            division: if line_breaks_given {
                DivisionMode::Given
            } else {
                DivisionMode::ChosenByWurda
            },
            equally_good_divisions: 1,
            assumptions: vec![Assumption {
                line_index: None,
                code: "empty_input".to_owned(),
                detail: "no words were supplied".to_owned(),
            }],
            lines: Vec::new(),
        };
    }

    let is_early_allit_only = is_early && !metre.judge_rhythm_in_early_languages;
    let total_words: usize = lines.iter().map(Vec::len).sum();
    if total_words < 2 {
        let mut assumptions = vec![Assumption {
            line_index: None,
            code: "too_few_words".to_owned(),
            detail: "At least two words are required to judge alliteration and verse metre."
                .to_owned(),
        }];
        if is_early_allit_only {
            assumptions.insert(
                0,
                Assumption {
                    line_index: None,
                    code: "rhythm_not_judged".to_owned(),
                    detail: EARLY_RHYTHM_NOT_JUDGED_DETAIL.to_owned(),
                },
            );
        }
        return MetreResult {
            metre_id: metre.id.clone(),
            metre_name: metre.name.clone(),
            usage,
            usage_note,
            verdict: Verdict::CannotTell,
            fragment: true,
            division: if line_breaks_given {
                DivisionMode::Given
            } else {
                DivisionMode::ChosenByWurda
            },
            equally_good_divisions: 1,
            assumptions,
            lines: Vec::new(),
        };
    }

    if line_breaks_given {
        let (line_analyses, mut assumptions, verdict, fragment) =
            evaluate_lines(lang, metre, lines, is_early_allit_only);
        if is_early_allit_only {
            assumptions.insert(
                0,
                Assumption {
                    line_index: None,
                    code: "rhythm_not_judged".to_owned(),
                    detail: EARLY_RHYTHM_NOT_JUDGED_DETAIL.to_owned(),
                },
            );
        }
        return MetreResult {
            metre_id: metre.id.clone(),
            metre_name: metre.name.clone(),
            usage,
            usage_note,
            verdict,
            fragment,
            division: DivisionMode::Given,
            equally_good_divisions: 1,
            assumptions,
            lines: line_analyses,
        };
    }

    // Automatic line division within MAX_AUTO_DIVISION_STATES.
    let flat_words: Vec<VerseWord> = lines.iter().flat_map(|l| l.iter().cloned()).collect();
    let (best_lines, mut best_assumptions, best_verdict, best_fragment, equally_good, exhausted) =
        choose_best_division(lang, metre, &flat_words, is_early_allit_only);
    if is_early_allit_only {
        best_assumptions.insert(
            0,
            Assumption {
                line_index: None,
                code: "rhythm_not_judged".to_owned(),
                detail: EARLY_RHYTHM_NOT_JUDGED_DETAIL.to_owned(),
            },
        );
    }
    let final_verdict = if exhausted {
        best_assumptions.push(Assumption {
            line_index: None,
            code: "division_search_budget_exhausted".to_owned(),
            detail: "Automatic line-division search exhausted its work budget; supply explicit line breaks."
                .to_owned(),
        });
        Verdict::CannotTell
    } else {
        if equally_good > 1 {
            best_assumptions.push(Assumption {
                line_index: None,
                code: "multiple_equal_divisions".to_owned(),
                detail: format!(
                    "{equally_good} line divisions matched equally well; showing the first."
                ),
            });
        }
        if matches!(best_verdict, Verdict::Fits | Verdict::Close) {
            if is_early_allit_only || metre.id == "germanic_long_line" {
                best_assumptions.push(Assumption {
                    line_index: None,
                    code: "division_not_given".to_owned(),
                    detail: "alliterates if divided like this; add line breaks to check it"
                        .to_owned(),
                });
                Verdict::CannotTell
            } else if best_fragment || metre.require_line_breaks_for_fits {
                let detail = if best_fragment {
                    "Matches as an incomplete stanza if divided like this; add line breaks to check it."
                } else {
                    "Matches if divided like this; add line breaks to check it."
                };
                best_assumptions.push(Assumption {
                    line_index: None,
                    code: "division_not_given".to_owned(),
                    detail: detail.to_owned(),
                });
                Verdict::CannotTell
            } else {
                best_verdict
            }
        } else {
            best_verdict
        }
    };

    MetreResult {
        metre_id: metre.id.clone(),
        metre_name: metre.name.clone(),
        usage,
        usage_note,
        verdict: final_verdict,
        fragment: best_fragment,
        division: DivisionMode::ChosenByWurda,
        equally_good_divisions: equally_good,
        assumptions: best_assumptions,
        lines: best_lines,
    }
}

fn choose_best_division(
    lang: &CompiledLanguageRules,
    metre: &MetreRulesFile,
    words: &[VerseWord],
    is_early_allit_only: bool,
) -> (
    Vec<LineAnalysis>,
    Vec<Assumption>,
    Verdict,
    bool,
    usize,
    bool,
) {
    let n = words.len();
    if n <= 1 {
        let single = vec![words.to_vec()];
        let (analyses, assumptions, verdict, fragment) =
            evaluate_lines(lang, metre, &single, is_early_allit_only);
        return (analyses, assumptions, verdict, fragment, 1, false);
    }

    let prepared_all = prepare_line(lang, words);

    if metre.id == "germanic_long_line" {
        return choose_long_line_division(lang, metre, words, &prepared_all, is_early_allit_only);
    }

    let mut work_units = 0usize;
    let mut budget_exhausted = false;
    let mut best_rank: Option<DivisionRank> = None;
    let mut best_result: Option<(Vec<LineAnalysis>, Vec<Assumption>, Verdict, bool)> = None;
    let mut equally_good = 0usize;

    // Precompute word syllable counts and suffix sums once for bounded search + pruning.
    let word_sylls: Vec<usize> = prepared_all
        .iter()
        .map(|pw| pw.syllables.len().max(1))
        .collect();
    let mut suffix_sylls = vec![0usize; n + 1];
    for i in (0..n).rev() {
        suffix_sylls[i] = suffix_sylls[i + 1] + word_sylls[i];
    }
    let max_lines = usize::from(metre.stanza_lines) + 2;
    let max_branch_sylls = metre
        .lines
        .iter()
        .map(|r| r.max_positions.map_or(9usize, |m| usize::from(m) + 2))
        .max()
        .unwrap_or(9);

    let mut breaks = Vec::new();
    let mut candidates: Vec<Vec<usize>> = Vec::new();
    search_divisions(
        lang,
        metre,
        &prepared_all,
        &word_sylls,
        &suffix_sylls,
        max_lines,
        max_branch_sylls,
        0,
        &mut breaks,
        &mut candidates,
        &mut work_units,
        &mut budget_exhausted,
    );
    let mut prepared_slices: Vec<&[PreparedWord]> = Vec::with_capacity(max_lines);
    let mut consider_prepared = |slices: &[&[PreparedWord]]| {
        let (analyses, assumptions, verdict, fragment) =
            evaluate_prepared_lines(lang, metre, slices, is_early_allit_only);
        let rank = rank_evaluation(&analyses, &assumptions);
        match &best_rank {
            None => {
                best_rank = Some(rank);
                best_result = Some((analyses, assumptions, verdict, fragment));
                equally_good = 1;
            }
            Some(prev) if rank < *prev => {
                best_rank = Some(rank);
                best_result = Some((analyses, assumptions, verdict, fragment));
                equally_good = 1;
            }
            Some(prev) if rank == *prev => {
                equally_good += 1;
            }
            _ => {}
        }
    };
    if candidates.is_empty() {
        if !budget_exhausted {
            consider_prepared(&[&prepared_all]);
        }
    } else if !budget_exhausted {
        for cand_breaks in candidates {
            prepared_slices.clear();
            let mut s = 0;
            for end in cand_breaks {
                prepared_slices.push(&prepared_all[s..end]);
                s = end;
            }
            consider_prepared(&prepared_slices);
        }
    }
    let _ = words;

    if budget_exhausted {
        return (Vec::new(), Vec::new(), Verdict::CannotTell, true, 1, true);
    }

    let (analyses, assumptions, verdict, fragment) = best_result
        .unwrap_or_else(|| evaluate_lines(lang, metre, &[words.to_vec()], is_early_allit_only));
    (
        analyses,
        assumptions,
        verdict,
        fragment,
        equally_good.max(1),
        budget_exhausted,
    )
}

fn line_fits_chosen_bounds(
    lang: &CompiledLanguageRules,
    rule: &MetreLineRule,
    words: &[PreparedWord],
) -> bool {
    if words.is_empty() {
        return false;
    }
    let mut natural_stresses = 0usize;
    let mut lift_count = 0usize;
    let mut promotable_count = 0usize;
    for w in words {
        if w.base_stressed().0 {
            natural_stresses += 1;
            if w.norm.contains('-') {
                lift_count += w.norm.split('-').filter(|p| !p.is_empty()).count().max(1);
            } else if w.syllables.len() - w.prefix_syllables >= 3 {
                lift_count += 2;
            } else {
                lift_count += 1;
            }
        } else if w.is_promotable() {
            promotable_count += 1;
        }
    }
    let min_s = usize::from(rule.min_stresses);
    let max_s = usize::from(rule.max_stresses);
    if natural_stresses == 0 || natural_stresses > max_s || lift_count + promotable_count < min_s {
        return false;
    }

    let (raw, min_res, _) = count_line_positions(lang, words, rule.allow_resolution_in_final_lift);
    let min_p = usize::from(rule.min_positions);
    if raw < min_p {
        return false;
    }
    if let Some(max_p) = rule.max_positions
        && min_res > usize::from(max_p)
    {
        return false;
    }
    true
}

fn format_unmatched_detail(before: &[VerseWord], after: &[VerseWord]) -> String {
    let preview = |slice: &[VerseWord]| -> String {
        let mut parts: Vec<&str> = slice.iter().take(6).map(|w| w.text.as_str()).collect();
        if slice.len() > 6 {
            parts.push("...");
        }
        parts.join(" ")
    };
    let total = before.len() + after.len();
    match (!before.is_empty(), !after.is_empty()) {
        (true, true) => format!(
            "Only part of the text was matched as a long line; {} word(s) before ('{}') and {} word(s) after ('{}') were not matched.",
            before.len(),
            preview(before),
            after.len(),
            preview(after)
        ),
        (true, false) => format!(
            "Only part of the text was matched as a long line; {total} preceding word(s) ('{}') were not matched.",
            preview(before)
        ),
        (false, true) => format!(
            "Only part of the text was matched as a long line; {total} remaining word(s) ('{}') were not matched.",
            preview(after)
        ),
        (false, false) => String::new(),
    }
}

#[allow(clippy::type_complexity)]
fn choose_long_line_division(
    lang: &CompiledLanguageRules,
    metre: &MetreRulesFile,
    words: &[VerseWord],
    prepared_all: &[PreparedWord],
    is_early_allit_only: bool,
) -> (
    Vec<LineAnalysis>,
    Vec<Assumption>,
    Verdict,
    bool,
    usize,
    bool,
) {
    let n = words.len();
    // Exhaustive split space exceeds MAX_AUTO_DIVISION_STATES above n=90.
    if n > 90 {
        return (Vec::new(), Vec::new(), Verdict::CannotTell, true, 1, true);
    }
    let on_rule = &metre.lines[0];
    let off_rule = &metre.lines[1];
    let max_pos_on = on_rule.max_positions.map_or(usize::MAX, usize::from);
    let max_pos_off = off_rule.max_positions.map_or(usize::MAX, usize::from);
    let max_stress_on = usize::from(on_rule.max_stresses);
    let max_stress_off = usize::from(off_rule.max_stresses);

    let mut work_units = 0usize;
    let mut budget_exhausted = false;
    let mut best_rank: Option<DivisionRank> = None;
    let mut best_result: Option<(Vec<LineAnalysis>, Vec<Assumption>, Verdict, bool)> = None;
    let mut equally_good = 0usize;

    let mut consider_pass1 = |candidate_lines: Vec<Vec<VerseWord>>| {
        let (analyses, assumptions, verdict, fragment) =
            evaluate_lines(lang, metre, &candidate_lines, is_early_allit_only);
        let rank = rank_evaluation(&analyses, &assumptions);
        match &best_rank {
            None => {
                best_rank = Some(rank);
                best_result = Some((analyses, assumptions, verdict, fragment));
                equally_good = 1;
            }
            Some(prev) if rank < *prev => {
                best_rank = Some(rank);
                best_result = Some((analyses, assumptions, verdict, fragment));
                equally_good = 1;
            }
            Some(prev) if rank == *prev => {
                equally_good += 1;
            }
            _ => {}
        }
    };

    // Pass 1: full-text coverage within bounded half-line limits.
    for i in 1..n {
        if !line_fits_chosen_bounds(lang, on_rule, &prepared_all[..i])
            || !line_fits_chosen_bounds(lang, off_rule, &prepared_all[i..])
        {
            continue;
        }
        work_units += 1;
        if work_units > MAX_AUTO_DIVISION_STATES {
            budget_exhausted = true;
            break;
        }
        consider_pass1(vec![words[..i].to_vec(), words[i..].to_vec()]);
    }
    if !budget_exhausted && n >= 4 {
        'outer: for i in 1..(n - 1) {
            if !line_fits_chosen_bounds(lang, on_rule, &prepared_all[..i]) {
                continue;
            }
            for j in (i + 1)..n {
                if n - j < 2
                    || !line_fits_chosen_bounds(lang, off_rule, &prepared_all[i..j])
                    || !line_fits_chosen_bounds(lang, on_rule, &prepared_all[j..])
                    || !has_internal_alliteration(&prepared_all[j..])
                {
                    continue;
                }
                work_units += 1;
                if work_units > MAX_AUTO_DIVISION_STATES {
                    budget_exhausted = true;
                    break 'outer;
                }
                consider_pass1(vec![
                    words[..i].to_vec(),
                    words[i..j].to_vec(),
                    words[j..].to_vec(),
                ]);
            }
        }
    }

    if budget_exhausted {
        return (Vec::new(), Vec::new(), Verdict::CannotTell, true, 1, true);
    }

    if let Some(ref rank) = best_rank
        && rank.miss_count == 0
        && let Some((analyses, assumptions, verdict, fragment)) = best_result
    {
        return (
            analyses,
            assumptions,
            verdict,
            fragment,
            equally_good.max(1),
            false,
        );
    }

    // Pass 2: partial-span search for texts longer than one long line (or with unmatched edges).
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    struct PartialRank {
        promoted_count: usize,
        negative_matched_staves: isize,
        negative_covered_words: isize,
        start_index: usize,
    }

    let mut best_partial_rank: Option<PartialRank> = None;
    let mut best_partial: Option<(
        usize,
        usize,
        Vec<LineAnalysis>,
        Vec<Assumption>,
        Verdict,
        bool,
    )> = None;
    let mut partial_ties = 0usize;

    let mut record_partial = |start: usize,
                              end: usize,
                              analyses: Vec<LineAnalysis>,
                              assumptions: Vec<Assumption>,
                              verdict: Verdict,
                              fragment: bool| {
        let promoted_count = analyses
            .iter()
            .flat_map(|l| l.staves.iter())
            .filter(|s| s.promoted)
            .count();
        let matched_staves: usize = analyses.iter().map(|l| l.staves.len()).sum();
        let covered_words = end - start;
        let p_rank = PartialRank {
            promoted_count,
            negative_matched_staves: -(matched_staves as isize),
            negative_covered_words: -(covered_words as isize),
            start_index: start,
        };
        match &best_partial_rank {
            None => {
                best_partial_rank = Some(p_rank);
                best_partial = Some((start, end, analyses, assumptions, verdict, fragment));
                partial_ties = 1;
            }
            Some(prev) if p_rank < *prev => {
                best_partial_rank = Some(p_rank);
                best_partial = Some((start, end, analyses, assumptions, verdict, fragment));
                partial_ties = 1;
            }
            Some(prev) if p_rank == *prev => {
                partial_ties += 1;
            }
            _ => {}
        }
    };

    'span: for start in 0..n {
        for mid in (start + 1)..n {
            let on_slice = &prepared_all[start..mid];
            let on_nat = on_slice.iter().filter(|w| w.base_stressed().0).count();
            let (_, on_res, _) =
                count_line_positions(lang, on_slice, on_rule.allow_resolution_in_final_lift);
            if on_nat > max_stress_on || on_res > max_pos_on {
                break;
            }
            if !line_fits_chosen_bounds(lang, on_rule, on_slice) {
                continue;
            }
            for end in (mid + 1)..=n {
                let off_slice = &prepared_all[mid..end];
                let off_nat = off_slice.iter().filter(|w| w.base_stressed().0).count();
                let (_, off_res, _) =
                    count_line_positions(lang, off_slice, off_rule.allow_resolution_in_final_lift);
                if off_nat > max_stress_off || off_res > max_pos_off {
                    break;
                }
                if !line_fits_chosen_bounds(lang, off_rule, off_slice) {
                    continue;
                }
                if start == 0 && end == n {
                    continue;
                }
                work_units += 1;
                if work_units > MAX_AUTO_DIVISION_STATES {
                    budget_exhausted = true;
                    break 'span;
                }
                let two_lines = vec![words[start..mid].to_vec(), words[mid..end].to_vec()];
                let (analyses, assumptions, verdict, fragment) =
                    evaluate_lines(lang, metre, &two_lines, is_early_allit_only);
                let rank = rank_evaluation(&analyses, &assumptions);
                if rank.miss_count != 0 {
                    continue;
                }
                record_partial(start, end, analyses, assumptions, verdict, fragment);

                // Optionally extend with a self-alliterating full line.
                if end + 2 <= n {
                    for k in (end + 2)..=n {
                        let full_slice = &prepared_all[end..k];
                        let full_nat = full_slice.iter().filter(|w| w.base_stressed().0).count();
                        let (_, full_res, _) = count_line_positions(
                            lang,
                            full_slice,
                            on_rule.allow_resolution_in_final_lift,
                        );
                        if full_nat > max_stress_on || full_res > max_pos_on {
                            break;
                        }
                        if !line_fits_chosen_bounds(lang, on_rule, full_slice)
                            || !has_internal_alliteration(full_slice)
                        {
                            continue;
                        }
                        work_units += 1;
                        if work_units > MAX_AUTO_DIVISION_STATES {
                            budget_exhausted = true;
                            break 'span;
                        }
                        let three_lines = vec![
                            words[start..mid].to_vec(),
                            words[mid..end].to_vec(),
                            words[end..k].to_vec(),
                        ];
                        let (a3, ass3, v3, f3) =
                            evaluate_lines(lang, metre, &three_lines, is_early_allit_only);
                        let r3 = rank_evaluation(&a3, &ass3);
                        if r3.miss_count == 0 {
                            record_partial(start, k, a3, ass3, v3, f3);
                        }
                    }
                }
            }
        }
    }

    if let Some((start, end, analyses, mut assumptions, verdict, fragment)) = best_partial {
        if start > 0 || end < n {
            assumptions.push(Assumption {
                line_index: None,
                code: "unmatched_text".to_owned(),
                detail: format_unmatched_detail(&words[..start], &words[end..]),
            });
        }
        return (
            analyses,
            assumptions,
            verdict,
            fragment,
            partial_ties.max(1),
            false,
        );
    }

    if budget_exhausted {
        return (Vec::new(), Vec::new(), Verdict::CannotTell, true, 1, true);
    }

    if let Some((analyses, assumptions, verdict, fragment)) = best_result {
        return (
            analyses,
            assumptions,
            verdict,
            fragment,
            equally_good.max(1),
            false,
        );
    }

    // Bounded fallback when neither Pass 1 nor Pass 2 produced a valid division (never Fits).
    let (analyses, mut assumptions, verdict, fragment) =
        evaluate_lines(lang, metre, &[words.to_vec()], is_early_allit_only);
    let fallback_verdict = if verdict == Verdict::Fits || verdict == Verdict::Close {
        Verdict::DoesNotFit
    } else {
        verdict
    };
    if n > 1 && !assumptions.iter().any(|a| a.code == "unmatched_text") {
        assumptions.push(Assumption {
            line_index: None,
            code: "no_valid_division".to_owned(),
            detail: "Could not divide the text into half-lines within the metre limits.".to_owned(),
        });
    }
    (analyses, assumptions, fallback_verdict, fragment, 1, false)
}

#[allow(clippy::too_many_arguments)]
fn search_divisions(
    lang: &CompiledLanguageRules,
    metre: &MetreRulesFile,
    prepared_all: &[PreparedWord],
    word_sylls: &[usize],
    suffix_sylls: &[usize],
    max_lines: usize,
    max_branch_sylls: usize,
    start: usize,
    breaks: &mut Vec<usize>,
    candidates: &mut Vec<Vec<usize>>,
    work_units: &mut usize,
    budget_exhausted: &mut bool,
) {
    *work_units += 1;
    if *work_units > MAX_AUTO_DIVISION_STATES {
        *budget_exhausted = true;
        return;
    }
    if start == prepared_all.len() {
        candidates.push(breaks.clone());
        return;
    }
    if breaks.len() >= max_lines {
        return;
    }
    let remaining_lines = max_lines - breaks.len();
    if suffix_sylls[start] > remaining_lines.saturating_mul(max_branch_sylls) {
        return;
    }

    let rule_idx = breaks.len() % metre.lines.len();
    let rule = &metre.lines[rule_idx];
    let min_pos = usize::from(rule.min_positions);
    let max_pos = rule.max_positions.map_or(7usize, usize::from);

    let mut raw_acc = 0usize;
    for (end_minus_1, &w_sylls) in word_sylls.iter().enumerate().skip(start) {
        let end = end_minus_1 + 1;
        raw_acc += w_sylls;
        if raw_acc > max_pos + 2 {
            break;
        }
        if raw_acc + 1 >= min_pos && line_fits_chosen_bounds(lang, rule, &prepared_all[start..end])
        {
            breaks.push(end);
            search_divisions(
                lang,
                metre,
                prepared_all,
                word_sylls,
                suffix_sylls,
                max_lines,
                max_branch_sylls,
                end,
                breaks,
                candidates,
                work_units,
                budget_exhausted,
            );
            breaks.pop();
            if *budget_exhausted {
                return;
            }
        }
    }
}

fn rank_evaluation(analyses: &[LineAnalysis], assumptions: &[Assumption]) -> DivisionRank {
    let mut miss_count = 0usize;
    let mut close_count = 0usize;
    let mut unknown_count = 0usize;
    let mut stave_miss_count = 0usize;
    let mut rhyme_miss_count = 0usize;
    let mut cadence_miss_count = 0usize;
    let mut position_miss_count = 0usize;

    let mut matched_staves = 0usize;
    for line in analyses {
        matched_staves += line.staves.len();
        for r in &line.rules {
            match r.status {
                RuleStatus::Miss => {
                    miss_count += 1;
                    match r.rule.as_str() {
                        "alliteration" => stave_miss_count += 1,
                        "rhyme" => rhyme_miss_count += 1,
                        "cadence" => cadence_miss_count += 1,
                        "positions" => position_miss_count += 1,
                        _ => {}
                    }
                }
                RuleStatus::Unknown => {
                    if r.reason_code != "rhythm_not_judged" {
                        unknown_count += 1;
                    }
                }
                RuleStatus::Pass => {
                    if r.reason_code == "missing_odd_line_rhyme" {
                        close_count += 1;
                    }
                }
            }
        }
    }

    for a in assumptions {
        if matches!(
            a.code.as_str(),
            "galdralag_extra_full_line_missing" | "stanza_rhythm_mismatch"
        ) {
            miss_count += 1;
        }
    }

    DivisionRank {
        miss_count,
        close_count,
        unknown_count,
        stave_miss_count,
        rhyme_miss_count,
        cadence_miss_count,
        position_miss_count,
        negative_matched_staves: -(matched_staves as isize),
        assumptions_count: assumptions.len(),
    }
}

fn evaluate_lines(
    lang: &CompiledLanguageRules,
    metre: &MetreRulesFile,
    raw_lines: &[Vec<VerseWord>],
    is_early_allit_only: bool,
) -> (Vec<LineAnalysis>, Vec<Assumption>, Verdict, bool) {
    let prepared: Vec<Vec<PreparedWord>> =
        raw_lines.iter().map(|l| prepare_line(lang, l)).collect();
    let slices: Vec<&[PreparedWord]> = prepared.iter().map(Vec::as_slice).collect();
    evaluate_prepared_lines(lang, metre, &slices, is_early_allit_only)
}

fn evaluate_prepared_lines(
    lang: &CompiledLanguageRules,
    metre: &MetreRulesFile,
    prepared: &[&[PreparedWord]],
    is_early_allit_only: bool,
) -> (Vec<LineAnalysis>, Vec<Assumption>, Verdict, bool) {
    let mut assumptions = Vec::new();
    let mut analyses = Vec::with_capacity(prepared.len());

    let fragment = prepared.len() < usize::from(metre.stanza_lines);
    if fragment {
        assumptions.push(Assumption {
            line_index: None,
            code: "incomplete_stanza".to_owned(),
            detail: format!(
                "Input has {} line(s); a complete {} stanza normally has {} line(s).",
                prepared.len(),
                metre.name,
                metre.stanza_lines
            ),
        });
    }

    // Assign roles to lines (supporting galdralag extra full lines).
    let roles = assign_line_roles(metre, prepared.len());
    let mut hard_miss_count = 0usize;
    let mut near_position_miss_count = 0usize;
    let mut has_any_unknown_only = true;
    let mut has_odd_close_rhyme = false;

    let mut line_idx = 0usize;
    while line_idx < prepared.len() {
        let (rule_idx, role) = roles[line_idx];
        let rule = &metre.lines[rule_idx];

        // If this is an on_verse followed by an off_verse, check the pair together for alliteration.
        if role == LineRole::OnVerse
            && line_idx + 1 < prepared.len()
            && roles[line_idx + 1].1 == LineRole::OffVerse
        {
            let off_rule = &metre.lines[roles[line_idx + 1].0];
            let (mut on_a, mut off_a, mut pair_assumptions) = evaluate_pair(
                lang,
                line_idx,
                rule,
                off_rule,
                prepared[line_idx],
                prepared[line_idx + 1],
                is_early_allit_only,
            );
            assumptions.append(&mut pair_assumptions);

            // Check internal rhyme, positions, cadence on each half separately.
            check_line_rhythm_rhyme_cadence(
                lang,
                line_idx,
                rule,
                prepared[line_idx],
                is_early_allit_only,
                &mut on_a,
                &mut assumptions,
                &mut has_odd_close_rhyme,
            );
            check_line_rhythm_rhyme_cadence(
                lang,
                line_idx + 1,
                off_rule,
                prepared[line_idx + 1],
                is_early_allit_only,
                &mut off_a,
                &mut assumptions,
                &mut has_odd_close_rhyme,
            );

            for a in [&on_a, &off_a] {
                for r in &a.rules {
                    match r.status {
                        RuleStatus::Pass => has_any_unknown_only = false,
                        RuleStatus::Miss => {
                            has_any_unknown_only = false;
                            if r.reason_code == "position_count_near" {
                                near_position_miss_count += 1;
                            } else {
                                hard_miss_count += 1;
                            }
                        }
                        RuleStatus::Unknown => {}
                    }
                }
            }
            analyses.push(on_a);
            analyses.push(off_a);
            line_idx += 2;
        } else {
            // Standalone full line OR unpaired on_verse/off_verse (fragment or Kjølevik extension).
            let effective_role = if metre.id == "germanic_long_line" && line_idx >= 2 {
                LineRole::FullLine
            } else {
                role
            };
            let single_a = evaluate_single_line(
                lang,
                line_idx,
                effective_role,
                rule,
                prepared[line_idx],
                is_early_allit_only,
                &mut assumptions,
                &mut has_odd_close_rhyme,
            );
            for r in &single_a.rules {
                match r.status {
                    RuleStatus::Pass => has_any_unknown_only = false,
                    RuleStatus::Miss => {
                        has_any_unknown_only = false;
                        if r.reason_code == "position_count_near" {
                            near_position_miss_count += 1;
                        } else {
                            hard_miss_count += 1;
                        }
                    }
                    RuleStatus::Unknown => {}
                }
            }
            analyses.push(single_a);
            line_idx += 1;
        }
    }

    // Check stanza-level rule for galdralag: must contain at least one extra full line beyond ljodahattr.
    if metre.allow_extra_full_lines {
        let full_line_count = analyses
            .iter()
            .filter(|a| a.role == LineRole::FullLine)
            .count();
        if full_line_count < 3 {
            hard_miss_count += 1;
            assumptions.push(Assumption {
                line_index: None,
                code: "galdralag_extra_full_line_missing".to_owned(),
                detail:
                    "Galdralag requires at least one extra full line beyond standard ljóðaháttr."
                        .to_owned(),
            });
        }
    }

    // Check stanza-level rhythm predominance independently of whether other metres are checked.
    // Use the minimum resolved position count per line (with resolution enabled) so both
    // fornyrðislag and málaháttr measure the stanza on the exact same scale.
    if !is_early_allit_only
        && let Some(stanza_rule) = metre.stanza_rhythm
        && !analyses.is_empty()
    {
        let resolved_counts: Vec<usize> = prepared
            .iter()
            .map(|pw| count_line_positions(lang, pw, true).1)
            .collect();
        let four_or_fewer = resolved_counts.iter().filter(|&&p| p <= 4).count();
        let five_or_more = resolved_counts.iter().filter(|&&p| p >= 5).count();
        let total = four_or_fewer + five_or_more;
        if total >= 2 && four_or_fewer == five_or_more {
            assumptions.push(Assumption {
                line_index: None,
                code: "stanza_ambiguous_fornyrdislag_malahattr".to_owned(),
                detail: format!(
                    "Stanza is evenly balanced ({four_or_fewer} four-or-fewer-position, {five_or_more} five-plus-position half-lines); both fornyrðislag and málaháttr can fit."
                ),
            });
        } else if total > 0 {
            match stanza_rule {
                StanzaRhythmRule::PredominantlyFour => {
                    if four_or_fewer * 2 < total {
                        hard_miss_count += 1;
                        assumptions.push(Assumption {
                            line_index: None,
                            code: "stanza_rhythm_mismatch".to_owned(),
                            detail: format!(
                                "Only {four_or_fewer}/{total} half-lines have 4 or fewer resolved positions; fornyrðislag expects predominantly four-position half-lines."
                            ),
                        });
                    }
                }
                StanzaRhythmRule::PredominantlyFivePlus => {
                    if five_or_more * 2 < total {
                        hard_miss_count += 1;
                        assumptions.push(Assumption {
                            line_index: None,
                            code: "stanza_rhythm_mismatch".to_owned(),
                            detail: format!(
                                "Only {five_or_more}/{total} half-lines have 5 or more resolved positions; málaháttr expects predominantly five-plus-position half-lines."
                            ),
                        });
                    }
                }
            }
        }
    }

    // Handle missing odd-line rhyme (dróttkvætt) and single near-miss line count as Close.
    let verdict = if has_any_unknown_only {
        Verdict::CannotTell
    } else if hard_miss_count > 0 || near_position_miss_count >= 2 {
        Verdict::DoesNotFit
    } else if (near_position_miss_count == 1 && prepared.len() >= 2) || has_odd_close_rhyme {
        Verdict::Close
    } else {
        Verdict::Fits
    };

    (analyses, assumptions, verdict, fragment)
}

fn assign_line_roles(metre: &MetreRulesFile, count: usize) -> Vec<(usize, LineRole)> {
    let mut out = Vec::with_capacity(count);
    let pat = &metre.lines;
    if pat.is_empty() {
        return out;
    }
    if metre.allow_extra_full_lines && pat.len() == 3 {
        // ljodahattr + extra full line(s): e.g. 7 lines = on, off, full, on, off, full, full.
        let base_stanza_end = count.min(3);
        for (i, line_rule) in pat.iter().take(base_stanza_end).enumerate() {
            out.push((i, line_rule.role));
        }
        if count > 3 {
            // Second half starts at index 3: on, off, then all remaining are full lines.
            if count > 3 {
                out.push((0, pat[0].role));
            }
            if count > 4 {
                out.push((1, pat[1].role));
            }
            for _ in 5..count {
                out.push((2, LineRole::FullLine));
            }
        }
        return out;
    }
    for i in 0..count {
        let idx = i % pat.len();
        out.push((idx, pat[idx].role));
    }
    out
}

struct PairStaveMatch {
    head: Stave,
    on_matches: Vec<(usize, bool)>,
    off_match: (usize, bool),
}

fn evaluate_pair(
    lang: &CompiledLanguageRules,
    on_index: usize,
    on_rule: &MetreLineRule,
    off_rule: &MetreLineRule,
    on_words: &[PreparedWord],
    off_words: &[PreparedWord],
    is_early_allit_only: bool,
) -> (LineAnalysis, LineAnalysis, Vec<Assumption>) {
    let mut assumptions = Vec::new();
    let on_stress = default_stressed_indices(on_words, on_index, &mut assumptions);
    let off_stress = default_stressed_indices(off_words, on_index + 1, &mut assumptions);

    // Collect candidate staves from stressed words first, then promotable unstressed words if needed.
    let try_find = |allow_promoted: bool| -> Option<PairStaveMatch> {
        // Candidate off-verse head stave positions:
        // If head_stave_first_stress is required, prefer the first stressed word of the off-verse.
        let mut off_cands: Vec<(usize, bool)> = Vec::new();
        if let Some(&first_s) = off_stress.first()
            && off_words.get(first_s).is_some_and(|w| w.stave.is_some())
        {
            off_cands.push((first_s, false));
        }
        if allow_promoted {
            // Check promotable words before the first stressed word (e.g. `sú` in Atlamál 1, `hann` in Háttatal 1).
            // Never promote a pronoun or particle to form a half-line with no naturally stressed word.
            if !off_stress.is_empty() {
                let limit = off_stress[0];
                for (idx, w) in off_words.iter().enumerate().take(limit) {
                    if w.is_promotable() && w.stave.is_some() {
                        off_cands.push((idx, true));
                    }
                }
            }
            if !off_rule.head_stave_first_stress {
                for &idx in off_stress.iter().skip(1) {
                    if off_words.get(idx).is_some_and(|w| w.stave.is_some()) {
                        off_cands.push((idx, false));
                    }
                }
            }
        } else if !off_rule.head_stave_first_stress {
            for &idx in off_stress.iter().skip(1) {
                if off_words.get(idx).is_some_and(|w| w.stave.is_some()) {
                    off_cands.push((idx, false));
                }
            }
        }

        // A finite verb may stand before the noun that carries the head stave.
        if off_rule.head_stave_first_stress
            && !lang.yielding_verb_source.is_empty()
            && let Some(&first) = off_stress.first()
            && off_words[first].is_verb()
            && let Some(&second) = off_stress.get(1)
            && !off_words[second].is_verb()
            && off_words[second].stave.is_some()
        {
            off_cands.push((second, false));
        }

        for &(off_idx, off_prom) in &off_cands {
            let Some(head_stave) = off_words[off_idx].stave.as_ref() else {
                continue;
            };
            let mut on_matches: Vec<(usize, bool)> = Vec::new();
            for &on_idx in &on_stress {
                if let Some(s) = on_words[on_idx].stave.as_ref()
                    && staves_alliterate(head_stave, s)
                {
                    on_matches.push((on_idx, false));
                }
            }
            if allow_promoted
                && !on_stress.is_empty()
                && on_matches.len() < usize::from(on_rule.min_staves)
            {
                for (on_idx, w) in on_words.iter().enumerate() {
                    if !on_stress.contains(&on_idx)
                        && w.is_promotable()
                        && let Some(s) = w.stave.as_ref()
                        && staves_alliterate(head_stave, s)
                    {
                        on_matches.push((on_idx, true));
                    }
                }
            }
            if on_matches.len() >= usize::from(on_rule.min_staves) {
                return Some(PairStaveMatch {
                    head: head_stave.clone(),
                    on_matches,
                    off_match: (off_idx, off_prom),
                });
            }
        }
        None
    };

    let best_match = try_find(false).or_else(|| try_find(true));

    let mut on_staves = Vec::new();
    let mut off_staves = Vec::new();

    if let Some(PairStaveMatch {
        head,
        on_matches,
        off_match: (off_idx, off_prom),
    }) = best_match
    {
        let head_label = format_stave(&head);
        let head_stave_label = Some(head_label.clone());
        let mut on_final_stress = on_stress.clone();
        let mut off_final_stress = off_stress.clone();

        for (w_idx, promoted) in &on_matches {
            if *promoted {
                on_final_stress.push(*w_idx);
                on_final_stress.sort_unstable();
                assumptions.push(Assumption {
                    line_index: Some(on_index),
                    code: "pronoun_or_particle_carries_stave".to_owned(),
                    detail: format!(
                        "Normally unstressed word '{}' carries a stave on line {}.",
                        on_words[*w_idx].text,
                        on_index + 1
                    ),
                });
            }
            if on_words[*w_idx].is_verb() {
                assumptions.push(Assumption {
                    line_index: Some(on_index),
                    code: "verb_carries_stave".to_owned(),
                    detail: format!(
                        "Verb '{}' carries a stave on line {}.",
                        on_words[*w_idx].text,
                        on_index + 1
                    ),
                });
            }
            let st = on_words[*w_idx]
                .stave
                .as_ref()
                .map(format_stave)
                .unwrap_or_default();
            on_staves.push(StaveOccurrence {
                word_index: *w_idx,
                word: on_words[*w_idx].text.clone(),
                stave: st,
                is_head_stave: false,
                promoted: *promoted,
            });
        }

        if off_prom {
            off_final_stress.push(off_idx);
            off_final_stress.sort_unstable();
            assumptions.push(Assumption {
                line_index: Some(on_index + 1),
                code: "pronoun_or_particle_carries_stave".to_owned(),
                detail: format!(
                    "Normally unstressed word '{}' carries the head stave on line {}.",
                    off_words[off_idx].text,
                    on_index + 2
                ),
            });
        }
        if off_words[off_idx].is_verb() {
            assumptions.push(Assumption {
                line_index: Some(on_index + 1),
                code: "verb_carries_stave".to_owned(),
                detail: format!(
                    "Verb '{}' carries the head stave on line {}.",
                    off_words[off_idx].text,
                    on_index + 2
                ),
            });
        }
        off_staves.push(StaveOccurrence {
            word_index: off_idx,
            word: off_words[off_idx].text.clone(),
            stave: head_label.clone(),
            is_head_stave: true,
            promoted: off_prom,
        });

        if off_rule.head_stave_first_stress
            && !off_prom
            && let Some(&first) = off_stress.first()
            && first != off_idx
        {
            assumptions.push(Assumption {
                line_index: Some(on_index + 1),
                code: "verb_before_head_stave".to_owned(),
                detail: format!(
                    "Verb '{}' stands before the head stave on line {} ({}).",
                    off_words[first].text,
                    on_index + 2,
                    lang.yielding_verb_source
                ),
            });
        }

        let on_allit_rule = RuleOutcome {
            rule: "alliteration".to_owned(),
            status: RuleStatus::Pass,
            reason_code: "staves_match".to_owned(),
            detail: format!(
                "{} stave(s) match head stave '{head_label}'.",
                on_matches.len()
            ),
            source: on_rule.stave_source.clone(),
        };
        let off_allit_rule = RuleOutcome {
            rule: "alliteration".to_owned(),
            status: RuleStatus::Pass,
            reason_code: "head_stave_matched".to_owned(),
            detail: format!(
                "Head stave '{head_label}' on '{}' matches the preceding line.",
                off_words[off_idx].text
            ),
            source: off_rule.stave_source.clone(),
        };

        let (on_raw, on_res, on_merged) =
            count_line_positions(lang, on_words, on_rule.allow_resolution_in_final_lift);
        let (off_raw, off_res, off_merged) =
            count_line_positions(lang, off_words, off_rule.allow_resolution_in_final_lift);
        record_merges(on_index, on_merged, &mut assumptions);
        record_merges(on_index + 1, off_merged, &mut assumptions);

        return (
            LineAnalysis {
                index: on_index,
                role: LineRole::OnVerse,
                words: on_words.iter().map(|w| w.text.clone()).collect(),
                raw_syllables: on_raw,
                resolved_syllables: on_res,
                stressed_words: on_final_stress,
                staves: on_staves,
                head_stave: None,
                rhymes: Vec::new(),
                rules: vec![on_allit_rule],
            },
            LineAnalysis {
                index: on_index + 1,
                role: LineRole::OffVerse,
                words: off_words.iter().map(|w| w.text.clone()).collect(),
                raw_syllables: off_raw,
                resolved_syllables: off_res,
                stressed_words: off_final_stress,
                staves: off_staves,
                head_stave: head_stave_label,
                rhymes: Vec::new(),
                rules: vec![off_allit_rule],
            },
            assumptions,
        );
    }

    // No valid alliteration match found.
    let expected_head = off_stress
        .first()
        .and_then(|&i| off_words[i].stave.as_ref())
        .map(format_stave)
        .unwrap_or_else(|| "none".to_owned());
    let detail_on = if on_rule.min_staves >= 2 {
        format!(
            "Needs {} staves matching head stave '{expected_head}'.",
            on_rule.min_staves
        )
    } else {
        format!("No stave matches head stave '{expected_head}'.")
    };
    let on_allit_rule = RuleOutcome {
        rule: "alliteration".to_owned(),
        status: RuleStatus::Miss,
        reason_code: "missing_matching_stave".to_owned(),
        detail: detail_on,
        source: on_rule.stave_source.clone(),
    };
    let off_allit_rule = RuleOutcome {
        rule: "alliteration".to_owned(),
        status: RuleStatus::Miss,
        reason_code: "head_stave_unmatched".to_owned(),
        detail: format!("Head stave '{expected_head}' is not matched in the preceding line."),
        source: off_rule.stave_source.clone(),
    };

    let (on_raw, on_res, on_merged) =
        count_line_positions(lang, on_words, on_rule.allow_resolution_in_final_lift);
    let (off_raw, off_res, off_merged) =
        count_line_positions(lang, off_words, off_rule.allow_resolution_in_final_lift);
    record_merges(on_index, on_merged, &mut assumptions);
    record_merges(on_index + 1, off_merged, &mut assumptions);
    let _ = is_early_allit_only;

    (
        LineAnalysis {
            index: on_index,
            role: LineRole::OnVerse,
            words: on_words.iter().map(|w| w.text.clone()).collect(),
            raw_syllables: on_raw,
            resolved_syllables: on_res,
            stressed_words: on_stress,
            staves: on_staves,
            head_stave: None,
            rhymes: Vec::new(),
            rules: vec![on_allit_rule],
        },
        LineAnalysis {
            index: on_index + 1,
            role: LineRole::OffVerse,
            words: off_words.iter().map(|w| w.text.clone()).collect(),
            raw_syllables: off_raw,
            resolved_syllables: off_res,
            stressed_words: off_stress,
            staves: off_staves,
            head_stave: Some(expected_head),
            rhymes: Vec::new(),
            rules: vec![off_allit_rule],
        },
        assumptions,
    )
}

#[allow(clippy::too_many_arguments)]
fn evaluate_single_line(
    lang: &CompiledLanguageRules,
    line_index: usize,
    role: LineRole,
    rule: &MetreLineRule,
    words: &[PreparedWord],
    is_early_allit_only: bool,
    assumptions: &mut Vec<Assumption>,
    has_odd_close_rhyme: &mut bool,
) -> LineAnalysis {
    let stress = default_stressed_indices(words, line_index, assumptions);
    let mut staves = Vec::new();
    let mut rules = Vec::new();

    if role == LineRole::FullLine {
        // Must self-alliterate within itself on at least 2 words. Try stressed words first,
        // then allow promoting a normally unstressed pronoun/particle with an explicit assumption
        // (Sievers 1893, §§27-28, pp. 45-46; e.g. Kjølevik `magu minino`).
        let mut found: Option<Vec<(usize, String, bool)>> = None;
        for allow_promoted in [false, true] {
            if allow_promoted && stress.is_empty() {
                continue;
            }
            let candidates: Vec<(usize, bool)> = (0..words.len())
                .filter_map(|wi| {
                    if stress.contains(&wi) {
                        Some((wi, false))
                    } else if allow_promoted && words[wi].is_promotable() {
                        Some((wi, true))
                    } else {
                        None
                    }
                })
                .collect();
            for (i, &(wi, pi)) in candidates.iter().enumerate() {
                let Some(si) = words[wi].stave.as_ref() else {
                    continue;
                };
                let mut group = vec![(wi, format_stave(si), pi)];
                for &(wj, pj) in candidates.iter().skip(i + 1) {
                    if let Some(sj) = words[wj].stave.as_ref()
                        && staves_alliterate(si, sj)
                    {
                        group.push((wj, format_stave(sj), pj));
                    }
                }
                if group.len() >= 2 {
                    found = Some(group);
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if let Some(group) = found {
            for (wi, st, promoted) in group {
                if promoted {
                    assumptions.push(Assumption {
                        line_index: Some(line_index),
                        code: "pronoun_or_particle_carries_stave".to_owned(),
                        detail: format!(
                            "Normally unstressed word '{}' carries a stave on line {}.",
                            words[wi].text,
                            line_index + 1
                        ),
                    });
                }
                staves.push(StaveOccurrence {
                    word_index: wi,
                    word: words[wi].text.clone(),
                    stave: st,
                    is_head_stave: false,
                    promoted,
                });
            }
            rules.push(RuleOutcome {
                rule: "alliteration".to_owned(),
                status: RuleStatus::Pass,
                reason_code: "full_line_alliterates".to_owned(),
                detail: format!("{} words alliterate within the full line.", staves.len()),
                source: rule.stave_source.clone(),
            });
        } else {
            rules.push(RuleOutcome {
                rule: "alliteration".to_owned(),
                status: RuleStatus::Miss,
                reason_code: "full_line_missing_alliteration".to_owned(),
                detail: "Full line requires at least two alliterating stressed words.".to_owned(),
                source: rule.stave_source.clone(),
            });
        }
    } else {
        rules.push(RuleOutcome {
            rule: "alliteration".to_owned(),
            status: RuleStatus::Unknown,
            reason_code: "unpaired_half_line".to_owned(),
            detail: "No paired line was provided to verify cross-line alliteration.".to_owned(),
            source: rule.stave_source.clone(),
        });
    }

    let (raw, res, merged) = count_line_positions(lang, words, rule.allow_resolution_in_final_lift);
    record_merges(line_index, merged, assumptions);

    let mut analysis = LineAnalysis {
        index: line_index,
        role,
        words: words.iter().map(|w| w.text.clone()).collect(),
        raw_syllables: raw,
        resolved_syllables: res,
        stressed_words: stress,
        staves,
        head_stave: None,
        rhymes: Vec::new(),
        rules,
    };

    check_line_rhythm_rhyme_cadence(
        lang,
        line_index,
        rule,
        words,
        is_early_allit_only,
        &mut analysis,
        assumptions,
        has_odd_close_rhyme,
    );
    analysis
}

#[allow(clippy::too_many_arguments)]
fn check_line_rhythm_rhyme_cadence(
    lang: &CompiledLanguageRules,
    line_index: usize,
    rule: &MetreLineRule,
    words: &[PreparedWord],
    is_early_allit_only: bool,
    analysis: &mut LineAnalysis,
    assumptions: &mut Vec<Assumption>,
    has_odd_close_rhyme: &mut bool,
) {
    if is_early_allit_only {
        analysis.rules.push(RuleOutcome {
            rule: "positions".to_owned(),
            status: RuleStatus::Unknown,
            reason_code: "rhythm_not_judged".to_owned(),
            detail: "Rhythm and syllable weight are not judged for early runic and Proto-Germanic texts.".to_owned(),
            source: rule.rhythm_source.clone(),
        });
        return;
    }

    // 1. Position count check: resolution is optional per resolvable pair, so any count
    // in min_resolved..=raw is achievable. Prefer the canonical target (4 for
    // predominantly-four metres) when achievable; otherwise pick closest to raw inside range.
    let min_p = usize::from(rule.min_positions);
    let max_p = rule.max_positions.map(usize::from);
    let raw = analysis.raw_syllables;
    let min_res = analysis.resolved_syllables;
    let overlap_start = min_res.max(min_p);
    let overlap_end = max_p.map_or(raw, |mx| raw.min(mx));
    let range_label = match max_p {
        Some(mx) => format!("{min_p}-{mx}"),
        None => format!("{min_p}+"),
    };
    let fits_exact = overlap_start <= overlap_end;
    if fits_exact {
        let chosen = if max_p == Some(5) && overlap_start <= 4 && 4 <= overlap_end {
            4
        } else {
            overlap_end
        };
        analysis.resolved_syllables = chosen;
        analysis.rules.push(RuleOutcome {
            rule: "positions".to_owned(),
            status: RuleStatus::Pass,
            reason_code: "positions_in_range".to_owned(),
            detail: if raw != chosen {
                format!("{raw} raw syllables ({chosen} after resolution/merging), expected {range_label}.")
            } else {
                format!("{raw} syllables, expected {range_label}.")
            },
            source: rule.rhythm_source.clone(),
        });
    } else {
        let is_near = raw + 1 == min_p || max_p.is_some_and(|mx| min_res == mx + 1);
        analysis.rules.push(RuleOutcome {
            rule: "positions".to_owned(),
            status: RuleStatus::Miss,
            reason_code: if is_near {
                "position_count_near".to_owned()
            } else {
                "positions_out_of_range".to_owned()
            },
            detail: format!(
                "{raw} raw syllables ({min_res} after resolution/merging), expected {range_label}."
            ),
            source: rule.rhythm_source.clone(),
        });
    }

    // 1b. Stress count check.
    // A single stressed compound or heavy trisyllabic+ word carries a secondary lift
    // (Sievers 1893, §8a, p. 20), and a normally unstressed pronoun/possessive/particle
    // may supply a second lift when the line needs it (Sievers 1893, §§27-28, pp. 45-46).
    // Check `max_stresses` against stressed word count to catch overlong half-lines.
    let stress_word_count = analysis.stressed_words.len();
    let lift_count: usize = analysis
        .stressed_words
        .iter()
        .map(|&idx| {
            let w = &words[idx];
            if w.norm.contains('-') {
                w.norm.split('-').filter(|p| !p.is_empty()).count().max(1)
            } else if w.syllables.len() >= 3 {
                2
            } else {
                1
            }
        })
        .sum();
    let promotable_count = words
        .iter()
        .enumerate()
        .filter(|(idx, w)| !analysis.stressed_words.contains(idx) && w.is_promotable())
        .count();
    let min_s = usize::from(rule.min_stresses);
    let max_s = usize::from(rule.max_stresses);
    if lift_count + promotable_count < min_s || stress_word_count > max_s {
        analysis.rules.push(RuleOutcome {
            rule: "stresses".to_owned(),
            status: RuleStatus::Miss,
            reason_code: "stresses_out_of_range".to_owned(),
            detail: format!(
                "{stress_word_count} stressed word(s) ({lift_count} lift(s)), expected {min_s}-{max_s}."
            ),
            source: rule.rhythm_source.clone(),
        });
    }

    // 2. Cadence check.
    match rule.cadence {
        CadenceRule::Any => {}
        CadenceRule::Trochaic => {
            let last = words.last();
            let prev = if words.len() >= 2 {
                Some(&words[words.len() - 2])
            } else {
                None
            };
            let trochaic_ok = match last {
                Some(w) if w.base_stressed().0 && w.syllables.len() == 2 => true,
                Some(w) if w.base_stressed().0 && w.syllables.len() >= 3 => {
                    let penult = &w.syllables[w.syllables.len() - 2];
                    penult.is_long || penult.is_stressed_syllable
                }
                Some(w) if !w.base_stressed().0 && w.syllables.len() == 1 => {
                    prev.is_some_and(|p| p.base_stressed().0 && p.syllables.len() == 1)
                }
                _ => false,
            };
            analysis.rules.push(RuleOutcome {
                rule: "cadence".to_owned(),
                status: if trochaic_ok {
                    RuleStatus::Pass
                } else {
                    RuleStatus::Miss
                },
                reason_code: if trochaic_ok {
                    "trochaic_cadence".to_owned()
                } else {
                    "missing_trochaic_cadence".to_owned()
                },
                detail: if trochaic_ok {
                    "Line ends with a stressed-unstressed cadence.".to_owned()
                } else {
                    "Line does not end with a stressed-unstressed cadence.".to_owned()
                },
                source: rule
                    .cadence_source
                    .clone()
                    .unwrap_or_else(|| rule.rhythm_source.clone()),
            });
        }
        CadenceRule::BuggeFullLine => {
            let last = words.last();
            let fails_bugge = last.is_some_and(|w| w.ends_heavy_trochee);
            analysis.rules.push(RuleOutcome {
                rule: "cadence".to_owned(),
                status: if fails_bugge {
                    RuleStatus::Miss
                } else {
                    RuleStatus::Pass
                },
                reason_code: if fails_bugge {
                    "bugge_heavy_trochee_ending".to_owned()
                } else {
                    "bugge_cadence_ok".to_owned()
                },
                detail: if fails_bugge {
                    format!(
                        "Full line ends in heavy trochee '{}' (Bugge's rule).",
                        last.map_or("", |w| w.text.as_str())
                    )
                } else {
                    "Full-line ending satisfies Bugge's rule.".to_owned()
                },
                source: rule
                    .cadence_source
                    .clone()
                    .unwrap_or_else(|| rule.rhythm_source.clone()),
            });
        }
    }

    // 3. Internal rhyme (hending) check.
    if rule.rhyme != LineRhymeRule::None {
        let rhyme_src = rule
            .rhyme_source
            .clone()
            .unwrap_or_else(|| rule.rhythm_source.clone());
        let (best_pair, eq_note) =
            find_best_line_rhyme(lang, words, rule.rhyme, rule.rhyme_second_penultimate);
        if let Some(pair) = best_pair {
            if let Some(note) = eq_note {
                assumptions.push(Assumption {
                    line_index: Some(line_index),
                    code: "rhyme_vowel_equivalence".to_owned(),
                    detail: note,
                });
            }
            let penult_ok = !rule.rhyme_second_penultimate || pair.second_is_penultimate;
            if penult_ok {
                analysis.rules.push(RuleOutcome {
                    rule: "rhyme".to_owned(),
                    status: RuleStatus::Pass,
                    reason_code: match pair.kind {
                        RhymeKind::Full => "adalhending_found".to_owned(),
                        RhymeKind::Half => "skothending_found".to_owned(),
                    },
                    detail: format!(
                        "{} rhyme '{}' : '{}'.",
                        if pair.kind == RhymeKind::Full {
                            "Full"
                        } else {
                            "Half"
                        },
                        pair.first_segment,
                        pair.second_segment
                    ),
                    source: rhyme_src,
                });
            } else {
                analysis.rules.push(RuleOutcome {
                    rule: "rhyme".to_owned(),
                    status: RuleStatus::Miss,
                    reason_code: "second_rhyme_not_penultimate".to_owned(),
                    detail: format!(
                        "Found rhyme '{}' : '{}', but the second rhyme is not on the second-to-last syllable.",
                        pair.first_segment, pair.second_segment
                    ),
                    source: rhyme_src,
                });
            }
            analysis.rhymes.push(pair);
        } else if rule.rhyme_missing_severity == MissingRhymeSeverity::Close {
            *has_odd_close_rhyme = true;
            analysis.rules.push(RuleOutcome {
                rule: "rhyme".to_owned(),
                status: RuleStatus::Pass,
                reason_code: "missing_odd_line_rhyme".to_owned(),
                detail: "No internal half rhyme found on this odd line (close, not a failure, under early skaldic usage; Frog 2023, p. 23).".to_owned(),
                source: rhyme_src,
            });
        } else {
            analysis.rules.push(RuleOutcome {
                rule: "rhyme".to_owned(),
                status: RuleStatus::Miss,
                reason_code: "missing_required_rhyme".to_owned(),
                detail: "Required full internal rhyme (aðalhending) not found.".to_owned(),
                source: rhyme_src,
            });
        }
    }
}

fn prepare_line(lang: &CompiledLanguageRules, words: &[VerseWord]) -> Vec<PreparedWord> {
    let mut out = Vec::with_capacity(words.len());
    for w in words {
        let cleaned = clean_word_text(&w.text);
        let norm = normalise_word(lang, &cleaned);
        let unstressed_group = lang.unstressed_word_map.get(&norm).cloned();
        let prefix_len = unstressed_prefix_len(lang, &norm, w.unstressed_prefix.as_deref());
        let (prefix, stem) = norm.split_at(prefix_len);
        let stave = extract_verse_stave(lang, stem);
        let is_word_stressed = if let Some(mark) = w.stress {
            mark == StressMark::Stressed
        } else if let Some(pos) = w.pos {
            matches!(
                pos,
                WordPos::Noun
                    | WordPos::ProperNoun
                    | WordPos::Adjective
                    | WordPos::Numeral
                    | WordPos::Verb
                    | WordPos::Adverb
            )
        } else {
            unstressed_group.is_none()
        };
        let stem_syllables = extract_word_syllables(lang, stem, is_word_stressed);
        let ends_heavy_trochee = stem_syllables.len() == 2 && stem_syllables[0].is_long;
        let mut syllables = extract_word_syllables(lang, prefix, false);
        let prefix_syllables = syllables.len();
        syllables.extend(stem_syllables.into_iter().map(|mut s| {
            s.syllable_in_word += prefix_syllables;
            s
        }));
        out.push(PreparedWord {
            text: w.text.clone(),
            norm,
            pos: w.pos,
            explicit_stress: w.stress,
            unstressed_group,
            stave,
            syllables,
            prefix_syllables,
            ends_heavy_trochee,
        });
    }
    out
}

/// Byte length of the unstressed prefix of a normalised word, `0` when it has none.
fn unstressed_prefix_len(lang: &CompiledLanguageRules, norm: &str, given: Option<&str>) -> usize {
    if let Some(prefix) = given {
        let has_stem = norm.strip_prefix(prefix).is_some_and(|r| !r.is_empty());
        return if has_stem { prefix.len() } else { 0 };
    }
    if let Some(prefix) = lang.verse_prefix_words.get(norm) {
        return prefix.len();
    }
    lang.verse_prefixes_desc
        .iter()
        .find(|p| {
            norm.strip_prefix(p.as_str())
                .is_some_and(|rest| starts_stressed_syllable(lang, rest))
        })
        .map_or(0, String::len)
}

/// Whether `rest` can be a word stem of its own: a consonant, then a vowel or a consonant that can
/// follow it at the start of a syllable. This keeps Old English `geong` and `geldan` whole.
fn starts_stressed_syllable(lang: &CompiledLanguageRules, rest: &str) -> bool {
    let base: Vec<char> = strip_diacritics(rest).chars().collect();
    let (Some(&first), Some(&second)) = (base.first(), base.get(1)) else {
        return false;
    };
    if !first.is_alphabetic() || is_vowel_base(lang, first) || first == second {
        return false;
    }
    if !base.iter().any(|&c| is_vowel_base(lang, c)) || base.len() < 3 {
        return false;
    }
    is_vowel_base(lang, second)
        || match first {
            's' => matches!(second, 'c' | 'l' | 'm' | 'n' | 'p' | 't' | 'w'),
            'w' => matches!(second, 'l' | 'r'),
            'l' | 'm' | 'n' | 'r' => false,
            _ => matches!(second, 'l' | 'n' | 'r' | 'w'),
        }
}

fn default_stressed_indices(
    words: &[PreparedWord],
    line_index: usize,
    assumptions: &mut Vec<Assumption>,
) -> Vec<usize> {
    let mut stressed = Vec::new();
    for (idx, w) in words.iter().enumerate() {
        let (is_stressed, was_assumed) = w.base_stressed();
        if is_stressed {
            stressed.push(idx);
            if was_assumed {
                assumptions.push(Assumption {
                    line_index: Some(line_index),
                    code: "assumed_stressed".to_owned(),
                    detail: format!(
                        "No part of speech given for '{}'; assumed stressed.",
                        w.text
                    ),
                });
            }
        }
    }
    stressed
}

fn count_line_positions(
    lang: &CompiledLanguageRules,
    words: &[PreparedWord],
    allow_resolution_in_final_lift: bool,
) -> (usize, usize, Vec<(String, String)>) {
    let raw: usize = words.iter().map(|w| w.syllables.len()).sum();
    let mut merged_savings = 0usize;
    let mut merged_notes = Vec::new();

    let mut i = 0usize;
    while i + 1 < words.len() {
        let pair = (words[i].norm.as_str(), words[i + 1].norm.as_str());
        if let Some(merged) = lang
            .merged_words
            .iter()
            .find(|r| r.0 == pair.0 && r.1 == pair.1)
        {
            merged_savings += 1;
            merged_notes.push((
                format!("{} {}", words[i].text, words[i + 1].text),
                merged.2.clone(),
            ));
            i += 2;
            continue;
        }
        i += 1;
    }

    // Resolution: a stressed light syllable followed by an unstressed syllable inside a word
    // may resolve to fill a single metrical position (Frog 2023, p. 20; Marold 2011, p. 74).
    let mut resolved_savings = 0usize;
    for (wi, w) in words.iter().enumerate() {
        let is_last_word = wi + 1 == words.len();
        let syl_len = w.syllables.len();
        if syl_len >= 2 {
            let mut s = 0usize;
            while s + 1 < syl_len {
                let is_final_pair = is_last_word && s + 2 == syl_len;
                if is_final_pair && !allow_resolution_in_final_lift {
                    s += 1;
                    continue;
                }
                if w.syllables[s].is_stressed_syllable
                    && !w.syllables[s].is_long
                    && !w.syllables[s + 1].is_stressed_syllable
                {
                    resolved_savings += 1;
                    s += 2;
                    continue;
                }
                s += 1;
            }
        }
    }

    let resolved = raw
        .saturating_sub(merged_savings)
        .saturating_sub(resolved_savings)
        .max(1);
    (raw, resolved, merged_notes)
}

fn record_merges(
    line_index: usize,
    merged: Vec<(String, String)>,
    assumptions: &mut Vec<Assumption>,
) {
    for (from, to) in merged {
        assumptions.push(Assumption {
            line_index: Some(line_index),
            code: "merged_words".to_owned(),
            detail: format!("Treated '{from}' as merged enclitic '{to}' (1 fewer syllable)."),
        });
    }
}

fn find_best_line_rhyme(
    lang: &CompiledLanguageRules,
    words: &[PreparedWord],
    rule: LineRhymeRule,
    require_penultimate: bool,
) -> (Option<RhymePair>, Option<String>) {
    let mut all_sylls: Vec<(usize, &Syllable)> = Vec::new();
    for (wi, w) in words.iter().enumerate() {
        for s in &w.syllables {
            all_sylls.push((wi, s));
        }
    }
    if all_sylls.len() < 2 {
        return (None, None);
    }
    let penult_idx = all_sylls.len() - 2;

    let mut best: Option<(bool, bool, RhymePair, Option<String>)> = None;
    for (ai, &(wa, sa)) in all_sylls.iter().enumerate() {
        for (bi, &(wb, sb)) in all_sylls.iter().enumerate().skip(ai + 1) {
            if wa == wb {
                continue;
            }
            let Some((kind, eq_note)) = compare_verse_rhyme(lang, sa, sb) else {
                continue;
            };
            let kind_ok = match rule {
                LineRhymeRule::None => false,
                LineRhymeRule::Half => kind == RhymeKind::Half,
                LineRhymeRule::Full => kind == RhymeKind::Full,
                LineRhymeRule::HalfOrFull => true,
            };
            if !kind_ok {
                continue;
            }
            let is_penult = bi == penult_idx;
            if require_penultimate && !is_penult {
                continue;
            }
            let exact_vowel = eq_note.is_none();
            let pair = RhymePair {
                kind,
                first_word_index: wa,
                first_word: words[wa].text.clone(),
                first_syllable: sa.syllable_in_word,
                first_segment: format!("{}{}", sa.nucleus, sa.coda_raw),
                second_word_index: wb,
                second_word: words[wb].text.clone(),
                second_syllable: sb.syllable_in_word,
                second_segment: format!("{}{}", sb.nucleus, sb.coda_raw),
                second_is_penultimate: is_penult,
                used_vowel_equivalence: eq_note.is_some(),
            };
            let replace = match &best {
                None => true,
                Some((prev_penult, prev_exact, _, _)) => {
                    (is_penult, exact_vowel) > (*prev_penult, *prev_exact)
                }
            };
            if replace {
                best = Some((is_penult, exact_vowel, pair, eq_note));
            }
        }
    }

    match best {
        Some((_, _, pair, eq_note)) => (Some(pair), eq_note),
        None => (None, None),
    }
}

fn compare_verse_rhyme(
    lang: &CompiledLanguageRules,
    a: &Syllable,
    b: &Syllable,
) -> Option<(RhymeKind, Option<String>)> {
    if !codas_match(
        &a.coda_raw,
        &b.coda_raw,
        &lang.rhyme_ignored_suffix_consonants,
        &lang.rhyme_ignored_glides,
    ) {
        return None;
    }

    if a.nucleus == b.nucleus {
        return Some((RhymeKind::Full, None));
    }

    // Check early skaldic u-umlaut equivalences (e.g. a : ǫ, Sievers 1893 §60 Anm. 3, pp. 93-94).
    for (set, note, source) in &lang.rhyme_vowel_equivalences {
        if set.contains(&a.nucleus) && set.contains(&b.nucleus) {
            return Some((RhymeKind::Full, Some(format!("{note} ({source})."))));
        }
    }

    // Half rhyme requires a non-empty coda.
    if !a.coda_raw.is_empty() && !b.coda_raw.is_empty() {
        return Some((RhymeKind::Half, None));
    }
    None
}

fn codas_match(
    c1: &str,
    c2: &str,
    ignored_suffixes: &BTreeSet<String>,
    ignored_glides: &BTreeSet<String>,
) -> bool {
    let a = trim_trailing_chars(c1, ignored_glides);
    let b = trim_trailing_chars(c2, ignored_glides);
    if a == b {
        return !a.is_empty();
    }
    let ac = collapse_geminates(&a);
    let bc = collapse_geminates(&b);
    if ac == bc {
        return !ac.is_empty();
    }

    // Partial coda match: shorter coda must be non-empty prefix of longer coda, and every
    // extra trailing consonant must be an ignorable inflectional/derivational suffix or glide
    // (Sievers 1893, §60 Anm. 4, p. 94).
    let (shorter, longer) = if ac.chars().count() <= bc.chars().count() {
        (ac.as_str(), bc.as_str())
    } else {
        (bc.as_str(), ac.as_str())
    };
    if shorter.is_empty() {
        return false;
    }
    if let Some(rest) = longer.strip_prefix(shorter) {
        let mut buf = [0u8; 4];
        return rest.chars().all(|ch| {
            let s = ch.encode_utf8(&mut buf);
            ignored_suffixes.contains(s) || ignored_glides.contains(s)
        });
    }
    false
}

fn trim_trailing_chars(s: &str, drop_set: &BTreeSet<String>) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    let mut buf = [0u8; 4];
    while chars.len() > 1 {
        if let Some(&last) = chars.last()
            && drop_set.contains(last.encode_utf8(&mut buf))
        {
            chars.pop();
            continue;
        }
        break;
    }
    chars.into_iter().collect()
}

fn collapse_geminates(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev: Option<char> = None;
    for ch in s.chars() {
        if prev != Some(ch) {
            out.push(ch);
            prev = Some(ch);
        }
    }
    out
}

fn extract_verse_stave(lang: &CompiledLanguageRules, norm: &str) -> Option<Stave> {
    let cleaned: String = norm
        .split('-')
        .next()
        .unwrap_or(norm)
        .chars()
        .filter(|&c| c != '(' && c != ')')
        .collect();
    let mut stripped = strip_diacritics(&cleaned);
    let mut first_ch = stripped.chars().next()?;

    // In Old Norse, vowel-alliterating glides (such as `j`) always alliterate with vowels.
    for glide in &lang.vowel_alliterating_glides_desc {
        if let Some(after) = stripped.strip_prefix(glide.as_str())
            && let Some(next_ch) = after.chars().next()
            && is_vowel_base(lang, next_ch)
        {
            stripped = after.to_owned();
            first_ch = next_ch;
            break;
        }
    }

    if !first_ch.is_alphabetic() {
        return None;
    }
    if is_vowel_base(lang, first_ch) {
        return Some(Stave::Vowel(first_ch.to_string()));
    }
    for cluster in &lang.self_alliterating_desc {
        if stripped.starts_with(cluster.as_str()) {
            return Some(Stave::Consonant(cluster.clone()));
        }
    }
    for (cluster, mapped) in &lang.cluster_staves_desc {
        if stripped.starts_with(cluster.as_str()) {
            return Some(Stave::Consonant(mapped.clone()));
        }
    }
    Some(Stave::Consonant(first_ch.to_string()))
}

fn extract_word_syllables(
    lang: &CompiledLanguageRules,
    norm: &str,
    is_word_stressed: bool,
) -> Vec<Syllable> {
    let mut out = Vec::new();
    let mut syll_idx = 0usize;

    for part in norm.split('-').filter(|p| !p.is_empty()) {
        let letters = first_token_letters(part);
        let mut i = 0usize;
        let mut part_syll_idx = 0usize;
        while i < letters.len() {
            let base = strip_diacritics(&letters[i]);
            if base.chars().count() == 1 && is_vowel_base_str(lang, &base) {
                let mut n_end = i + 1;
                // Check diphthong on exact NFC letters (keeping diacritics).
                if let Some(diph) = match_diphthong_slice(&letters[i..], &lang.diphthongs_desc) {
                    n_end = i + diph.chars().count();
                }
                let nucleus = letters[i..n_end].concat();
                let mut c_end = n_end;
                while c_end < letters.len() {
                    let next_base = strip_diacritics(&letters[c_end]);
                    if !letters[c_end].chars().any(char::is_alphabetic)
                        || is_vowel_base_str(lang, &next_base)
                    {
                        break;
                    }
                    c_end += 1;
                }
                let coda_raw = letters[n_end..c_end].concat();
                let is_long = (n_end - i >= 2 && !lang.short_diphthongs.contains(&nucleus))
                    || lang.long_vowels.contains(&nucleus)
                    || coda_raw.chars().count() >= 2;
                out.push(Syllable {
                    syllable_in_word: syll_idx,
                    nucleus,
                    coda_raw,
                    is_long,
                    is_stressed_syllable: is_word_stressed && part_syll_idx == 0,
                });
                syll_idx += 1;
                part_syll_idx += 1;
                i = c_end;
                continue;
            }
            i += 1;
        }
    }

    out
}

fn has_internal_alliteration(words: &[PreparedWord]) -> bool {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut vowel_count = 0usize;
    for w in words {
        if let Some(s) = &w.stave {
            match s {
                Stave::Vowel(_) => {
                    vowel_count += 1;
                    if vowel_count >= 2 {
                        return true;
                    }
                }
                Stave::Consonant(c) => {
                    if !seen.insert(c.clone()) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn staves_alliterate(a: &Stave, b: &Stave) -> bool {
    match (a, b) {
        (Stave::Vowel(_), Stave::Vowel(_)) => true,
        (Stave::Consonant(ca), Stave::Consonant(cb)) => ca == cb,
        _ => false,
    }
}

fn format_stave(s: &Stave) -> String {
    match s {
        Stave::Vowel(v) => format!("vowel:{v}"),
        Stave::Consonant(c) => c.clone(),
    }
}

fn is_vowel_base(lang: &CompiledLanguageRules, ch: char) -> bool {
    let mut buf = [0u8; 4];
    let s = ch.encode_utf8(&mut buf);
    lang.vowels.contains(s)
}

fn is_vowel_base_str(lang: &CompiledLanguageRules, s: &str) -> bool {
    lang.vowels.contains(s)
}

fn match_diphthong_slice<'a>(letters: &[String], diphthongs_desc: &'a [String]) -> Option<&'a str> {
    for diph in diphthongs_desc {
        let len = diph.chars().count();
        if letters.len() >= len {
            let matched = letters.iter().take(len).zip(diph.chars()).all(|(l, t)| {
                let mut buf = [0u8; 4];
                l == t.encode_utf8(&mut buf)
            });
            if matched {
                return Some(diph.as_str());
            }
        }
    }
    None
}

fn clean_word_text(text: &str) -> String {
    let trimmed = text.trim();
    trimmed
        .trim_matches(|c: char| {
            !c.is_alphanumeric() && c != '-' && !('\u{0300}'..='\u{036F}').contains(&c)
        })
        .to_owned()
}

fn normalise_word(lang: &CompiledLanguageRules, word: &str) -> String {
    let body = word.strip_prefix('*').unwrap_or(word);
    let lowered = body.nfc().collect::<String>().to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    let mut idx = 0usize;
    while let Some(ch) = lowered[idx..].chars().next() {
        let slice = &lowered[idx..];
        let mut replaced = false;
        for (from, to) in &lang.normalise_desc {
            if slice.starts_with(from.as_str()) {
                out.push_str(to);
                idx += from.len();
                replaced = true;
                break;
            }
        }
        if !replaced {
            out.push(ch);
            idx += ch.len_utf8();
        }
    }
    out
}

#[allow(dead_code)]
fn _unused_types_guard(_: &BTreeMap<String, String>) {}
