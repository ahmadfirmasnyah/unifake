package io.github.ahmadfirmasnyah.unifake;

import static org.junit.jupiter.api.Assertions.*;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.Objects;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.FutureTask;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

final class UniFakeTest {
    private static UniFake faker;
    private static JsonObject vectors;

    @BeforeAll
    static void setup() throws Exception {
        faker = UniFake.load(Path.of(Objects.requireNonNull(
                System.getProperty("unifake.native.path"), "Pass -Dunifake.native.path=<shared library>")));
        try (var source = new InputStreamReader(Objects.requireNonNull(
                UniFakeTest.class.getResourceAsStream("/vectors.json")), StandardCharsets.UTF_8)) {
            vectors = JsonParser.parseReader(source).getAsJsonObject();
        }
    }

    @Test
    void statelessMatchesRustConformance() {
        long seed = vectors.get("seed").getAsLong();
        String locale = vectors.get("locale").getAsString();
        assertEquals(vectors.get("version").getAsString(), faker.nativeVersion());
        assertEquals(vectors.getAsJsonArray("male_names_first_5"),
                json(faker.generateJson(seed, locale, "name_male", 5)));
        assertEquals(new JsonArray(), json(faker.generateJson(seed, locale, "name_male", 0)));
    }

    @Test
    void statefulModuleSequenceMatchesRustConformance() {
        var expected = vectors.getAsJsonObject("module_samples_seed_42");
        var fields = new String[]{
            "address", "email", "username", "phone", "company", "job_title", "iban", "credit_card",
            "product", "date", "sentence", "uuid", "color", "animal", "dish"
        };
        try (var state = faker.newState(vectors.get("seed").getAsLong(),
                vectors.get("locale").getAsString())) {
            for (String field : fields) {
                var actual = json(state.generateJson(field, 1)).get(0);
                if (field.equals("address")) {
                    actual = actual.getAsJsonObject().get("full_address");
                }
                assertEquals(expected.get(field), actual, field);
            }
        }
    }

    @Test
    void uniqueBatchMatchesRustConformance() {
        assertEquals(vectors.getAsJsonArray("female_unique_names_first_5"),
                json(faker.uniqueNamesJson(vectors.get("seed").getAsLong(), null, Gender.FEMALE, 5)));
    }

    @Test
    void shardsPartitionAllUniqueNames() {
        var names = new HashSet<String>();
        int total = 0;
        for (int index = 0; index < 3; index++) {
            var batch = json(faker.uniqueNamesShardJson(42L, "id_ID", Gender.FEMALE, index, 3));
            total += batch.size();
            for (var value : batch) {
                var name = value.getAsJsonObject();
                for (String column : new String[]{"first_name", "middle_name", "last_name"}) {
                    assertTrue(names.add(name.get(column).getAsString()), "Duplicate name component");
                }
            }
        }
        assertEquals(3000, total);
    }

    @Test
    void passesAllSeedBitsAndResetsSequence() {
        // -1 is the Java bit pattern for unsigned Rust u64::MAX.
        long seed = -1L;
        var expected = json(faker.generateJson(seed, "de_DE", "name_male", 5));
        try (var state = faker.newState(seed, "de_DE")) {
            for (int i = 0; i < 5; i++) {
                assertEquals(expected.get(i), json(state.generateJson("name_male", 1)).get(0));
            }
            state.reseed(seed);
            assertEquals(expected, json(state.generateJson("name_male", 5)));
        }
    }

    @Test
    void handlesOnlyLiveOnOwnerPlatformThread() throws Exception {
        var state = faker.newState(42L, null);
        try (state) {
            var foreign = new FutureTask<>(state::close, true);
            Thread.ofPlatform().start(foreign);
            var crossThread = assertThrows(ExecutionException.class, foreign::get);
            assertInstanceOf(IllegalStateException.class, crossThread.getCause());
            assertEquals(1, json(state.generateJson("email", 1)).size());
        }
        state.close();
        assertThrows(IllegalStateException.class, () -> state.generateJson("email", 1));
        var virtual = new FutureTask<>(() -> faker.newState(42L, null));
        Thread.ofVirtual().start(virtual);
        var virtualThread = assertThrows(ExecutionException.class, virtual::get);
        assertInstanceOf(IllegalStateException.class, virtualThread.getCause());
        var virtualStateless = new FutureTask<>(() -> faker.generateJson(42L, null, "email", 1));
        Thread.ofVirtual().start(virtualStateless);
        assertEquals(faker.generateJson(42L, null, "email", 1), virtualStateless.get());
    }

    @Test
    void reportsNativeAndArgumentErrorsWithoutTruncation() {
        assertThrows(UniFakeException.class, () -> faker.generateJson(42L, null, "missing", 1));
        assertThrows(UniFakeException.class, () -> faker.generateJson(42L, "xx_ZZ", "name_male", 1));
        assertThrows(UniFakeException.class, () -> faker.uniqueNamesJson(42L, null, Gender.FEMALE, 3001));
        assertThrows(IllegalArgumentException.class, () -> faker.generateJson(42L, null, "email\0ignore", 1));
        assertThrows(IllegalArgumentException.class, () -> faker.generateJson(42L, null, "email", -1));
        assertThrows(IllegalArgumentException.class,
                () -> faker.uniqueNamesShardJson(42L, null, Gender.MALE, 1, 1));
    }

    private static JsonArray json(String input) {
        return JsonParser.parseString(input).getAsJsonArray();
    }
}
