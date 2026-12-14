# Architecture

unifake is one monorepo with a strict dependency direction: everything
depends on the Rust core, the core depends on nothing.

```text
            ┌────────────────────────────────────────────┐
            │  bindings/python   bindings/node   ...     │  thin wrappers
            │  bindings/go       crates/unifake-ffi       │  (no logic)
            └──────────────────┬─────────────────────────┘
                               │ calls
            ┌──────────────────▼─────────────────────────┐
            │  crates/unifake  (Rust core)                │
            │  ┌────────┐ ┌────────┐ ┌────────────────┐  │
            │  │ person │ │address │ │ internet  ...  │  │  modules
            │  └───┬────┘ └───┬────┘ └───────┬────────┘  │
            │      └──────────┼──────────────┘           │
            │        rng · locale · error · data         │  foundations
            └──────────────────┬─────────────────────────┘
                               │ include_str! (generated copies)
            ┌──────────────────▼─────────────────────────┐
            │  data/locales/<code>/  (source of truth)   │
            │  person/ address/ ...  + PROVENANCE.md     │
            └────────────────────────────────────────────┘
```

## Layers

1. **Foundations** (`rng`, `locale`, `error`): deterministic RNG spec,
   locale registry, shared name-pool gender selector, typed errors. No generator logic.
2. **Data** (`data` module + `data/locales/`): embedded locale pools.
   Human-editable source at repo root; `cargo xtask sync-data` copies
   it into the crate so the published crate is self-contained.
3. **Modules** (`person`, later `address`, `internet`, ...): one
   directory per faker domain. A module owns its generator struct,
   return types, and unique-batch logic. Modules never import each
   other; shared needs go down into foundations.
4. **Bindings**: translation only — types, casing, error mapping.
   If a binding contains generation logic, it is a bug: seeded output
   would diverge between languages.

## Clean-architecture rules

- Core is `no_std + alloc`, **zero dependencies**, `unsafe` forbidden
  (only `unifake-ffi` may use it, kept tiny).
- No global state, no entropy, no clock, no hash-map iteration order
  in the core. Determinism is a feature; see DETERMINISM.md.
- Every generator: single-value form + batch form + `unique_*` form
  where uniqueness is meaningful, with typed exhaustion errors.
- One Cargo feature per locale (`locale-en-us`, ...) so Rust users
  ship only the data they enable. Bindings enable all locales.
- Public API changes are cross-language changes: update API.md,
  every binding, and conformance vectors in the same PR.
- Data changes require provenance + `cargo xtask validate-data`
  passing (counts, uniqueness, disjointness, sync).

## Why this shape

- **Maintenance**: adding a country = data directory + feature +
  registry entry. Adding a domain = sibling module. Neither touches
  existing modules.
- **Correctness**: uniqueness and determinism live in exactly one
  place and are tested at full scale in the core.
- **Reach**: the same core compiles to native (Rust/Python/Node),
  WASM (Go via wazero, browser later), and a C ABI for everything else.
