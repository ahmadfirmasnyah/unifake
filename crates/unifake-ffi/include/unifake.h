/* unifake C ABI. Keep in sync with crates/unifake-ffi/src/lib.rs.
 * (cbindgen generation is on the roadmap; see docs/BINDINGS.md.) */
#ifndef UNIFAKE_H
#define UNIFAKE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Library version string, e.g. "0.1.0". Static; do not free. */
const char *unifake_version(void);

/* Last error message on this thread, or NULL. Do not free.
 * Invalidated by the next unifake call on this thread. */
const char *unifake_last_error(void);

/*
 * Generate `count` unique person names as a JSON array:
 *   [{"first_name":"...","middle_name":"...","last_name":"..."}, ...]
 * gender: 0 = male, 1 = female. Default locale (en_US).
 * Returns a heap string freed with unifake_string_free(), or NULL on
 * error (see unifake_last_error()).
 */
char *unifake_person_unique_names_json(uint64_t seed, int32_t gender,
                                      size_t count);

/*
 * Generate `count` values for `field` as a JSON array, from a fresh
 * faker seeded with `seed`. `locale` is "en_US" / "id_ID" or NULL
 * for en_US.
 *
 * Fields (name_*, unique_names_*, and address elements are JSON
 * objects; everything else is a JSON string):
 *   name_male, name_female, unique_names_male, unique_names_female,
 *   address, email, username, url, ipv4, phone, company, job, iban,
 *   credit_card, product, price, date, sentence, uuid, color,
 *   animal, dish, vehicle, sport, city, country
 * Aliases: phone_number, company_name, job_title,
 * credit_card_number, product_name, hex_color.
 *
 * unique_names_* is one unique batch of `count` names.
 * Returns a heap string freed with unifake_string_free(), or NULL on
 * error (see unifake_last_error()).
 */
char *unifake_generate_json(uint64_t seed, const char *locale,
                            const char *field, size_t count);

/*
 * One disjoint shard of the full-capacity unique-names batch as a
 * JSON array of name objects. Depends only on
 * (seed, locale, gender, shard_index, shard_count); shards of the
 * same seed are pairwise disjoint in every column.
 * gender: 0 = male, 1 = female. locale may be NULL (en_US).
 * Returns a heap string freed with unifake_string_free(), or NULL on
 * error (see unifake_last_error()).
 */
char *unifake_unique_names_shard_json(uint64_t seed, const char *locale,
                                      int32_t gender, size_t shard_index,
                                      size_t shard_count);

/*
 * Stateful faker handles: the RNG sequence advances across calls
 * exactly like a Rust Faker. Handles are thread-local (in WASM, per
 * instance): use and free a handle where it was created.
 *
 * unifake_state_new returns a non-zero handle, or 0 on error.
 * locale may be NULL (en_US).
 */
uint64_t unifake_state_new(uint64_t seed, const char *locale);

/*
 * Generate `count` values for `field` (see unifake_generate_json)
 * from the faker behind `handle`, advancing its sequence.
 * Returns a heap string freed with unifake_string_free(), or NULL on
 * error (see unifake_last_error()).
 */
char *unifake_state_generate(uint64_t handle, const char *field,
                             size_t count);

/* Reset the handle's sequence to `seed` (locale kept).
 * Returns 0 on success, -1 on error. */
int32_t unifake_state_seed(uint64_t handle, uint64_t seed);

/* Free the faker behind `handle`. Returns 0 on success, -1 if the
 * handle is unknown or already freed. */
int32_t unifake_state_free(uint64_t handle);

/*
 * Allocate `len` bytes for host-written input strings (WASM hosts).
 * Returns NULL for len == 0 or on allocation failure. Release with
 * unifake_dealloc() using the same len.
 */
uint8_t *unifake_alloc(size_t len);

/* Release memory from unifake_alloc(). NULL is a no-op. */
void unifake_dealloc(uint8_t *ptr, size_t len);

/* Free a string returned by unifake. NULL is a no-op. */
void unifake_string_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* UNIFAKE_H */
