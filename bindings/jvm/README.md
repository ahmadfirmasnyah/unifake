# UniFake for Java and Kotlin/JVM

A single Java 21+ library for Java and Kotlin/JVM. It calls the existing Rust
C ABI through JNA: seed handling, locale data, and generation stay in Rust.
Results are JSON arrays with the same fields and deterministic sequences as the
native API. The binding does not implement the full Rust API.

**Preview only.** The proposed Maven coordinate
`io.github.ahmadfirmasnyah:unifake:0.1.0` has not been claimed or published.
Android and Kotlin/Native are not supported. This package does not embed or
download UniFake native binaries; pair the JAR with the shared library built from
the same version, for the host OS and CPU. Local verification uses Linux x86-64.

## Build and test

From the repository root, with Rust, JDK 21+, and Maven 3.9+:

```sh
cargo build --locked -p unifake-ffi
mvn -f bindings/jvm/pom.xml -Dunifake.native.path="$PWD/target/debug/libunifake_ffi.so" clean verify
```

Use `libunifake_ffi.dylib` on macOS or `unifake_ffi.dll` on Windows, with
the correct absolute path for the build. This is a platform naming convention,
not a claim that those platforms have been tested. For an optimized shared
library, add `--release` and use `target/release`. Maven produces standard,
sources, and Javadoc JARs; only JNA is a runtime dependency.

## Java

```java
import io.github.ahmadfirmasnyah.unifake.Gender;
import io.github.ahmadfirmasnyah.unifake.UniFake;
import java.nio.file.Path;

var faker = UniFake.load(Path.of("/path/to/libunifake_ffi.so"));
String names = faker.uniqueNamesJson(42L, "id_ID", Gender.FEMALE, 3);
try (var state = faker.newState(42L, "en_US")) {
    String emails = state.generateJson("email", 2);
    state.reseed(42L); // Reproduce that sequence.
}
```

## Kotlin/JVM

```kotlin
import io.github.ahmadfirmasnyah.unifake.UniFake
import java.nio.file.Path

val faker = UniFake.load(Path.of("/path/to/libunifake_ffi.so"))
val addresses = faker.generateJson(42L, "id_ID", "address", 2)
faker.newState(42L, "en_US").use { state ->
    println(state.generateJson("name_male", 2))
}
```

For a Rust unsigned 64-bit seed above Java's maximum signed `long`, use
`Long.parseUnsignedLong("18446744073709551615")` or the Kotlin bit-preserving
conversion `ULong.MAX_VALUE.toLong()`.

A null locale selects `en_US`. The four built-in person locales are `en_US`,
`id_ID`, `de_DE`, and `es_ES`; other fields can fall back to English where
locale-specific data is not provided. The supported field keys and output
shapes are listed in the [C header](../../crates/unifake-ffi/include/unifake.h).
Native errors become `UniFakeException`. The binding copies and frees result
strings before returning them; caller code never owns native string pointers.

State handles are **platform-thread confined**, including their cleanup;
do not move them between executor threads or coroutine dispatchers.
A Java virtual thread may call the stateless API, but cannot own state.

## Before a Maven Central release

Verify access to the proposed namespace, confirm maintainer metadata, select
the supported OS/CPU matrix, test each runtime with same-version native builds,
and configure signing and Central publishing. Never commit signing keys or
registry credentials. The Maven build above does not publish anything.
