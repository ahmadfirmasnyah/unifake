package io.github.ahmadfirmasnyah.unifake

import com.google.gson.JsonParser
import java.nio.file.Path
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Test

class KotlinInteropTest {
    @Test
    fun `Kotlin can use the same native seeded API`() {
        val library = Path.of(requireNotNull(System.getProperty("unifake.native.path")))
        val vectors = requireNotNull(javaClass.getResourceAsStream("/vectors.json"))
            .bufferedReader(Charsets.UTF_8).use { JsonParser.parseReader(it).asJsonObject }
        val faker = UniFake.load(library)
        val seed = vectors["seed"].asLong
        val locale = vectors["locale"].asString
        faker.newState(seed, locale).use { state ->
            val actual = JsonParser.parseString(state.generateJson("name_male", 5)).asJsonArray
            assertEquals(vectors["male_names_first_5"], actual)
        }
        val actual = JsonParser.parseString(faker.uniqueNamesJson(seed, locale, Gender.FEMALE, 5))
            .asJsonArray
        assertEquals(vectors["female_unique_names_first_5"], actual)
    }
}
