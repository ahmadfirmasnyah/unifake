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

## Complete Indonesian test addresses

Enable the opt-in dataset in your `Cargo.toml`:

```toml
[dependencies]
unifake = { version = "0.1.0", default-features = false, features = ["id-address-full"] }
```

Leave out `default-features = false` to keep all four default name locales.
The `id-address-full` feature enables `locale-id-id` automatically.

```rust
use unifake::{Faker, Locale};

let mut faker = Faker::with_locale(42, Locale::IdId);
let address = faker.address().indonesian_address().expect("id_ID locale");
println!("{}", address.full_address());
```

The region hierarchy covers provinces, regencies/cities, districts and
villages in the bundled [Indonesian snapshot](https://github.com/ahmadfirmasnyah/unifake/blob/main/docs/COUNTRY_COVERAGE.md).
Streets, house numbers, and RT/RW are synthetic. Postal codes come from a
reference dataset and are not independently verified for delivery.
This opt-in API is Rust-only; it does not change existing binding output.

Code is MIT OR Apache-2.0. Data attribution and derivation are in
`NOTICE` and `licenses/data/`.
