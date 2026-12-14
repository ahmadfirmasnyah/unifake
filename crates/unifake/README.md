# UniFake for Rust

A deterministic Rust test-data generator with locale-specific, disjoint name
pools and version-scoped seeded output. The core supports `no_std` with
`alloc` and has no third-party dependencies.

```rust
use unifake::{Faker, Gender};

let mut faker = Faker::new(42);
let people = faker.person().unique_names(Gender::Female, 10)?;
# Ok::<(), unifake::Error>(())
```

All four person locales are enabled by default. Select the desired Cargo
features to reduce the embedded dataset in your binary. See the
[repository documentation](https://github.com/ahmadfirmasnyah/unifake) for
the API and determinism guarantees. Use the library for synthetic test data,
not real identity or payment data.

Code is MIT OR Apache-2.0. Data attribution and derivation are in
`NOTICE` and `licenses/data/`.
