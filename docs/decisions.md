# Wurda Prosody Decision Log

This log records engineering and linguistic choices made in `wurda-prosody` following the same entry format as `wurda/docs/decisions.md`.

## Entry format

- **Date:** YYYY-MM-DD
- **Question:** What needed deciding
- **Options:** Alternatives considered
- **Choice:** What was chosen
- **Reason:** Why this keeps the engine deterministic, I/O-free, wasm-ready, and easy to change
- **Spec section:** Relevant document and section
- **PR:** Pull request link or identifier

---

## 2026-12-18: Prosody binary rule pack format (`WURDAPP\0`) and per-language TOML layout

- **Question:** How `wurda-prosody` packages and validates compiled per-language rule data for runtime and wasm32 loading.
- **Options:** Custom ad-hoc binary encoding vs reusing the shared Wurda little-endian header layout (`WURDARP\0` / `WURDATP\0`) with `postcard` payload, SHA-256 verification, and Draft 2020-12 JSON Schemas.
- **Choice:** Use `WURDAPP\0` magic bytes (`format_major = 1`, `format_minor = 0`), little-endian integers, UTF-8 `YYYY.MM.COUNTER` content version from `data/pack.toml`, 32-byte payload SHA-256, and `1 MiB` payload cap (`MAX_RULE_PACK_PAYLOAD_BYTES`), matching `wurda-alphabet`. Store one TOML file per language under `data/<lang>.toml`, validated at compile time (`build.rs`) and under the optional `authoring` feature via `jsonschema = "0.18"` (`draft202012`) and `sha2 = "0.11"`. The embedded `payload_sha256` digest covers the `postcard` payload bytes only (matching `WURDARP\0` and `WURDATP\0`); header fields such as `content_version` are syntactically validated on decode, and distributed pack authenticity is provided by outer minisign signatures.
- **Reason:** Shares one verified binary header and dependency footprint across all pure engines, keeps `WURDAPP\0` byte-compatible with `WURDARP\0` / `WURDATP\0`, enforces `wasm32` memory safety bounds, and keeps adding new languages (such as Old Norse) data-only.
- **Spec section:** [docs/spec.md](spec.md), `wurda/docs/decisions.md`
- **PR:** https://github.com/andskur/wurda-prosody/pull/1

## 2026-12-18: Prosody matching API, option struct, idempotent loosening, and token handling

- **Question:** How to structure options passed to `stressed_part`, `stave`, `rime`, `alliterates`, and `rhymes`, how `--loose` interacts with pre-extracted `Rime` values, and how prefix skipping handles multi-word lemmas and combining marks.
- **Options:** Separate option structs per method vs one unified `ProsodyOptions`; require callers to re-extract rimes under `--loose` vs apply idempotent `loosen_rime` in both `rime` and `rhymes`; count UTF-8 chars/bytes vs base alphabetic letters for `min_remainder_len`.
- **Choice:**
  1. Use a single `ProsodyOptions { prefix_skip, same_vowel, norse, loose }` (`Copy`, `Default` = `prefix_skip: true`, others `false`) across all engine methods so SDK callers pass one consistent flag bundle.
  2. Apply `loosen_rime` in `rime` when `opts.loose` is `true` and idempotently in `rhymes` when `opts.loose` is `true`, so comparing either strict or already-loosened `Rime` values produces identical results.
  3. Count `min_remainder_len` over base alphabetic letters (`char::is_alphabetic`), reject prefix splits whose remainder starts with whitespace (preventing `ana handų ganganą` from skipping `ana` across a word boundary), and extract stave and rime from the first whitespace-separated token with parentheses ignored.
  4. Apply `length_strip` replacement keys sorted longest-first using greedy UTF-8 matching so multi-code-point keys such as `ą̄` (`ą` + combining macron) match before any shorter sequence, and match diphthongs on exact NFC logical letters in both `stave` and `rime` so hiatus pairs (`ēa`, `aī`, `āiz`, `ōō`) stay separate in both functions.
  5. API signatures deviate slightly from the original design sketch to stay panic-free and support SDK callers: `Prosody::stave` and `Prosody::rime` return `Result<Option<_>, ProsodyError>`, `Prosody::rhymes` takes `lang`, `is_lemma` accepts `FnMut(&str) -> bool` (receiving the normalised lemma), `Prosody::normalise(lang, lemma)` is exported so the SDK keys its lookup identically, and `ProsodyOptions` carries `#[serde(default)]` for partial JSON deserialisation.
  6. Prefix skipping requires the remainder after a prefix to start with an alphabetic character (`char::is_alphabetic`), rejecting whitespace, hyphens, parentheses, and stray combining marks.
- **Reason:** Keeps the engine deterministic, pure, panic-free, wasm32-ready, and unambiguous across every real `2026-10-01` headword.
- **Spec section:** [docs/spec.md](spec.md)
- **PR:** https://github.com/andskur/wurda-prosody/pull/3

## 2026-12-19: Root-key extraction and same-root filtering

- **Question:** How to identify and hide same-root compounds, derivatives, and participle headwords (such as `*Harjabrandaz`, `*harjōną`, `*haitanaz`, and `*haitandz`) in both `alliterate` and `rhyme`.
- **Options:** Filter using etymology links from the lexicon vs define a pure root-key prefix rule inside `wurda-prosody` on the stressed syllable.
- **Choice:**
  1. Export `Prosody::root_key(&Stressed) -> Result<Option<String>, ProsodyError>` returning the normalised stressed first token from its start up to the end of the rime (onset, nucleus, and coda consonants up to the next vowel), sharing the exact rime boundary helper with `Prosody::rime`.
  2. Export `Prosody::same_root(&Stressed, &Stressed) -> Result<bool, ProsodyError>` performing a directional prefix match of the candidate's normalised stressed first token against the query's root key on logical NFC letter boundaries (so combining diacritics such as `ą̄` never match a shorter base vowel `ą`).
  3. Preserve diacritics after normalisation (so `*weraz` does not match `*wēraz`), return `Ok(None)` / `Ok(false)` for vowelless or non-alphabetic-leading remainders, and accept unrelated homonyms with the same root syllable being hidden too.
  4. Keep `data/pack.toml` content version unchanged at `2026.12.2` because no rule data file changed.
- **Reason:** Keeps same-root filtering pure, deterministic, language-independent, and zero-I/O inside `wurda-prosody` without changing the `WURDAPP\0` rule pack format or the `.wpk` v1 lexicon pack format.
- **Spec section:** [docs/spec.md](spec.md) (Same-Root Filtering)
- **PR:** pending

## 2026-12-23: Release all six metres and remove review status from metre definitions

- **Question:** Whether to hold *dróttkvætt* back until checked against Gade (1995) and Myrvoll (2016), mark it `checked`, or release all six metres without a review status field on metre definitions.
- **Options:**
  1. Keep *dróttkvætt* held back as `review = "pending"` until both copyright-restricted books can be consulted.
  2. Change `drottkvaett.toml` to `review = "checked"`.
  3. Remove `review` and `review_note` from metre files, schema, and verse types, and release all six metres on the same footing while documenting plainly which sources were and were not consulted.
- **Choice:** Remove `review`, `review_note`, and `ReviewStatus` completely from `data/metres/*.toml`, `schemas/metre.schema.json`, `src/model.rs`, `src/rulepack.rs`, `src/verse.rs`, and `src/lib.rs`, and release all six metres in `wurda-prosody 0.2.0` (`WURDAPP\0` format 2.0, content version `2026.12.5`). Keep every cited rule source unchanged, and keep one plain sentence in `docs/verse.md` stating that the *dróttkvætt* rules come from the listed sources and that Gade (1995) and Myrvoll (2016) were not consulted.
- **Reason:** The maintainer decided on 23 December 2026 to release all six metres now with no "Rules under review" note for *dróttkvætt*. Changing the field to `checked` would misstate that Gade (1995) and Myrvoll (2016) were consulted when they were not; removing the unused review status avoids a false claim and keeps the public schema clean before the first release of the metre checker. Dictionary review status in `wurda-lexicon` and `wurda` is unaffected.
- **Spec section:** [docs/verse.md](verse.md)
- **PR:** pending

## 2026-12-25: Old English rules and unstressed prefixes in verse

- **Question:** How verse checking finds the stressed syllable of Old English words with a prefix, since the engine has no dictionary.
- **Options:**
  1. Read the first letter, as for the other languages.
  2. Skip every listed prefix by its spelling.
  3. Skip only the prefixes that are safe by spelling, and let the caller name the others.
- **Choice:** Option 3. `ge-` is skipped before letters that can begin a stem. Adverbs that Schipper names are listed as whole words. All other prefixes come from the caller in `VerseWord::unstressed_prefix`, because *beran* and *āgan* begin with the same letters as prefixed words. The rules are data, so the rule pack format goes to 3.0.
- **Reason:** 65 of the 74 whole lines from Schipper's chapter on Old English that could be read from his text by script fit without a dictionary. Of the other nine, three are late verse, two are lengthened lines, and four need the dictionary or stress on a pronoun.
- **Spec section:** [docs/verse.md](verse.md)
- **PR:** pending
