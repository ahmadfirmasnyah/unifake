# UniFake for PHP (preview)

The PHP binding calls the same UniFake Rust generator through its C ABI. It
does not reimplement generation, data pools, sharding, or the PRNG. It
exposes the current C ABI field subset; it does not expose every Rust method.

## Requirements

- PHP 8.2+ on a 64-bit runtime, with the FFI extension and FFI calls allowed
  by the runtime configuration.
- A trusted shared library from the **same UniFake version**, built for the
  consumer's OS and CPU. Composer does not build or install the native
  library. Never pass a request-supplied path to `Library::load()`.
- For this preview, Linux x86-64 is the verified runtime. The macOS and
  Windows library filenames are `libunifake_ffi.dylib` and `unifake_ffi.dll`
  respectively; PHP loading on those platforms still needs testing.

Build from the repository root:

```sh
cargo build --locked --release -p unifake-ffi
composer install
php -d ffi.enable=1 bindings/php/tests/smoke.php "$PWD/target/release/libunifake_ffi.so"
```

The public Composer manifest is the one at the repository root. The manifest
in this directory is only for standalone development. The proposed coordinate
is `ahmadfirmasnyah/unifake`; it is not claimed or published from this preview.

## Example

```php
<?php

require __DIR__ . '/vendor/autoload.php';

use UniFake\Gender;
use UniFake\Library;

$library = Library::load(__DIR__ . '/target/release/libunifake_ffi.so');
$names = $library->batch(42, 'unique_names_female', 5, 'id_ID');

$faker = $library->faker(42, 'id_ID');
try {
    $one = $faker->generate('name_male')[0];
    $email = $faker->generate('email')[0];
} finally {
    $faker->close();
}

$partition = $library->uniqueNamesShard(42, Gender::Female, 0, 2, 'id_ID');
```

- `batch()` starts a fresh generator for every call; a `Faker` advances its
  sequence between calls and supports `reseed()`. The signed PHP integer
  carries the seed's full 64-bit pattern: for example, `-1` represents the
  unsigned value 18446744073709551615. Do not pass large decimal seeds as
  floats.
- Name fields and `address` return associative arrays. Other fields return
  strings. See the `unifake_generate_json` declaration in the [C header](../../crates/unifake-ffi/include/unifake.h).
  Treat output as synthetic data for fixtures and testing.
- Close each stateful generator on its creating thread. Cloning and
  serialization are unsupported. Native errors become `UniFake\NativeException`.
- The CLI example enables FFI for one trusted command. In production, use an
  isolated runtime that already explicitly permits FFI. Do not relax shared
  hosting or PHP-FPM policy globally just to use this library.
