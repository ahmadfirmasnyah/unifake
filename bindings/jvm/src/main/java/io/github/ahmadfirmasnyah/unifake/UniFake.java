package io.github.ahmadfirmasnyah.unifake;

import com.sun.jna.Library;
import com.sun.jna.Native;
import com.sun.jna.Pointer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Objects;

/**
 * Java/Kotlin entry point for UniFake's native C ABI.
 *
 * <p>Output is a UTF-8 JSON array represented by a Java string. Seed bit
 * patterns are preserved across signed Java {@code long} and native {@code uint64_t}.
 */
public final class UniFake {
    private static final String UTF8 = StandardCharsets.UTF_8.name();
    private static final String VERSION = "0.1.0";
    private final NativeBridge nativeApi;

    private UniFake(NativeBridge nativeApi) {
        this.nativeApi = nativeApi;
    }

    /** Loads the shared library at an explicit, trusted local path. */
    public static UniFake load(Path library) {
        Path path = Objects.requireNonNull(library, "library").toAbsolutePath().normalize();
        if (!Files.isRegularFile(path)) {
            throw new IllegalArgumentException("UniFake shared library not found: " + path);
        }
        NativeBridge bridge = Native.load(
                path.toString(), NativeBridge.class, Map.of(Library.OPTION_STRING_ENCODING, UTF8));
        UniFake faker = new UniFake(bridge);
        String actual = faker.nativeVersion();
        if (!VERSION.equals(actual)) {
            throw new UnsatisfiedLinkError(
                    "UniFake JVM " + VERSION + " requires a matching native build, found: " + actual);
        }
        return faker;
    }

    /** Returns the native library version. */
    public String nativeVersion() {
        Pointer value = nativeApi.unifake_version();
        if (value == null) {
            throw new UnsatisfiedLinkError("UniFake shared library did not report a version");
        }
        return value.getString(0, UTF8);
    }

    /** Generates a fresh deterministic batch. A null locale selects {@code en_US}. */
    public String generateJson(long seed, String locale, String field, int count) {
        return readResult(nativeApi.unifake_generate_json(
                seed, locale(locale), field(field), size(count, "count")), "generate");
    }

    /** Generates one unique name batch, with uniqueness enforced by Rust. */
    public String uniqueNamesJson(long seed, String locale, Gender gender, int count) {
        return generateJson(seed, locale, Objects.requireNonNull(gender, "gender").uniqueField, count);
    }

    /** Generates a zero-based shard of the complete unique-name batch. */
    public String uniqueNamesShardJson(
            long seed, String locale, Gender gender, int shardIndex, int shardCount) {
        if (shardCount <= 0 || shardIndex < 0 || shardIndex >= shardCount) {
            throw new IllegalArgumentException("Require 0 <= shardIndex < shardCount");
        }
        return readResult(nativeApi.unifake_unique_names_shard_json(
                seed, locale(locale), Objects.requireNonNull(gender, "gender").nativeCode,
                size(shardIndex, "shardIndex"), size(shardCount, "shardCount")), "generate shard");
    }

    /** Starts an advancing seeded sequence tied to the calling platform thread. */
    public State newState(long seed, String locale) {
        Thread thread = Thread.currentThread();
        if (thread.isVirtual()) {
            throw new IllegalStateException("UniFake state requires a platform thread; use generateJson instead");
        }
        long handle = nativeApi.unifake_state_new(seed, locale(locale));
        if (handle == 0L) {
            throw error("create state");
        }
        return new State(thread, handle);
    }

    private static NativeBridge.SizeT size(int value, String label) {
        if (value < 0) {
            throw new IllegalArgumentException(label + " must not be negative");
        }
        return new NativeBridge.SizeT(value);
    }

    private static String locale(String locale) {
        return locale == null ? null : checkedString(locale, "locale");
    }

    private static String field(String field) {
        return checkedString(Objects.requireNonNull(field, "field"), "field");
    }

    private static String checkedString(String value, String label) {
        if (value.indexOf('\0') >= 0) {
            throw new IllegalArgumentException(label + " must not contain a NUL byte");
        }
        return value;
    }

    private String readResult(Pointer value, String operation) {
        if (value == null) {
            throw error(operation);
        }
        try {
            return value.getString(0, UTF8);
        } finally {
            nativeApi.unifake_string_free(value);
        }
    }

    private UniFakeException error(String operation) {
        Pointer message = nativeApi.unifake_last_error();
        return new UniFakeException("UniFake could not " + operation + ": "
                + (message == null ? "no native error detail" : message.getString(0, UTF8)));
    }

    /**
     * Mutable native state. Use and close it on the creating platform thread.
     * Prefer Java try-with-resources or Kotlin {@code use}.
     */
    public final class State implements AutoCloseable {
        private final Thread owner;
        private long handle;

        private State(Thread owner, long handle) {
            this.owner = owner;
            this.handle = handle;
        }

        /** Advances the state and returns a JSON batch. */
        public String generateJson(String field, int count) {
            return readResult(nativeApi.unifake_state_generate(
                    openHandle(), field(field), size(count, "count")), "generate from state");
        }

        /** Resets the seeded sequence, preserving its locale. */
        public void reseed(long seed) {
            if (nativeApi.unifake_state_seed(openHandle(), seed) != 0) {
                throw error("reseed state");
            }
        }

        /** Frees the native state. Repeated calls on the owner thread are safe. */
        @Override
        public void close() {
            requireOwner();
            if (handle != 0L) {
                if (nativeApi.unifake_state_free(handle) != 0) {
                    throw error("close state");
                }
                handle = 0L;
            }
        }

        private long openHandle() {
            requireOwner();
            if (handle == 0L) {
                throw new IllegalStateException("UniFake state is closed");
            }
            return handle;
        }

        private void requireOwner() {
            if (Thread.currentThread() != owner) {
                throw new IllegalStateException("UniFake state is confined to its creating platform thread");
            }
        }
    }
}
