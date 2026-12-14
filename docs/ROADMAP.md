# Roadmap

## Phase 0 — spikes & claims (before public release)

- [ ] Claim names: crates.io `unifake`, PyPI `unifake`, npm `unifake`
      (verify directly). GitHub repo: `ahmadfirmasnyah/unifake`
      (created by owner; push pending owner action).
- [x] Go spike: core → WASM + wazero, batch unique names. Done:
      embedded `unifake.wasm`, conformance-tested, CGO-free.
- [x] Node/Bun spike: napi-rs addon under Node and Bun in CI.
- [x] Python: maturin develop + pytest in CI (abi3).
- [x] Freeze RNG spec v1 + conformance vectors (person + modules).

## Phase 1 — MVP (done in VM, pre-release)

- [x] Person module in all 5 targets (Rust, Python, Node, Bun, Go)
      with unique/disjoint batches and shard API.
- [x] Core random: distributions, weighted choice, sample/shuffle.
- [x] Address, internet, phone, company/job, finance, commerce,
      datetime, text, string/ID, color, geo/science basics,
      schema/relational with FK references.
- [x] 4 person locales × 18,000 unique entries: en_US, id_ID,
      de_DE, es_ES (provenance per locale; see PROVENANCE.md files).
- [ ] Docs site, lockstep release pipeline, registry claims.
- [ ] More locales with deep (non-constructed) data where open
      official/CC0 sources exist.

## Phase 2 — breadth (largely done in VM)

- [x] Animal, food/drink, vehicle, sports, book, music, education,
      health basics, hardware, cloud, git, hacker, avatar,
      weather, demographic, measurement, barcode, file/system,
      game/lottery, error/log presets.
- [ ] Corruption/noise injection, anonymising replace, annotated
      spans; locale-deep phase-2 data; more locales.

## Phase 3 — platform / long tail

- [ ] C ABI stabilization; UniFFI/Diplomat for Kotlin/Swift/Dart/.NET.
- [ ] Browser/WASM package.
- [ ] Healthcare depth, religion, weather time series, logistics,
      legal, insurance, real estate, agriculture, energy,
      accessibility, coherent multi-entity worlds (see
      RESEARCH_FEATURE_INVENTORY.md).
- [ ] 1.0: freeze API + determinism spec, semver commitment.

## Differentiation (why unifake exists)

Guaranteed unique/disjoint batches (incl. sharding), deep
provenance-documented data, tested Bun support, identical seeded
output across languages, and a classic faker module API. "Rust
core, many languages" alone is not the pitch — others already
claim it.
