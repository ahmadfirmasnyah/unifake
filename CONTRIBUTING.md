# Contributing to unifake

Thanks for helping build unifake. The short version: keep the core
clean, keep data provenance complete, and keep every language in
parity.

## Setup

```bash
cargo test --workspace
cargo xtask validate-data
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

## Ground rules

- **Core first.** Generation logic lives in `crates/unifake` only.
  Bindings are thin wrappers; a logic change updates every binding
  and the conformance vectors in the same PR.
- **Determinism is a contract.** Touching `rng.rs`, sampling, pool
  contents, or pool order changes seeded output: call it out,
  regenerate vectors, expect a major-version discussion.
- **Uniqueness is a contract.** Unique batches must never repeat
  values; exhaustion is a typed error.
- **Data needs provenance.** New/changed locale data requires
  `PROVENANCE.md` updates and `cargo xtask validate-data` passing.
  Edit `data/locales/`, then `cargo xtask sync-data`; never edit
  `crates/unifake/data/` by hand.
- **Docs are part of the change.** API, locale, or module changes
  update README/docs/CHANGELOG in the same PR.

## Guides

- New country: [docs/ADDING_A_LOCALE.md](docs/ADDING_A_LOCALE.md)
- New domain (address, internet, ...): [docs/ADDING_A_MODULE.md](docs/ADDING_A_MODULE.md)
- Architecture rules: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
