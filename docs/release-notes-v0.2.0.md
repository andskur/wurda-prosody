# wurda-prosody v0.2.0 Release Notes

`wurda-prosody` `0.2.0` adds the pure-Rust verse metre checker, Old Norse prosody rules, and six declarative metre definitions, raising the `WURDAPP\0` binary rule pack format from `1.0` to `2.0`.

## Highlights

- **Verse metre checker (`Prosody::check_verse`, `Prosody::metres`):** Evaluates normalised Proto-Germanic (`gem-pro`) and Old Norse (`non`) verse with syllable counting, stressed-syllable resolution, enclitic word merging, sentence stress priority, partial coda internal rhyme, bounded automatic line division, and four verdicts (`fits`, `close`, `does_not_fit`, `cannot_tell`) with per-line rule outcomes and no single numeric score.
- **Six declarative metre files (`data/metres/*.toml`):** `germanic_long_line`, `fornyrdislag`, `malahattr`, `ljodahattr`, `galdralag`, and `drottkvaett`. Every rule keeps its scholarly source citation.
- **Old Norse prosody rules (`data/non.toml`):** Single-word `Prosody::stave` and `Prosody::rhymes` now accept `"non"` (keeping `j` as a consonant unless `opts.norse` is set), while `check_verse` applies the Old Norse vowel-alliterating `j` rule automatically.
- **No metre review status field:** Per the maintainer's decision on 23 December 2026, all six metres are released on the same footing with no `review` or `review_note` field. As documented in `docs/verse.md`, the `drottkvaett` rules come from the cited open and public-domain sources (Sievers 1893, Finnur Jónsson 1892, Frog 2023, O'Donoghue 2023, and Pettit 2023), and Gade (1995) and Myrvoll (2016) were not consulted.
- **Early runic and Proto-Germanic framing:** For `gem-pro`, `germanic_long_line` judges alliteration only (not rhythm) and records that alliteration alone does not prove verse because short texts can alliterate by chance.
- **Rule pack content version:** `2026.12.5` (format `2.0`).

## Breaking Changes from 0.1.0

`cargo semver-checks` against `0.1.0` reports the following breaking changes required for the new rule pack format and metre checker:

- `WURDAPP\0` binary rule pack format raised from `1.0` to `2.0`; format `1.x` packs are rejected.
- `RulePackPayload` adds field `metres`.
- `LanguageRulesFile` adds fields `long_vowels`, `vowel_alliterating_glides`, `rhyme_ignored_suffix_consonants`, `rhyme_ignored_glides`, `rhyme_vowel_equivalences`, `unstressed_word_groups`, and `merged_words`.
- `authoring::FileKind` (under feature `authoring`) adds variant `Metre`.

## Chance Control Rates

Measured by `tests/chance.rs` (deterministic `SplitMix64`, no Rundata text):

| Metre | Language | Given line breaks (`fits`) | Chosen line breaks (`fits`) |
| --- | --- | --- | --- |
| `germanic_long_line` | `gem-pro` | 2+2 words: 17/100 (17%); 3+3 words: 23/100 (23%) | 0/240 (0%) |
| `germanic_long_line` | `non` | 2+2 words: 15/100 (15%); 3+3 words: 27/100 (27%) | 0/100 (0%) |
| `fornyrdislag` | `non` | 1/100 (1%) | 0/100 (0%) |
| `malahattr` | `non` | 0/100 (0%) | 0/100 (0%) |
| `ljodahattr` | `non` | 3/100 (3%) | 0/100 (0%) |
| `galdralag` | `non` | 0/100 (0%) | 1/100 (1%) |
| `drottkvaett` | `non` | 0/100 (0%) | 0/100 (0%) |
