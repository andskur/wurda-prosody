# wurda-prosody

Pure-Rust prosody (alliteration and internal rhyme) engine for the [Wurda](https://github.com/andskur/wurda) project. It computes stressed syllables, staves, and rimes from data-driven per-language rule files without runtime I/O, network access, clocks, randomness, or `unsafe` code.

## Status and Licence

Status: v0.1, pre-release.

Licensed under the Mozilla Public License, version 2.0 (see [LICENSE](LICENSE)).

## Crate Features

- Default (`[]`): Core runtime engine (`postcard`, `serde`, `sha2`, `unicode-normalization`), `wasm32-unknown-unknown` ready.
- `authoring` (`toml`, `serde_json`, `jsonschema`): Exposes `wurda_prosody::authoring` for TOML parsing, Draft 2020-12 schema validation, and `WURDAPP\0` rule pack compilation.

## Building and Testing

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo check --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

See [docs/spec.md](docs/spec.md) for the rules specification and [docs/decisions.md](docs/decisions.md) for recorded engineering choices.
