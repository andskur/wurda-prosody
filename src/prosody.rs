//! Runtime [`Prosody`] engine loaded from compiled `WURDAPP\0` rule packs.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use unicode_normalization::UnicodeNormalization;

use crate::error::ProsodyError;
use crate::model::{
    LanguageRulesFile, MetreRulesFile, ProsodyOptions, RhymeKind, Rime, Stave, Stressed,
};
use crate::rulepack::decode_rule_pack;

/// Built-in compiled `WURDAPP\0` prosody rule pack bytes.
pub const BUILTIN_RULE_PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/builtin.wurda-pp"));

static BUILTIN_INSTANCE: OnceLock<Prosody> = OnceLock::new();

#[derive(Debug, Clone)]
pub(crate) struct CompiledLanguageRules {
    pub(crate) vowels: BTreeSet<String>,
    pub(crate) long_vowels: BTreeSet<String>,
    pub(crate) diphthongs_desc: Vec<String>,
    pub(crate) short_diphthongs: BTreeSet<String>,
    pub(crate) verse_prefixes_desc: Vec<String>,
    pub(crate) verse_prefix_words: BTreeMap<String, String>,
    pub(crate) yielding_verb_source: String,
    pub(crate) normalise_desc: Vec<(String, String)>,
    length_strip_desc: Vec<(String, String)>,
    pub(crate) self_alliterating_desc: Vec<String>,
    pub(crate) cluster_staves_desc: Vec<(String, String)>,
    verb_prefixes_desc: Vec<String>,
    other_prefixes_desc: Vec<String>,
    norse_lost_initial_desc: Vec<String>,
    pub(crate) vowel_alliterating_glides_desc: Vec<String>,
    pub(crate) rhyme_ignored_suffix_consonants: BTreeSet<String>,
    pub(crate) rhyme_ignored_glides: BTreeSet<String>,
    pub(crate) rhyme_vowel_equivalences: Vec<(BTreeSet<String>, String, String)>,
    pub(crate) unstressed_word_map: BTreeMap<String, String>,
    pub(crate) merged_words: Vec<(String, String, String)>,
    min_remainder_len: usize,
}

impl CompiledLanguageRules {
    fn from_file(file: LanguageRulesFile) -> Self {
        let vowels = file.vowels.into_iter().collect();
        let long_vowels = file.long_vowels.into_iter().collect();
        let diphthongs_desc = sort_strings_desc(file.diphthongs);
        let short_diphthongs = file.short_diphthongs.into_iter().collect();
        let mut verse_prefixes_desc = Vec::new();
        let mut verse_prefix_words = BTreeMap::new();
        for rule in file.verse_prefixes {
            if rule.words.is_empty() {
                verse_prefixes_desc.push(rule.prefix);
            } else {
                for word in rule.words {
                    verse_prefix_words.insert(word, rule.prefix.clone());
                }
            }
        }
        let verse_prefixes_desc = sort_strings_desc(verse_prefixes_desc);
        let normalise_desc = sort_pairs_desc(file.normalise);
        let length_strip_desc = sort_pairs_desc(file.length_strip);
        let self_alliterating_desc = sort_strings_desc(file.self_alliterating_clusters);
        let cluster_staves_desc = sort_pairs_desc(file.cluster_staves);
        let verb_prefixes_desc = sort_strings_desc(file.verb_prefixes);
        let other_prefixes_desc = sort_strings_desc(file.other_prefixes);
        let norse_lost_initial_desc = sort_strings_desc(file.norse_lost_initial);
        let vowel_alliterating_glides_desc = sort_strings_desc(file.vowel_alliterating_glides);
        let rhyme_ignored_suffix_consonants =
            file.rhyme_ignored_suffix_consonants.into_iter().collect();
        let rhyme_ignored_glides = file.rhyme_ignored_glides.into_iter().collect();
        let rhyme_vowel_equivalences = file
            .rhyme_vowel_equivalences
            .into_iter()
            .map(|eq| (eq.vowels.into_iter().collect(), eq.note, eq.source))
            .collect();
        let mut unstressed_word_map = BTreeMap::new();
        for group in file.unstressed_word_groups {
            for word in group.words {
                unstressed_word_map
                    .entry(word)
                    .or_insert_with(|| group.group.clone());
            }
        }
        let merged_words = file
            .merged_words
            .into_iter()
            .filter_map(|r| {
                let mut it = r.forms.into_iter();
                Some((it.next()?, it.next()?, r.merged))
            })
            .collect();
        Self {
            vowels,
            long_vowels,
            diphthongs_desc,
            short_diphthongs,
            verse_prefixes_desc,
            verse_prefix_words,
            yielding_verb_source: file.yielding_verb_source,
            normalise_desc,
            length_strip_desc,
            self_alliterating_desc,
            cluster_staves_desc,
            verb_prefixes_desc,
            other_prefixes_desc,
            norse_lost_initial_desc,
            vowel_alliterating_glides_desc,
            rhyme_ignored_suffix_consonants,
            rhyme_ignored_glides,
            rhyme_vowel_equivalences,
            unstressed_word_map,
            merged_words,
            min_remainder_len: usize::from(file.min_remainder_len),
        }
    }
}

/// Pure, thread-safe prosody engine holding compiled per-language and metre rule sets.
#[derive(Debug, Clone)]
pub struct Prosody {
    content_version: String,
    languages: BTreeMap<String, CompiledLanguageRules>,
    pub(crate) metres: BTreeMap<String, MetreRulesFile>,
}

impl Prosody {
    /// Returns the built-in Prosody engine compiled from `data/`.
    pub fn builtin() -> &'static Self {
        BUILTIN_INSTANCE.get_or_init(|| match Self::from_rule_pack(BUILTIN_RULE_PACK) {
            Ok(instance) => instance,
            Err(err) => {
                // Built-in bytes are verified by build.rs at compile time.
                unreachable!("invalid built-in prosody rule pack: {err}")
            }
        })
    }

    /// Loads and verifies a Prosody engine from a `WURDAPP\0` binary rule pack.
    pub fn from_rule_pack(bytes: &[u8]) -> Result<Self, ProsodyError> {
        let decoded = decode_rule_pack(bytes)?;
        let mut languages = BTreeMap::new();
        for lang in decoded.payload.languages {
            let code = lang.language.clone();
            languages.insert(code, CompiledLanguageRules::from_file(lang));
        }
        let mut metres = BTreeMap::new();
        for metre in decoded.payload.metres {
            let id = metre.id.clone();
            metres.insert(id, metre);
        }
        Ok(Self {
            content_version: decoded.content_version,
            languages,
            metres,
        })
    }

    /// Returns the content version string (`YYYY.MM.COUNTER`) of the loaded rule pack.
    pub fn rule_pack_version(&self) -> &str {
        &self.content_version
    }

    /// Returns sorted language codes present in the loaded rule pack.
    pub fn languages(&self) -> Vec<&str> {
        self.languages.keys().map(String::as_str).collect()
    }

    /// Normalises `lemma` using the language's prosody rules: strips an optional single leading
    /// `*`, applies Unicode NFC, lowercases, and runs the `normalise` replacement table (for
    /// example `ƕ -> hw` and removing `₂`). Use this to key an `is_lemma` lookup identically to
    /// [`Self::stressed_part`].
    pub fn normalise(&self, lang: &str, lemma: &str) -> Result<String, ProsodyError> {
        let rules = self.language_rules(lang)?;
        let trimmed = lemma.trim();
        let body = trimmed.strip_prefix('*').unwrap_or(trimmed);
        Ok(normalise_text(rules, body))
    }

    /// Normalises `lemma` and skips at most one unstressed prefix when enabled and backed by
    /// `is_lemma`. The callback receives the normalised remainder (NFC, lowercased, optional
    /// leading `*` stripped, and `normalise` replacements applied such as `ƕ -> hw` and `₂`
    /// removed). Returns `Ok(None)` for empty, punctuation-only, or affix lemmas.
    pub fn stressed_part<F>(
        &self,
        lang: &str,
        lemma: &str,
        is_verb: bool,
        opts: ProsodyOptions,
        mut is_lemma: F,
    ) -> Result<Option<Stressed>, ProsodyError>
    where
        F: FnMut(&str) -> bool,
    {
        let rules = self.language_rules(lang)?;
        let trimmed = lemma.trim();
        let body = trimmed.strip_prefix('*').unwrap_or(trimmed);
        if body.is_empty() || body.starts_with('-') || body.ends_with('-') {
            return Ok(None);
        }
        let normalised = normalise_text(rules, body);
        if !first_token_letters(&normalised)
            .iter()
            .any(|letter| letter.chars().any(char::is_alphabetic))
        {
            return Ok(None);
        }

        if opts.prefix_skip {
            let prefixes = if is_verb {
                &rules.verb_prefixes_desc
            } else {
                &rules.other_prefixes_desc
            };
            for prefix in prefixes {
                if let Some(rest) = normalised.strip_prefix(prefix.as_str())
                    && rest.chars().next().is_some_and(char::is_alphabetic)
                    && base_letter_count(rest) >= rules.min_remainder_len
                    && is_lemma(rest)
                {
                    return Ok(Some(Stressed {
                        language: lang.to_owned(),
                        remainder: rest.to_owned(),
                        skipped_prefix: Some(prefix.clone()),
                    }));
                }
            }
        }

        Ok(Some(Stressed {
            language: lang.to_owned(),
            remainder: normalised,
            skipped_prefix: None,
        }))
    }

    /// Extracts the alliteration stave from the stressed syllable. Diphthongs are matched on
    /// exact NFC letters (with diacritics preserved) so a long vowel followed by `i` or `u` (for
    /// example `āiz`) is treated as hiatus in agreement with [`Self::rime`].
    pub fn stave(
        &self,
        stressed: &Stressed,
        opts: ProsodyOptions,
    ) -> Result<Option<Stave>, ProsodyError> {
        let rules = self.language_rules(&stressed.language)?;
        let letters = first_token_letters(&stressed.remainder);
        if letters.is_empty() {
            return Ok(None);
        }
        let Some(token) = stressed.remainder.split_whitespace().next() else {
            return Ok(None);
        };
        let cleaned: String = token.chars().filter(|&c| c != '(' && c != ')').collect();
        let mut stripped = strip_diacritics(&cleaned);
        let Some(mut first_char) = stripped.chars().next() else {
            return Ok(None);
        };
        let mut letter_start = 0usize;

        if opts.norse {
            for lost in &rules.norse_lost_initial_desc {
                if let Some(after) = stripped.strip_prefix(lost.as_str())
                    && let Some(next_ch) = after.chars().next()
                    && is_vowel_char(&rules.vowels, next_ch)
                {
                    stripped = after.to_owned();
                    first_char = next_ch;
                    letter_start = lost.chars().count();
                    break;
                }
            }
        }

        if !first_char.is_alphabetic() {
            return Ok(None);
        }

        if is_vowel_char(&rules.vowels, first_char) {
            if let Some(diph) = match_diphthong(
                letters.get(letter_start..).unwrap_or(&[]),
                &rules.diphthongs_desc,
            ) {
                return Ok(Some(Stave::Vowel(diph.to_owned())));
            }
            return Ok(Some(Stave::Vowel(first_char.to_string())));
        }

        for cluster in &rules.self_alliterating_desc {
            if stripped.starts_with(cluster.as_str()) {
                return Ok(Some(Stave::Consonant(cluster.clone())));
            }
        }

        for (cluster, mapped) in &rules.cluster_staves_desc {
            if stripped.starts_with(cluster.as_str()) {
                return Ok(Some(Stave::Consonant(mapped.clone())));
            }
        }

        Ok(Some(Stave::Consonant(first_char.to_string())))
    }

    /// Extracts the rhyme nucleus and post-vocalic coda from the stressed syllable.
    pub fn rime(
        &self,
        stressed: &Stressed,
        opts: ProsodyOptions,
    ) -> Result<Option<Rime>, ProsodyError> {
        let rules = self.language_rules(&stressed.language)?;
        let letters = first_token_letters(&stressed.remainder);
        let Some((v_start, n_end, c_end)) = stressed_rime_bounds(rules, &letters) else {
            return Ok(None);
        };

        let nucleus = letters[v_start..n_end].concat();
        let coda = letters[n_end..c_end].concat();

        let strict = Rime { nucleus, coda };
        if opts.loose {
            Ok(Some(loosen_rime(rules, &strict)))
        } else {
            Ok(Some(strict))
        }
    }

    /// Extracts the normalised root key of the stressed syllable: onset, nucleus, and coda
    /// consonants up to the next vowel (for example `harjaz` -> `harj`, `haitaną` -> `hait`,
    /// `arjaz` -> `arj`). Returns `Ok(None)` when the stressed remainder has no extractable rime
    /// or begins with a non-alphabetic character.
    pub fn root_key(&self, stressed: &Stressed) -> Result<Option<String>, ProsodyError> {
        let rules = self.language_rules(&stressed.language)?;
        let letters = normalised_stressed_letters(rules, stressed);
        Ok(root_key_letters(rules, &letters).map(|slice| slice.concat()))
    }

    /// Reports whether `candidate` shares the same root syllable as `query`: `true` when
    /// `candidate`'s normalised stressed first token starts with `query`'s root key on logical
    /// NFC letter boundaries (so combining diacritics never split a base vowel).
    /// Returns `Ok(false)` when `query` has no root key.
    pub fn same_root(&self, query: &Stressed, candidate: &Stressed) -> Result<bool, ProsodyError> {
        let query_rules = self.language_rules(&query.language)?;
        let cand_rules = self.language_rules(&candidate.language)?;
        let query_letters = normalised_stressed_letters(query_rules, query);
        let Some(key) = root_key_letters(query_rules, &query_letters) else {
            return Ok(false);
        };
        let cand_letters = normalised_stressed_letters(cand_rules, candidate);
        Ok(cand_letters.starts_with(key))
    }

    /// Reports whether two extracted staves alliterate under `opts`.
    pub fn alliterates(&self, a: &Stave, b: &Stave, opts: ProsodyOptions) -> bool {
        match (a, b) {
            (Stave::Vowel(va), Stave::Vowel(vb)) => !opts.same_vowel || va == vb,
            (Stave::Consonant(ca), Stave::Consonant(cb)) => ca == cb,
            _ => false,
        }
    }

    /// Reports whether two extracted rimes rhyme under `kind` and `opts` for language `lang`.
    pub fn rhymes(
        &self,
        lang: &str,
        a: &Rime,
        b: &Rime,
        kind: RhymeKind,
        opts: ProsodyOptions,
    ) -> Result<bool, ProsodyError> {
        let rules = self.language_rules(lang)?;
        let (a_cmp, b_cmp) = if opts.loose {
            (loosen_rime(rules, a), loosen_rime(rules, b))
        } else {
            (a.clone(), b.clone())
        };
        let matched = match kind {
            RhymeKind::Full => a_cmp.nucleus == b_cmp.nucleus && a_cmp.coda == b_cmp.coda,
            RhymeKind::Half => {
                !a_cmp.coda.is_empty() && a_cmp.coda == b_cmp.coda && a_cmp.nucleus != b_cmp.nucleus
            }
        };
        Ok(matched)
    }

    pub(crate) fn language_rules(
        &self,
        lang: &str,
    ) -> Result<&CompiledLanguageRules, ProsodyError> {
        self.languages
            .get(lang)
            .ok_or_else(|| ProsodyError::UnknownLanguage {
                id: lang.to_owned(),
            })
    }
}

fn sort_strings_desc(mut items: Vec<String>) -> Vec<String> {
    items.sort_by(|a, b| b.chars().count().cmp(&a.chars().count()).then(a.cmp(b)));
    items
}

fn sort_pairs_desc(map: BTreeMap<String, String>) -> Vec<(String, String)> {
    let mut items: Vec<(String, String)> = map.into_iter().collect();
    items.sort_by(|a, b| {
        b.0.chars()
            .count()
            .cmp(&a.0.chars().count())
            .then(a.0.cmp(&b.0))
    });
    items
}

fn is_combining_mark(ch: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&ch)
}

fn is_vowel_char(vowels: &BTreeSet<String>, ch: char) -> bool {
    let mut buf = [0u8; 4];
    vowels.contains(ch.encode_utf8(&mut buf))
}

pub(crate) fn strip_diacritics(s: &str) -> String {
    s.nfd().filter(|c| !is_combining_mark(*c)).nfc().collect()
}

fn base_letter_count(s: &str) -> usize {
    s.chars().filter(|c| c.is_alphabetic()).count()
}

fn apply_replacements(input: &str, pairs_desc: &[(String, String)]) -> String {
    if pairs_desc.is_empty() {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut idx = 0usize;
    while let Some(ch) = input[idx..].chars().next() {
        let slice = &input[idx..];
        let mut replaced = false;
        for (from, to) in pairs_desc {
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

pub(crate) fn first_token_letters(s: &str) -> Vec<String> {
    let Some(token) = s.split_whitespace().next() else {
        return Vec::new();
    };
    let mut letters: Vec<String> = Vec::new();
    for ch in token.chars() {
        if ch == '(' || ch == ')' {
            continue;
        }
        if is_combining_mark(ch) {
            if let Some(last) = letters.last_mut() {
                last.push(ch);
            }
        } else {
            let mut letter = String::with_capacity(ch.len_utf8());
            letter.push(ch);
            letters.push(letter);
        }
    }
    letters
}

fn normalise_text(rules: &CompiledLanguageRules, body: &str) -> String {
    let lowered = body.nfc().collect::<String>().to_lowercase();
    apply_replacements(&lowered, &rules.normalise_desc)
}

fn normalised_stressed_letters(rules: &CompiledLanguageRules, stressed: &Stressed) -> Vec<String> {
    let trimmed = stressed.remainder.trim();
    let body = trimmed.strip_prefix('*').unwrap_or(trimmed);
    let norm = normalise_text(rules, body);
    first_token_letters(&norm)
}

fn stressed_rime_bounds(
    rules: &CompiledLanguageRules,
    letters: &[String],
) -> Option<(usize, usize, usize)> {
    let v_start = letters
        .iter()
        .position(|letter| rules.vowels.contains(&strip_diacritics(letter)))?;
    let n_end = v_start
        + match_diphthong(&letters[v_start..], &rules.diphthongs_desc)
            .map_or(1, |diph| diph.chars().count());
    let mut c_end = n_end;
    while c_end < letters.len()
        && letters[c_end].chars().any(char::is_alphabetic)
        && !rules.vowels.contains(&strip_diacritics(&letters[c_end]))
    {
        c_end += 1;
    }
    Some((v_start, n_end, c_end))
}

fn root_key_letters<'a>(
    rules: &CompiledLanguageRules,
    letters: &'a [String],
) -> Option<&'a [String]> {
    let (v_start, _, c_end) = stressed_rime_bounds(rules, letters)?;
    if !letters[..v_start]
        .iter()
        .all(|letter| letter.chars().any(char::is_alphabetic))
    {
        return None;
    }
    Some(&letters[..c_end])
}

fn match_diphthong<'a>(letters: &[String], diphthongs_desc: &'a [String]) -> Option<&'a str> {
    for diph in diphthongs_desc {
        let diph_len = diph.chars().count();
        if letters.len() >= diph_len {
            let mut matched = true;
            for (letter, target) in letters.iter().take(diph_len).zip(diph.chars()) {
                let mut buf = [0u8; 4];
                if letter != target.encode_utf8(&mut buf) {
                    matched = false;
                    break;
                }
            }
            if matched {
                return Some(diph.as_str());
            }
        }
    }
    None
}

fn loosen_rime(rules: &CompiledLanguageRules, rime: &Rime) -> Rime {
    let nucleus_nfc = rime.nucleus.nfc().collect::<String>();
    let nucleus = apply_replacements(&nucleus_nfc, &rules.length_strip_desc);
    let coda = first_token_letters(&rime.coda)
        .into_iter()
        .next()
        .unwrap_or_default();
    Rime { nucleus, coda }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_pairs_desc_prefers_longest_overlapping_key() {
        let mut map = BTreeMap::new();
        map.insert("ą".to_owned(), "short".to_owned());
        map.insert("ą̄".to_owned(), "long".to_owned());
        let sorted = sort_pairs_desc(map);
        assert_eq!(sorted[0].0, "ą̄");
        assert_eq!(sorted[1].0, "ą");
        assert_eq!(apply_replacements("ą̄r", &sorted), "longr");
        assert_eq!(apply_replacements("ąr", &sorted), "shortr");
    }
}
