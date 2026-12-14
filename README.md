# unifake

Deterministic fake-data generator with **guaranteed-unique batches**,
built on a Rust core with bindings for many languages — one repo.

> Status: **MVP + phase-2 breadth (0.1.0, pre-release)**. 28 generator
> modules, 300+ generator methods, 4 person locales with 18,000 unique
> name entries each, and working Rust / Python / Node / Bun / Go
> bindings with identical seeded output. See [docs/ROADMAP.md](docs/ROADMAP.md).

## Why unifake?

- **Unique means unique.** Ask for 3,000 people and first, middle,
  and last names are each distinct *and* never overlap across
  columns. Male and female pools are disjoint too. For `en_US` that
  is 9,000 unique name entries per gender, 18,000 total — verified by
  tests and `cargo xtask validate-data`, not by hope.
- **Deterministic across languages.** Same seed, same output in
  Rust, Python, Node/Bun, and Go (per version; see
  [docs/DETERMINISM.md](docs/DETERMINISM.md)).
- **Deep, provenance-documented data.** Locale data comes from
  official/CC0/CC-BY sources with a `PROVENANCE.md` per locale, not
  scraped lists of unknown origin.
- **Modular by design.** 28 sibling modules: person, address,
  internet, phone, company, finance, commerce, datetime, text,
  string/ID, color, geo, schema/relational, random distributions,
  plus animal, food, vehicle, sports, book, music, education,
  health basics, hardware, cloud, git, hacker, misc
  (avatar/weather/demographic/measurement/barcode/file/game), log.
  See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
- **Shard/disjoint batches.** `unique_names_shard(seed, gender, i, N)`
  partitions the full unique batch so parallel workers never collide.
- **Safe by default.** example.com emails, 555 phone numbers,
  documentation IP ranges, gateway test card prefixes, test IBANs.

## Quick start (Rust)

```rust
use unifake::{Faker, Gender};

let mut faker = Faker::new(42);
println!("{}", faker.person().name(Gender::Female).full_name());

let batch = faker.person().unique_names(Gender::Male, 3_000).unwrap();
assert_eq!(batch.len(), 3_000);
```

```bash
cargo run -p unifake --example basic
cargo run -p unifake --example unique_batch
cargo run -p unifake --example mvp
```

## Languages

| Language | Binding | Status |
|---|---|---|
| Rust | `crates/unifake` | ✅ working |
| Python | `bindings/python` (PyO3 + maturin) | ✅ working |
| Node.js / Bun | `bindings/node` (napi-rs) | ✅ working |
| Go | `bindings/go` (embedded WASM + wazero) | ✅ working |
| Java / Kotlin JVM | `bindings/jvm` (JNA + C ABI) | Release candidate, external native library |
| PHP | `bindings/php` (PHP FFI + C ABI) | Release candidate, external native library |
| C / future | `crates/unifake-ffi` (C ABI, JSON) | ✅ working |

Details and rationale: [docs/BINDINGS.md](docs/BINDINGS.md).

## Locales

| Locale | Person pools (first/middle/last per gender) | Unique capacity |
|---|---|---|
| `en_US` English (United States) | 3,000 / 3,000 / 3,000 ×2 genders | 3,000 per gender |
| `id_ID` Indonesian (Indonesia) | 3,000 / 3,000 / 3,000 ×2 genders | 3,000 per gender |
| `de_DE` German (Germany) | 3,000 / 3,000 / 3,000 ×2 genders | 3,000 per gender |
| `es_ES` Spanish (Spain) | 3,000 / 3,000 / 3,000 ×2 genders | 3,000 per gender |

All pools within a locale are disjoint: 18,000 unique entries per
locale, 72,000 total. Provenance differs honestly per locale
(en_US official public-domain data; id_ID CC0-attested core plus
transparently constructed pattern names; de_DE/es_ES constructed
from authentic naming elements) — see
`data/locales/<code>/PROVENANCE.md`.

## Repository layout

```text
crates/unifake/       Rust core (no_std + alloc, zero dependencies)
crates/unifake-ffi/   C ABI for future bindings
bindings/python/     PyO3 + maturin
bindings/node/       napi-rs (Node.js + Bun)
bindings/go/         Go module (embedded WASM + wazero)
data/locales/        Human-editable locale data + provenance (source of truth)
xtask/               Repo tasks: sync-data, validate-data
conformance/         Seed vectors every binding must reproduce
docs/                Architecture, API, guides, roadmap
```

## Develop

```bash
cargo test --workspace
cargo xtask validate-data
cargo fmt --all && cargo clippy --workspace --all-targets
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — layers, clean-architecture rules
- [API design](docs/API.md) — the cross-language contract
- [Determinism](docs/DETERMINISM.md) — seed guarantees
- [Adding a locale](docs/ADDING_A_LOCALE.md) — new country, step by step
- [Adding a module](docs/ADDING_A_MODULE.md) — address/internet/... step by step
- [Bindings](docs/BINDINGS.md) — per-language strategy
- [Release preparation](docs/RELEASE.md) — packaging and validation before publishing
- [Data & licensing](docs/DATA_LICENSING.md) — sources and rules
- [Country dataset tracker](docs/COUNTRY_COVERAGE.md) — 195 UN-scope states and per-dataset coverage
- [Roadmap](docs/ROADMAP.md) — phases to 1.0
- [Research: feature inventory](docs/RESEARCH_FEATURE_INVENTORY.md) — what every faker library/website offers, and the unifake superset plan
- [Contributing](CONTRIBUTING.md)

## License

MIT OR Apache-2.0. Locale data keeps its own license/attribution;
see each locale's `PROVENANCE.md` and `NOTICE`.
