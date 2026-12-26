# Changelog

All notable changes to `wurda-prosody` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - Unreleased

### Added

- Old English (`ang`) prosody rules (`data/ang.toml`), from Jakob Schipper, *A History of English Versification* (1910). `stave`, `rime`, `alliterates`, `rhymes` and `check_verse` accept `"ang"`, and `germanic_long_line` is a form of the period for Old English.
- `VerseWord::unstressed_prefix`, so that a caller with a dictionary can say that the stave falls after a prefix (Old English `for-bærnan`).
- Language rules can list short diphthongs (`short_diphthongs`), prefixes that verse checking always skips (`verse_prefixes`), and a source for a finite verb that stands before the head stave (`yielding_verb_source`).

### Changed

- Breaking: `VerseWord` has the new public field `unstressed_prefix`, and `LanguageRulesFile` has `short_diphthongs`, `verse_prefixes` and `yielding_verb_source`. Code that builds them field by field must set the new fields. `VerseWord::plain` and data files stay the same.
- The `WURDAPP\0` rule pack format is 3.0. Packs with an older major version are rejected.
- The rule pack content version is `2026.12.6`.
- The note on Norse metres says "modern use of a Norse metre" for languages other than Proto-Germanic.

## [0.2.0] - 2026-12-23

### Added

- Verse metre checker (`Prosody::check_verse`, `Prosody::metres`) with syllable counting, stressed-syllable resolution, enclitic word merging, sentence stress priority, partial coda internal rhyme, bounded automatic line division, and four verdicts (`fits`, `close`, `does_not_fit`, `cannot_tell`) with per-line reasons and no single score.
- Old Norse (`non`) prosody rules (`data/non.toml`) and six declarative metre data files (`germanic_long_line`, `fornyrdislag`, `malahattr`, `ljodahattr`, `galdralag`, `drottkvaett`).
- Documentation of all verified metrical rules and sources in `docs/verse.md`.
- `authoring::FileKind::Metre` for validating declarative metre TOML files.

### Changed

- Raised the `WURDAPP\0` binary rule pack format from 1.0 to 2.0 to carry metre definitions and extended language rules (`RulePackPayload.metres` and extended fields on `LanguageRulesFile`); older major versions are rejected.
- Single-word `Prosody::stave` and `Prosody::rhymes` now accept language `"non"` (previously returned `UnknownLanguage`). Single-word `stave()` continues to treat initial `j` as a consonant unless `opts.norse` is set, whereas `check_verse` applies the Old Norse vowel-alliterating `j` rule automatically.
- Released all six metres without a review status field on metre definitions; every rule keeps its cited source, and `docs/verse.md` notes that Gade (1995) and Myrvoll (2016) were not consulted.
- Built-in rule pack content version bumped to `2026.12.5`.

## [0.1.0] - 2026-12-19

### Added

- Pure-Rust prosody engine (alliteration and internal rhyme) for Proto-Germanic (`gem-pro`) without runtime I/O, network access, clocks, randomness, or `unsafe` code.
- `WURDAPP\0` binary rule pack loader and authoring pipeline with stressed-syllable, stave, rime, and prefix-skip rule data.
- `root_key` and `same_root` matching support for hiding cognate/same-root results by default.
- `crates.io` package metadata and packaging exclusion rules for release.
