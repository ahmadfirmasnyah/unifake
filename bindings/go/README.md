# unifake for Go

Deterministic fake-data generation with guaranteed-unique batches.
The Rust core is compiled to WebAssembly (`unifake.wasm`, embedded
with `go:embed`) and executed via
[wazero](https://github.com/tetratelabs/wazero) — pure Go from the
user's side: no cgo, `CGO_ENABLED=0` and cross-compilation keep
working, `go get` just works. Requires Go 1.22+.

The same seed and locale produce the same sequence as the Rust,
Python, and Node/Bun bindings (`../../conformance/vectors.json` is
the contract; the test suite checks it exactly). Supported locales:
`en_US` and `id_ID`.

```go
package main

import (
	"fmt"
	"log"

	"github.com/ahmadfirmasnyah/unifake/bindings/go"
)

func main() {
	faker, err := unifake.New(42, "en_US")
	if err != nil {
		log.Fatal(err)
	}
	defer faker.Close()

	name, _ := faker.Name(unifake.Female)
	fmt.Println(name.FullName())

	address, _ := faker.Address()
	fmt.Println(address.FullAddress)

	email, _ := faker.Email()
	fmt.Println(email)

	// FN/MN/LN each unique and disjoint across columns and genders.
	// Errors instead of repeating when count exceeds capacity (3000).
	batch, err := faker.UniqueNames(unifake.Male, 3000)
	fmt.Println(len(batch), err)

	// Parallel generation: disjoint shards of the full unique batch.
	// Depends only on the seed, not on the faker's sequence.
	shard, _ := faker.UniqueNamesShard(unifake.Male, 0, 4, 42)
	fmt.Println(len(shard))

	// Generic dispatch by field name.
	value, _ := faker.Generate("iban")
	fmt.Println(value)
}
```

## API notes

- `New(seed, locale)` — locale `""` means `en_US`; `en-US`/`id-ID`
  spellings are accepted. Unknown locales return an error.
- `Seed(seed)` resets the sequence, keeping the locale.
- Methods return `(value, error)`: `Name`, `UniqueNames`,
  `UniqueNamesShard`, `Address`, `Email`, `Username`, `URL`,
  `IPv4`, `PhoneNumber`, `CompanyName`, `JobTitle`, `IBAN`,
  `CreditCardNumber`, `ProductName`, `Price`, `Date`, `Sentence`,
  `UUID`, `HexColor`, `Animal`, `Dish`, `Vehicle`, `Sport`, `City`,
  `Country`, `Generate(field)`, `Version`.
- `Generate` fields: `name_male`, `name_female`,
  `unique_names_male`, `unique_names_female`, `address`, `email`,
  `username`, `url`, `ipv4`, `phone`, `company`, `job`, `iban`,
  `credit_card`, `product`, `price`, `date`, `sentence`, `uuid`,
  `color`, `animal`, `dish`, `vehicle`, `sport`, `city`, `country`
  (aliases: `phone_number`, `company_name`, `job_title`,
  `credit_card_number`, `product_name`, `hex_color`). Object fields
  flatten: `address` returns the full address, `name_*` returns
  "First Middle Last".
- A `Faker` is safe for concurrent use (calls are serialized), but
  the sequence then depends on call order. Use one Faker per
  goroutine, or `UniqueNamesShard`, for reproducible parallel work.
- `Close()` releases the WASM instance and is idempotent; later
  calls return `ErrClosed`.

## Rebuilding the embedded WASM

`unifake.wasm` is built from `crates/unifake-ffi` and committed so
`go get` works without a Rust toolchain. After changing the Rust
core or FFI, rebuild and re-test:

```sh
rustup target add wasm32-wasip1   # once
./build_wasm.sh
go test ./...
```

Module path is `github.com/ahmadfirmasnyah/unifake/bindings/go`;
releases tag `bindings/go/vX.Y.Z` in addition to
the repo-wide `vX.Y.Z` (Go subdirectory module rule).
