//! C ABI for unifake.
//!
//! Design rules (see `docs/BINDINGS.md`):
//! - Batch-first: one call generates many values, returned as JSON.
//! - Strings returned to the caller are freed with
//!   [`unifake_string_free`]; never free them with the host allocator.
//! - Errors return `NULL` (or `0` / `-1` for handle/status returns)
//!   and set a thread-local message readable via
//!   [`unifake_last_error`].
//! - No panics cross the boundary.
//!
//! Two shapes of API:
//! - Stateless batch calls ([`unifake_generate_json`],
//!   [`unifake_unique_names_shard_json`],
//!   [`unifake_person_unique_names_json`]): a fresh faker is created
//!   from `seed` for every call.
//! - Stateful handles ([`unifake_state_new`],
//!   [`unifake_state_generate`], [`unifake_state_seed`],
//!   [`unifake_state_free`]): a faker lives behind an opaque handle
//!   and its RNG sequence advances across calls exactly like a Rust
//!   `Faker`. This is what the Go/wazero binding uses so that a
//!   sequence of method calls reproduces the Rust conformance
//!   vectors. Handles are thread-local: a handle must be used and
//!   freed on the thread (or WASM instance) that created it.
//!
//! Hosts without direct access to guest memory ownership (WASM)
//! write input strings into guest memory obtained from
//! [`unifake_alloc`] and release it with [`unifake_dealloc`].
//!
//! Field names accepted by the generate functions (each call returns
//! a JSON array with `count` elements; `name_*`, `unique_names_*`,
//! and `address` elements are JSON objects, everything else is a
//! JSON string):
//!
//! `name_male`, `name_female`, `unique_names_male`,
//! `unique_names_female`, `address`, `email`, `username`, `url`,
//! `ipv4`, `phone`, `company`, `job`, `iban`, `credit_card`,
//! `product`, `price`, `date`, `sentence`, `uuid`, `color`,
//! `animal`, `dish`, `vehicle`, `sport`, `city`, `country`.
//!
//! Aliases: `phone_number`, `company_name`, `job_title`,
//! `credit_card_number`, `product_name`, `hex_color`.
//!
//! Field semantics match the conformance vectors: `address` is the
//! structured address record (including `full_address`), `product`
//! is `commerce().product_name()`, `price` is
//! `commerce().price(100, 100_000)` cents, `date` is an ISO
//! `YYYY-MM-DD` date, `sentence` is `text().sentence(5)`, `color`
//! is `color().hex_color()`, `city` is `address().city()`, and
//! `country` is `geo().country().name`.
//! `unique_names_*` performs one unique batch of `count` names
//! (it is not `count` independent batches).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{c_char, CStr, CString};
use unifake::{Faker, Gender, Locale};

/// Upper bound on `count` for one generate call, so a bogus count
/// cannot force an unbounded allocation.
const MAX_COUNT: usize = 1_000_000;

thread_local! {
    static LAST_ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
    static STATES: RefCell<HashMap<u64, Faker>> = RefCell::new(HashMap::new());
    static NEXT_HANDLE: Cell<u64> = const { Cell::new(1) };
}

fn set_error(message: String) {
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = CString::new(message).ok();
    });
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn name_json(n: &unifake::PersonName) -> String {
    format!(
        "{{\"first_name\":\"{}\",\"middle_name\":\"{}\",\"last_name\":\"{}\"}}",
        json_escape(&n.first_name),
        json_escape(&n.middle_name),
        json_escape(&n.last_name),
    )
}

fn address_json(a: &unifake::AddressRecord) -> String {
    format!(
        "{{\"street_address\":\"{}\",\"city\":\"{}\",\"state\":\"{}\",\
         \"postal_code\":\"{}\",\"country\":\"{}\",\"country_code\":\"{}\",\
         \"latitude\":{:.6},\"longitude\":{:.6},\"full_address\":\"{}\"}}",
        json_escape(&a.street_address),
        json_escape(&a.city),
        json_escape(&a.state),
        json_escape(&a.postal_code),
        json_escape(&a.country),
        json_escape(&a.country_code),
        a.latitude,
        a.longitude,
        json_escape(&a.full_address()),
    )
}

/// One scalar (string) field value, or `None` if `field` is not a
/// scalar field.
fn generate_scalar(faker: &mut Faker, field: &str) -> Option<String> {
    Some(match field {
        "email" => faker.internet().email(),
        "username" => faker.internet().username(),
        "url" => faker.internet().url(),
        "ipv4" => faker.internet().ipv4(),
        "phone" | "phone_number" => faker.phone().phone_number(),
        "company" | "company_name" => faker.company().company_name(),
        "job" | "job_title" => faker.company().job_title(),
        "iban" => faker.finance().iban(),
        "credit_card" | "credit_card_number" => faker.finance().credit_card_number(),
        "product" | "product_name" => faker.commerce().product_name(),
        "price" => faker.commerce().price(100, 100_000),
        "date" => faker.datetime().date().to_string_iso(),
        "sentence" => faker.text().sentence(5),
        "uuid" => faker.string_id().uuid(),
        "color" | "hex_color" => faker.color().hex_color(),
        "animal" => faker.animal().animal().to_string(),
        "dish" => faker.food().dish().to_string(),
        "vehicle" => faker.vehicle().vehicle(),
        "sport" => faker.sports().sport().to_string(),
        "city" => faker.address().city(),
        "country" => faker.geo().country().name.to_string(),
        _ => return None,
    })
}

const FIELD_LIST: &str = "name_male, name_female, unique_names_male, \
    unique_names_female, address, email, username, url, ipv4, phone, \
    company, job, iban, credit_card, product, price, date, sentence, \
    uuid, color, animal, dish, vehicle, sport, city, country";

/// Generate `count` values for `field` from `faker` as a JSON array
/// string, advancing the faker's sequence like the equivalent Rust
/// calls.
fn generate_values(faker: &mut Faker, field: &str, count: usize) -> Result<String, String> {
    if count > MAX_COUNT {
        return Err(format!("count {count} exceeds maximum {MAX_COUNT}"));
    }
    let elements: Vec<String> = match field {
        "name_male" | "name_female" => {
            let gender = if field == "name_male" {
                Gender::Male
            } else {
                Gender::Female
            };
            (0..count)
                .map(|_| name_json(&faker.person().name(gender)))
                .collect()
        }
        "unique_names_male" | "unique_names_female" => {
            let gender = if field == "unique_names_male" {
                Gender::Male
            } else {
                Gender::Female
            };
            faker
                .person()
                .unique_names(gender, count)
                .map_err(|e| e.to_string())?
                .iter()
                .map(name_json)
                .collect()
        }
        "address" => (0..count)
            .map(|_| address_json(&faker.address().address()))
            .collect(),
        _ => {
            // Probe once so an unknown field errors even for count 0
            // without consuming the sequence for a known field.
            let mut values = Vec::with_capacity(count);
            for _ in 0..count {
                match generate_scalar(faker, field) {
                    Some(value) => values.push(format!("\"{}\"", json_escape(&value))),
                    None => {
                        return Err(format!(
                            "unknown field: {field:?} (expected one of: {FIELD_LIST})"
                        ))
                    }
                }
            }
            if count == 0 {
                // Validate the field name without advancing the RNG:
                // a throwaway faker tells us whether the field exists.
                let mut probe = Faker::new(0);
                if generate_scalar(&mut probe, field).is_none() {
                    return Err(format!(
                        "unknown field: {field:?} (expected one of: {FIELD_LIST})"
                    ));
                }
            }
            values
        }
    };
    Ok(format!("[{}]", elements.join(",")))
}

/// Read a required NUL-terminated UTF-8 string argument.
///
/// # Safety
/// `ptr` must be NULL or point to a valid NUL-terminated string.
unsafe fn read_c_str(ptr: *const c_char, arg: &str) -> Result<String, String> {
    if ptr.is_null() {
        return Err(format!("{arg} must not be NULL"));
    }
    // SAFETY: caller guarantees a valid NUL-terminated string.
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map(str::to_string)
        .map_err(|_| format!("{arg} is not valid UTF-8"))
}

/// Parse an optional locale argument: NULL means `en_US`.
///
/// # Safety
/// `ptr` must be NULL or point to a valid NUL-terminated string.
unsafe fn parse_locale(ptr: *const c_char) -> Result<Locale, String> {
    if ptr.is_null() {
        return Ok(Locale::default());
    }
    // SAFETY: caller guarantees a valid NUL-terminated string.
    let code = unsafe { read_c_str(ptr, "locale") }?;
    if code.is_empty() {
        return Ok(Locale::default());
    }
    Locale::from_code(&code).map_err(|e| e.to_string())
}

fn parse_gender(gender: i32) -> Result<Gender, String> {
    match gender {
        0 => Ok(Gender::Male),
        1 => Ok(Gender::Female),
        other => Err(format!("invalid gender code: {other} (0=male, 1=female)")),
    }
}

/// Turn a `Result<String, String>` into the C return convention:
/// heap JSON string, or NULL with [`unifake_last_error`] set.
fn into_c_json(result: Result<String, String>) -> *mut c_char {
    match result {
        Ok(json) => match CString::new(json) {
            Ok(s) => s.into_raw(),
            Err(e) => {
                set_error(e.to_string());
                std::ptr::null_mut()
            }
        },
        Err(message) => {
            set_error(message);
            std::ptr::null_mut()
        }
    }
}

/// Run `f`, converting a panic into NULL + last error instead of
/// unwinding across the boundary. (On `wasm32-wasip1` a panic traps
/// regardless; the guard protects native callers.)
fn guarded(f: impl FnOnce() -> *mut c_char) -> *mut c_char {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(ptr) => ptr,
        Err(_) => {
            set_error("unifake: internal panic".to_string());
            std::ptr::null_mut()
        }
    }
}

/// Library version string, e.g. `"0.1.0"`. Static; do not free.
///
/// # Safety
/// Returns a pointer to a static NUL-terminated string.
#[no_mangle]
pub extern "C" fn unifake_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

/// Last error message on this thread, or `NULL` if none.
/// The pointer is invalidated by the next unifake call on this thread.
///
/// # Safety
/// Caller must not free or write through the returned pointer.
#[no_mangle]
pub extern "C" fn unifake_last_error() -> *const c_char {
    LAST_ERROR.with(|slot| {
        slot.borrow()
            .as_ref()
            .map_or(std::ptr::null(), |s| s.as_ptr())
    })
}

/// Generate `count` unique person names as a JSON array:
/// `[{"first_name":"...","middle_name":"...","last_name":"..."}, ...]`
/// in the default locale (`en_US`).
///
/// `gender`: 0 = male, 1 = female.
///
/// Returns a heap string the caller frees with [`unifake_string_free`],
/// or `NULL` on error (see [`unifake_last_error`]).
///
/// # Safety
/// No pointer arguments; safe to call with any values.
#[no_mangle]
pub unsafe extern "C" fn unifake_person_unique_names_json(
    seed: u64,
    gender: i32,
    count: usize,
) -> *mut c_char {
    guarded(|| {
        let field = match parse_gender(gender) {
            Ok(Gender::Male) => "unique_names_male",
            Ok(Gender::Female) => "unique_names_female",
            Err(message) => return into_c_json(Err(message)),
        };
        let mut faker = Faker::new(seed);
        into_c_json(generate_values(&mut faker, field, count))
    })
}

/// Generate `count` values for `field` as a JSON array, from a fresh
/// faker seeded with `seed`. See the crate docs for the field list.
///
/// `locale` is a locale code such as `"en_US"` or `"id_ID"`, or
/// `NULL` for `en_US`.
///
/// Returns a heap string the caller frees with [`unifake_string_free`],
/// or `NULL` on error (see [`unifake_last_error`]).
///
/// # Safety
/// `locale` must be `NULL` or a valid NUL-terminated UTF-8 string;
/// `field` must be a valid NUL-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn unifake_generate_json(
    seed: u64,
    locale: *const c_char,
    field: *const c_char,
    count: usize,
) -> *mut c_char {
    guarded(|| {
        // SAFETY: caller guarantees valid C strings (see above).
        let result = unsafe {
            parse_locale(locale).and_then(|locale| {
                read_c_str(field, "field").and_then(|field| {
                    let mut faker = Faker::with_locale(seed, locale);
                    generate_values(&mut faker, &field, count)
                })
            })
        };
        into_c_json(result)
    })
}

/// Generate one disjoint shard of the full-capacity unique-names
/// batch as a JSON array of name objects. The result depends only
/// on `(seed, locale, gender, shard_index, shard_count)`; shards of
/// the same seed are pairwise disjoint in every column.
///
/// `gender`: 0 = male, 1 = female. `locale` may be `NULL` (`en_US`).
///
/// Returns a heap string the caller frees with [`unifake_string_free`],
/// or `NULL` on error (see [`unifake_last_error`]).
///
/// # Safety
/// `locale` must be `NULL` or a valid NUL-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn unifake_unique_names_shard_json(
    seed: u64,
    locale: *const c_char,
    gender: i32,
    shard_index: usize,
    shard_count: usize,
) -> *mut c_char {
    guarded(|| {
        // SAFETY: caller guarantees a valid C string (see above).
        let result = unsafe { parse_locale(locale) }.and_then(|locale| {
            parse_gender(gender).and_then(|gender| {
                let mut faker = Faker::with_locale(seed, locale);
                faker
                    .person()
                    .unique_names_shard(seed, gender, shard_index, shard_count)
                    .map(|names| {
                        let elements: Vec<String> = names.iter().map(name_json).collect();
                        format!("[{}]", elements.join(","))
                    })
                    .map_err(|e| e.to_string())
            })
        });
        into_c_json(result)
    })
}

/// Create a stateful faker handle seeded with `seed` for `locale`
/// (`NULL` = `en_US`). Returns a non-zero handle, or `0` on error
/// (see [`unifake_last_error`]). Free it with [`unifake_state_free`].
///
/// # Safety
/// `locale` must be `NULL` or a valid NUL-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn unifake_state_new(seed: u64, locale: *const c_char) -> u64 {
    // SAFETY: caller guarantees a valid C string (see above).
    let locale = match unsafe { parse_locale(locale) } {
        Ok(locale) => locale,
        Err(message) => {
            set_error(message);
            return 0;
        }
    };
    let handle = NEXT_HANDLE.with(|next| {
        let handle = next.get();
        next.set(handle.wrapping_add(1).max(1));
        handle
    });
    STATES.with(|states| {
        states
            .borrow_mut()
            .insert(handle, Faker::with_locale(seed, locale));
    });
    handle
}

/// Generate `count` values for `field` from the faker behind
/// `handle` as a JSON array, advancing its sequence. See the crate
/// docs for the field list.
///
/// Returns a heap string the caller frees with [`unifake_string_free`],
/// or `NULL` on error (see [`unifake_last_error`]).
///
/// # Safety
/// `field` must be a valid NUL-terminated UTF-8 string. `handle`
/// must come from [`unifake_state_new`] on this thread and not yet
/// be freed.
#[no_mangle]
pub unsafe extern "C" fn unifake_state_generate(
    handle: u64,
    field: *const c_char,
    count: usize,
) -> *mut c_char {
    guarded(|| {
        // SAFETY: caller guarantees a valid C string (see above).
        let field = match unsafe { read_c_str(field, "field") } {
            Ok(field) => field,
            Err(message) => return into_c_json(Err(message)),
        };
        let result = STATES.with(|states| {
            let mut states = states.borrow_mut();
            match states.get_mut(&handle) {
                Some(faker) => generate_values(faker, &field, count),
                None => Err(format!("invalid or freed state handle: {handle}")),
            }
        });
        into_c_json(result)
    })
}

/// Reset the sequence of the faker behind `handle` to `seed`
/// (locale is kept). Returns `0` on success, `-1` on error
/// (see [`unifake_last_error`]).
///
/// # Safety
/// `handle` must come from [`unifake_state_new`] on this thread and
/// not yet be freed.
#[no_mangle]
pub unsafe extern "C" fn unifake_state_seed(handle: u64, seed: u64) -> i32 {
    let ok = STATES.with(|states| {
        let mut states = states.borrow_mut();
        match states.get_mut(&handle) {
            Some(faker) => {
                faker.seed(seed);
                true
            }
            None => false,
        }
    });
    if ok {
        0
    } else {
        set_error(format!("invalid or freed state handle: {handle}"));
        -1
    }
}

/// Free the faker behind `handle`. Returns `0` on success, `-1` if
/// the handle is unknown or already freed.
///
/// # Safety
/// `handle` must come from [`unifake_state_new`] on this thread.
#[no_mangle]
pub unsafe extern "C" fn unifake_state_free(handle: u64) -> i32 {
    let removed = STATES.with(|states| states.borrow_mut().remove(&handle).is_some());
    if removed {
        0
    } else {
        set_error(format!("invalid or freed state handle: {handle}"));
        -1
    }
}

/// Allocate `len` bytes of guest memory for host-written input
/// strings (WASM hosts). Returns `NULL` for `len == 0` or on
/// allocation failure. Release with [`unifake_dealloc`] using the
/// same `len`.
///
/// # Safety
/// The returned pointer is valid for `len` bytes until freed.
#[no_mangle]
pub unsafe extern "C" fn unifake_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    match std::alloc::Layout::from_size_align(len, 1) {
        // SAFETY: layout has non-zero size.
        Ok(layout) => unsafe { std::alloc::alloc(layout) },
        Err(_) => std::ptr::null_mut(),
    }
}

/// Release memory obtained from [`unifake_alloc`]. `NULL` is a no-op.
///
/// # Safety
/// `ptr`/`len` must be exactly a pair returned by / passed to
/// [`unifake_alloc`], freed exactly once.
#[no_mangle]
pub unsafe extern "C" fn unifake_dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    if let Ok(layout) = std::alloc::Layout::from_size_align(len, 1) {
        // SAFETY: caller guarantees ptr/len match unifake_alloc.
        unsafe { std::alloc::dealloc(ptr, layout) };
    }
}

/// Free a string returned by unifake. Passing `NULL` is a no-op.
///
/// # Safety
/// `ptr` must come from a unifake function returning `*mut c_char`,
/// and must be freed exactly once.
#[no_mangle]
pub unsafe extern "C" fn unifake_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: caller guarantees ptr came from unifake.
        drop(unsafe { CString::from_raw(ptr) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Call a JSON-returning FFI function and take ownership of the
    /// returned string.
    fn take_json(ptr: *mut c_char) -> String {
        assert!(!ptr.is_null(), "error: {}", last_error());
        // SAFETY: ptr is a heap C string from unifake.
        let json = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_string();
        // SAFETY: freed exactly once.
        unsafe { unifake_string_free(ptr) };
        json
    }

    fn last_error() -> String {
        let ptr = unifake_last_error();
        if ptr.is_null() {
            return String::new();
        }
        // SAFETY: last-error pointer is valid until the next call.
        unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_string()
    }

    fn cstring(s: &str) -> CString {
        CString::new(s).unwrap()
    }

    /// All quoted JSON string values except object keys.
    fn string_values(json: &str) -> Vec<String> {
        json.split('"')
            .skip(1)
            .step_by(2)
            .filter(|s| !matches!(*s, "first_name" | "middle_name" | "last_name"))
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn version_is_semverish() {
        let v = unsafe { CStr::from_ptr(unifake_version()) }
            .to_str()
            .unwrap();
        assert!(v.split('.').count() == 3, "{v}");
    }

    #[test]
    fn unique_names_json_roundtrip() {
        let ptr = unsafe { unifake_person_unique_names_json(42, 0, 3) };
        let json = take_json(ptr);
        assert!(json.starts_with("[{\"first_name\":\""), "{json}");
        assert_eq!(json.matches("first_name").count(), 3);
    }

    #[test]
    fn invalid_gender_sets_error() {
        let ptr = unsafe { unifake_person_unique_names_json(42, 9, 3) };
        assert!(ptr.is_null());
        assert!(last_error().contains("invalid gender"), "{}", last_error());
    }

    #[test]
    fn generate_json_scalar_fields_deterministic() {
        let field = cstring("email");
        // SAFETY: valid C strings.
        let a =
            take_json(unsafe { unifake_generate_json(42, std::ptr::null(), field.as_ptr(), 3) });
        // SAFETY: valid C strings.
        let b =
            take_json(unsafe { unifake_generate_json(42, std::ptr::null(), field.as_ptr(), 3) });
        assert_eq!(a, b);
        // First value matches a fresh Rust Faker(42) email call.
        let expected = Faker::new(42).internet().email();
        assert!(a.starts_with(&format!("[\"{expected}\"")), "{a}");
        assert_eq!(string_values(&a).len(), 3);
    }

    #[test]
    fn generate_json_every_field() {
        for field in [
            "name_male",
            "name_female",
            "unique_names_male",
            "unique_names_female",
            "address",
            "email",
            "username",
            "url",
            "ipv4",
            "phone",
            "company",
            "job",
            "iban",
            "credit_card",
            "product",
            "price",
            "date",
            "sentence",
            "uuid",
            "color",
            "animal",
            "dish",
            "vehicle",
            "sport",
            "city",
            "country",
        ] {
            let c_field = cstring(field);
            // SAFETY: valid C strings.
            let json = take_json(unsafe {
                unifake_generate_json(7, std::ptr::null(), c_field.as_ptr(), 2)
            });
            assert!(
                json.starts_with('[') && json.ends_with(']'),
                "{field}: {json}"
            );
            assert!(json.len() > 10, "{field}: {json}");
        }
    }

    #[test]
    fn generate_json_address_and_name_objects() {
        let field = cstring("address");
        // SAFETY: valid C strings.
        let json =
            take_json(unsafe { unifake_generate_json(42, std::ptr::null(), field.as_ptr(), 1) });
        for key in [
            "street_address",
            "city",
            "state",
            "postal_code",
            "country",
            "country_code",
            "latitude",
            "longitude",
            "full_address",
        ] {
            assert!(json.contains(&format!("\"{key}\"")), "{key}: {json}");
        }
        // Conformance vector: fresh Faker(42) full address.
        assert!(
            json.contains("839 Sunset Terrace, Greensboro, Wyoming 77875, United States"),
            "{json}"
        );

        let field = cstring("name_male");
        // SAFETY: valid C strings.
        let json =
            take_json(unsafe { unifake_generate_json(42, std::ptr::null(), field.as_ptr(), 5) });
        // Conformance vector: first male name for seed 42.
        assert!(json.contains("\"first_name\":\"Barrett\""), "{json}");
        assert!(json.contains("\"last_name\":\"Palmieri\""), "{json}");
    }

    #[test]
    fn generate_json_id_id_and_invalid_inputs() {
        let locale = cstring("id_ID");
        let field = cstring("unique_names_female");
        // SAFETY: valid C strings.
        let json =
            take_json(unsafe { unifake_generate_json(42, locale.as_ptr(), field.as_ptr(), 5) });
        assert_eq!(json.matches("first_name").count(), 5);

        let bad_locale = cstring("xx_XX");
        // SAFETY: valid C strings.
        let ptr = unsafe { unifake_generate_json(42, bad_locale.as_ptr(), field.as_ptr(), 1) };
        assert!(ptr.is_null());
        assert!(!last_error().is_empty());

        let bad_field = cstring("no_such_field");
        // SAFETY: valid C strings.
        let ptr = unsafe { unifake_generate_json(42, std::ptr::null(), bad_field.as_ptr(), 1) };
        assert!(ptr.is_null());
        assert!(last_error().contains("unknown field"), "{}", last_error());

        // Unknown field errors even with count 0; known field gives [].
        // SAFETY: valid C strings.
        let ptr = unsafe { unifake_generate_json(42, std::ptr::null(), bad_field.as_ptr(), 0) };
        assert!(ptr.is_null());
        let email = cstring("email");
        // SAFETY: valid C strings.
        let json =
            take_json(unsafe { unifake_generate_json(42, std::ptr::null(), email.as_ptr(), 0) });
        assert_eq!(json, "[]");

        // NULL field is an error, not a crash.
        // SAFETY: NULL field is explicitly handled.
        let ptr = unsafe { unifake_generate_json(42, std::ptr::null(), std::ptr::null(), 1) };
        assert!(ptr.is_null());
    }

    #[test]
    fn unique_names_batch_is_disjoint() {
        let field = cstring("unique_names_male");
        // SAFETY: valid C strings.
        let json =
            take_json(unsafe { unifake_generate_json(42, std::ptr::null(), field.as_ptr(), 100) });
        let values = string_values(&json);
        assert_eq!(values.len(), 300);
        let unique: HashSet<&String> = values.iter().collect();
        assert_eq!(unique.len(), 300);
    }

    #[test]
    fn shard_json_id_id_disjoint() {
        let locale = cstring("id_ID");
        let mut all: Vec<String> = Vec::new();
        for shard in 0..2 {
            // SAFETY: valid C strings.
            let json = take_json(unsafe {
                unifake_unique_names_shard_json(42, locale.as_ptr(), 0, shard, 2)
            });
            let values = string_values(&json);
            assert_eq!(values.len(), 1500 * 3, "shard {shard}");
            all.extend(values);
        }
        let unique: HashSet<&String> = all.iter().collect();
        assert_eq!(unique.len(), all.len());

        // Out-of-range shard is an error.
        // SAFETY: valid C strings.
        let ptr = unsafe { unifake_unique_names_shard_json(42, locale.as_ptr(), 0, 2, 2) };
        assert!(ptr.is_null());
        assert!(!last_error().is_empty());
    }

    #[test]
    fn state_sequence_matches_conformance_vectors() {
        // SAFETY: NULL locale means en_US.
        let handle = unsafe { unifake_state_new(42, std::ptr::null()) };
        assert_ne!(handle, 0, "{}", last_error());

        // Fresh Faker(42), conformance.rs call order.
        let expected = [
            (
                "address",
                "839 Sunset Terrace, Greensboro, Wyoming 77875, United States",
            ),
            ("email", "solarfalcon@example.org"),
            ("username", "sunnyotter4"),
            ("phone", "+1-634-555-0137"),
            ("company", "Lakeshore Birchwood Holdings"),
            ("job", "Head of Communications"),
            ("iban", "DE88000000008770495788"),
            ("credit_card", "3530111558853162"),
            ("product", "Sleek Marble Mouse"),
            ("date", "2017-07-20"),
            ("sentence", "Proident occaecat service dolore woman."),
            ("uuid", "2c0162ba-5498-4a8d-b007-507a09e5a9e8"),
            ("color", "#867227"),
            ("animal", "Leafcutter Ant"),
            ("dish", "Beef Rendang"),
        ];
        for (field, value) in expected {
            let c_field = cstring(field);
            // SAFETY: valid handle and C string.
            let json = take_json(unsafe { unifake_state_generate(handle, c_field.as_ptr(), 1) });
            assert!(
                json.contains(value),
                "{field}: {json} should contain {value}"
            );
        }

        // Reseeding restarts the sequence.
        // SAFETY: valid handle.
        assert_eq!(unsafe { unifake_state_seed(handle, 42) }, 0);
        let email = cstring("email");
        // SAFETY: valid handle and C string.
        let json = take_json(unsafe { unifake_state_generate(handle, email.as_ptr(), 1) });
        let fresh = Faker::new(42).internet().email();
        assert!(json.contains(&fresh), "{json} vs {fresh}");

        // Freeing works once; use-after-free is an error, not UB.
        // SAFETY: valid handle.
        assert_eq!(unsafe { unifake_state_free(handle) }, 0);
        // SAFETY: freed handle is explicitly handled.
        assert_eq!(unsafe { unifake_state_free(handle) }, -1);
        // SAFETY: freed handle is explicitly handled.
        let ptr = unsafe { unifake_state_generate(handle, email.as_ptr(), 1) };
        assert!(ptr.is_null());
        assert!(last_error().contains("handle"), "{}", last_error());
    }

    #[test]
    fn state_invalid_locale_and_independent_handles() {
        let bad = cstring("xx_XX");
        // SAFETY: valid C string.
        assert_eq!(unsafe { unifake_state_new(42, bad.as_ptr()) }, 0);
        assert!(!last_error().is_empty());

        let id_id = cstring("id_ID");
        // SAFETY: valid C strings.
        let a = unsafe { unifake_state_new(42, id_id.as_ptr()) };
        // SAFETY: valid C strings.
        let b = unsafe { unifake_state_new(42, id_id.as_ptr()) };
        assert_ne!(a, 0);
        assert_ne!(b, 0);
        assert_ne!(a, b);
        let field = cstring("name_female");
        // SAFETY: valid handles and C string.
        let json_a = take_json(unsafe { unifake_state_generate(a, field.as_ptr(), 3) });
        // SAFETY: valid handles and C string.
        let json_b = take_json(unsafe { unifake_state_generate(b, field.as_ptr(), 3) });
        assert_eq!(json_a, json_b);
        // SAFETY: valid handles.
        assert_eq!(unsafe { unifake_state_free(a) }, 0);
        // SAFETY: valid handles.
        assert_eq!(unsafe { unifake_state_free(b) }, 0);
    }

    #[test]
    fn alloc_dealloc_roundtrip() {
        // SAFETY: len 6 allocation, written and freed with same len.
        unsafe {
            let ptr = unifake_alloc(6);
            assert!(!ptr.is_null());
            std::ptr::copy_nonoverlapping(c"email".to_bytes_with_nul().as_ptr(), ptr, 6);
            assert_eq!(CStr::from_ptr(ptr.cast()).to_str().unwrap(), "email");
            unifake_dealloc(ptr, 6);
            assert!(unifake_alloc(0).is_null());
            unifake_dealloc(std::ptr::null_mut(), 0);
        }
    }
}
