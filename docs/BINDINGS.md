# Bindings strategy

One Rust core, thin wrappers, identical seeded output everywhere.
Research summary: feasibility is high; Go distribution is the one
hard problem, solved with embedded WASM.

| Target | Mechanism | Distribution | Status |
|---|---|---|---|
| Rust | native crate | crates.io | working |
| Python | PyO3 + maturin, abi3 wheels | PyPI | working |
| Node.js | napi-rs native addon | npm + prebuilt platform packages (`optionalDependencies`) | working |
| Bun | same Node-API addon | same npm package | working, own CI job |
| Go | core → WASM, embedded, wazero runtime | Go module (`bindings/go/vX.Y.Z` tags) | working (embedded wasm) |
| C / others | `unifake-ffi` C ABI, batch JSON | headers + static/shared lib | working (JSON + state handles) |
| Java / Kotlin JVM | JNA calling the same Rust C ABI | Maven Central (candidate coordinate, not published) | release candidate; external native library required |
| PHP | PHP FFI calling the same Rust C ABI | Packagist via root Composer manifest (candidate, not published) | release candidate; FFI and external native library required |
| Future (Kotlin/Native, Swift, Dart, .NET, …) | C ABI first; UniFFI/Diplomat if demand appears | per ecosystem | planned |

## Rules for every binding

- No generation logic in the wrapper. Ever.
- Batch-first APIs (amortizes FFI/WASM call overhead, enables the
  unique guarantee).
- Map core errors idiomatically; keep pool/requested/available data.
- Run the conformance vectors (`conformance/vectors.json`) in CI.
- Lockstep versioning with the core: seeded identity is
  version-scoped, so all registries publish the same version.
  Go additionally needs `bindings/go/vX.Y.Z` tags (subdirectory
  module rule).

## Known sharp edges

- **Bun**: implements Node-API but napi-rs treats Bun CI as
  best-effort, so unifake runs its own Bun job. A WASI fallback build
  is the escape hatch if an addon gap appears.
- **Go**: cgo would break `CGO_ENABLED=0` and cross-compilation;
  a pure-Go port would duplicate logic and drift. WASM + wazero
  avoids both; mitigate call overhead with batch APIs and instance
  pooling.
- **Python**: abi3 wheels keep the matrix small (one wheel per
  platform for CPython ≥ 3.9).
- **JS seeds**: accept `bigint`; JS numbers cannot hold full u64.
