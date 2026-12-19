# Changelog

All notable changes to `wurda-prosody` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-19

### Added

- Pure-Rust prosody engine (alliteration and internal rhyme) for Proto-Germanic (`gem-pro`) without runtime I/O, network access, clocks, randomness, or `unsafe` code.
- `WURDAPP\0` binary rule pack loader and authoring pipeline with stressed-syllable, stave, rime, and prefix-skip rule data.
- `root_key` and `same_root` matching support for hiding cognate/same-root results by default.
- `crates.io` package metadata and packaging exclusion rules for release.
