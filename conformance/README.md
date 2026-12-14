# Conformance vectors

`vectors.json` pins seed → output for the current version.
Every binding (Python, Node/Bun, Go, C) must reproduce these
exactly in its test suite; that is how cross-language determinism
is enforced in CI.

Regenerate after any intentional seeded-output change (major
version bump required, see docs/DETERMINISM.md):

```bash
cargo run -p unifake --example conformance > conformance/vectors.json
```
