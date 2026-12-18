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
- **PR:** SF-461 (wurda-prosody#1)
