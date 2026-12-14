# Adding a module (address, internet, phone, ...)

`person` is the template. A new module is a sibling, never a fork.

1. **Design the API first** in docs/API.md terms: single-value,
   batch, and `unique_*` forms; plain-data return type; typed errors;
   locale behavior and fallback documented.
2. **Create `crates/unifake/src/<module>/mod.rs`** with:
   - a generator struct borrowing `&mut DeterministicRng` + `Locale`,
   - return structs with cross-language field names,
   - no imports from other modules (shared needs go to foundations).
3. **Expose it on `Faker`**: `faker.address()`, following `person()`.
4. **Data** (if locale-specific): `data/locales/<code>/<module>/`
   plus PROVENANCE.md, sync/validate support in xtask, feature-gated
   embedding like person pools.
5. **Tests in the core**: determinism (same seed), uniqueness at
   capacity where applicable, exhaustion errors, format validity
   (e.g. postal-code patterns per locale).
6. **Conformance vectors**: extend `conformance/vectors.json` via
   the `conformance` example; every binding must reproduce them.
7. **Bindings**: add the thin wrapper in Python, Node, Go, and the
   C ABI in the same PR. A module that exists in only one language
   breaks the parity promise.
8. **Docs**: README module table, CHANGELOG, roadmap checkbox.

Checklist for review: determinism preserved? unique guarantee honest?
errors typed? data provenance complete? all bindings updated?
