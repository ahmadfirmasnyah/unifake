# Determinism guarantee

For a given **unifake version + data version**, the same seed and the
same sequence of calls produce identical output in every binding.

## How

- RNG spec v1 is frozen in `crates/unifake/src/rng.rs`:
  SplitMix64 seeding → xoshiro256** → Lemire integer bounded sampling.
  Integer arithmetic only; no floating-point transcendentals, whose
  results can differ across platforms.
- Bindings contain no generation logic; they call the Rust core
  (natively or via WASM), so there is exactly one implementation.
- `conformance/vectors.json` pins seed → output examples. Every
  binding's test suite must reproduce them before release.

## Scope and breaking changes

- The guarantee is scoped to a version. Changing the RNG, sampling,
  pool contents, or pool order changes seeded output and requires a
  major version bump plus regenerated conformance vectors.
- Pool order is part of the spec: data files are sorted, and
  `validate-data` checks them. Re-sorting or deduplicating a pool is
  a breaking change.
- Adding a locale or module does not change existing seeded output.
