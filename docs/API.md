# API design (cross-language contract)

One conceptual API, idiomatic casing per language
(`unique_names` / `uniqueNames` / `UniqueNames`).

## Shape

```text
Faker(seed, locale)          # deterministic instance, no global state
  .seed(seed)                # restart the sequence
  .person()                  # module accessor
      .first_name(gender)
      .middle_name(gender)
      .last_name(gender)
      .name(gender)          # { first_name, middle_name, last_name, full_name }
      .names(gender, count)
      .unique_names(gender, count)   # uniqueness guarantee, typed error
      .unique_capacity(gender)
  .address() .internet() .phone() .company() .finance()
  .commerce() .datetime() .text() .string_id() .color() .geo()
  .schema() .random()        # MVP modules, same shape
  .animal() .food() .vehicle() .sports() .book() .music()
  .education() .health() .hardware() .cloud() .git() .hacker()
  .misc() .log()             # phase-2 breadth, same shape
```

## Rules

- **Seeds** are `u64`. JS bindings accept `bigint` (JS numbers lose
  precision above 2^53); string seeds are hashed with a documented,
  frozen algorithm when added.
- **Locales** are BCP-47-ish codes (`en_US`); parsing accepts
  `en-US`/`en-us`. Fallback chains (e.g. `id_ID` → `id` → `en_US`)
  must be documented per module, never silent.
- **Unique batches** never repeat values to fill a request. If the
  pool is too small, return a typed `PoolExhausted` error carrying
  pool name, requested, and available counts.
- **Errors** are typed in the core and mapped idiomatically:
  Python `ValueError`, JS `Error`, Go `error`, C `NULL` + last-error.
- **Return types** are plain data (structs/dicts/objects) with the
  same field names everywhere: `first_name`, `middle_name`,
  `last_name`, `full_name`.
- **Threading**: a `Faker` instance is single-threaded state.
  Document per binding; never hide a global lock.

## Shard/disjoint batches

`person().unique_names_shard(seed, gender, shard_index, shard_count)`
partitions the full-capacity unique batch for that seed by index.
Shards are pairwise disjoint in every column; their union is the
full batch. The result depends only on the explicit seed, so
parallel workers compute shards independently in any binding.

## Schema/relational

`schema().generate(tables)` builds records from field specs
(`Id`, `FullName`, `Email`, `ForeignKey(table)`, ...). Foreign keys
reference generated parent ids by construction; invalid references
return a typed `InvalidArgument` error.

## Sensitive data defaults

Emails use example.com/.org/.net, US phones use the reserved
555-01XX range, IPs use documentation ranges, cards use gateway
test prefixes (Luhn-valid), IBANs are test-format with valid
MOD-97 check digits. Nothing generated identifies a real person,
account, or wallet.

## Indonesian full-address fixtures (Rust, opt-in)

Enable Cargo feature `id-address-full`, set locale to `id_ID`, then use
`faker.address().indonesian_area()` for the administrative path or
`faker.address().indonesian_address()` for a formatted test address.

```rust
use unifake::{Faker, Locale};

let mut faker = Faker::with_locale(42, Locale::from_code("id_ID")?);
let address = faker.address().indonesian_address().expect("id_ID locale");
println!("{}", address.full_address());
println!("{}", address.area.administrative_code());
# Ok::<(), unifake::Error>(())
```

The four tiers and postcode are tied to one sampled village from a
versioned snapshot; the street/house number and RT/RW are fictional.
This is not suitable for delivery. The methods return `None` for other
locales without advancing the seed. Existing methods and default package
features are unchanged; non-Rust bindings do not yet expose these methods.
See [sources and limitations](../crates/unifake/data/id_ID/full_address/PROVENANCE.md).
