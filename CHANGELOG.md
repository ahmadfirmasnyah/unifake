# Changelog

All notable changes to unifake are documented here. Versions are
lockstep across Rust, Python, Node/Bun, and Go packages.
Seeded output is guaranteed identical within a version; changes
that alter seeded output are marked **BREAKING (seeded output)**.

## [Unreleased]

### Added
- Repository scaffold: Rust core workspace, FFI crate, Python /
  Node / Go binding scaffolds, xtask data tooling, CI, docs.
- Person module with deterministic seeded names and guaranteed
  unique/disjoint batches.
- `en_US` locale: 3,000 first + 3,000 middle + 3,000 last names
  per gender, all 18,000 entries unique across columns/genders.
- `id_ID` locale (Indonesian): 18,000 unique name entries
  (3,000 first/middle/last per gender, capacity 3,000/gender):
  4,587 CC0 Wikidata-attested names plus transparently constructed
  Indonesian pattern names. See `data/locales/id_ID/PROVENANCE.md`.
- `de_DE` and `es_ES` person locales, 18,000 unique entries each,
  constructed from authentic naming elements (see PROVENANCE.md).
- MVP modules: random distributions/weighted/sample, address,
  internet, phone, company/job, finance, commerce, datetime, text,
  string/ID, color, geo/science basics, schema/relational with FK
  references, shard/disjoint unique batches.
- Phase-2 breadth modules: animal, food, vehicle, sports, book,
  music, education, health basics, hardware, cloud, git, hacker,
  misc (avatar/weather/demographic/measurement/barcode/file/game),
  log/error presets. 28 modules, 300+ generator methods total.
- Bindings completed: Python, Node, Bun, and Go (embedded WASM +
  wazero) expose the MVP surface with conformance-vector tests;
  C ABI gained generic JSON generation + stateful handles.
