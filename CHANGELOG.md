# Changelog

All notable changes to `wurda-prosody` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Verse metre checker (`Prosody::check_verse`, `Prosody::metres`) with syllable counting, stressed-syllable resolution, enclitic word merging, sentence stress priority, partial coda internal rhyme, bounded automatic line division, and four verdicts (`fits`, `close`, `does_not_fit`, `cannot_tell`) with per-line reasons and no single score.
- Old Norse (`non`) prosody rules (`data/non.toml`) and six declarative metre data files (`germanic_long_line`, `fornyrdislag`, `malahattr`, `ljodahattr`, `galdralag`, `drottkvaett`). `drottkvaett` carries `review = "pending"` until checked against Gade (1995) and Myrvoll (2016).
- Documentation of all verified metrical rules and sources in `docs/verse.md`.

### Changed

- Raised the `WURDAPP\0` binary rule pack format from 1.0 to 2.0 to carry metre definitions and extended language rules; older major versions are rejected.
- Single-word `Prosody::stave` and `Prosody::rhymes` now accept language `"non"` (previously returned `UnknownLanguage`). Single-word `stave()` continues to treat initial `j` as a consonant unless `opts.norse` is set, whereas `check_verse` applies the Old Norse vowel-alliterating `j` rule automatically.

## [0.1.0] - 2026-12-19

### Added

- Pure-Rust prosody engine (alliteration and internal rhyme) for Proto-Germanic (`gem-pro`) without runtime I/O, network access, clocks, randomness, or `unsafe` code.
- `WURDAPP\0` binary rule pack loader and authoring pipeline with stressed-syllable, stave, rime, and prefix-skip rule data.
- `root_key` and `same_root` matching support for hiding cognate/same-root results by default.
- `crates.io` package metadata and packaging exclusion rules for release.
