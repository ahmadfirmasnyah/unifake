//! Node.js / Bun binding for unifake (napi-rs).
//! Thin wrapper: all logic lives in the Rust core so seeded output
//! matches every other language. Bun runs the same Node-API addon;
//! CI tests both runtimes (see docs/BINDINGS.md).

use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi(object)]
pub struct PersonName {
    pub first_name: String,
    pub middle_name: String,
    pub last_name: String,
    pub full_name: String,
}

impl From<unifake::PersonName> for PersonName {
    fn from(n: unifake::PersonName) -> Self {
        Self {
            full_name: n.full_name(),
            first_name: n.first_name,
            middle_name: n.middle_name,
            last_name: n.last_name,
        }
    }
}

/// One coherent generated address (all parts from the same locale).
#[napi(object)]
pub struct Address {
    pub street_address: String,
    pub city: String,
    /// State (`en_US`) or province (`id_ID`) name.
    pub state: String,
    pub postal_code: String,
    pub country: String,
    /// ISO 3166-1 alpha-2 country code, e.g. `"US"` or `"ID"`.
    pub country_code: String,
    pub latitude: f64,
    pub longitude: f64,
    /// One-line form: `"street, city, state postal_code, country"`.
    pub full_address: String,
}

impl From<unifake::AddressRecord> for Address {
    fn from(a: unifake::AddressRecord) -> Self {
        Self {
            full_address: a.full_address(),
            street_address: a.street_address,
            city: a.city,
            state: a.state,
            postal_code: a.postal_code,
            country: a.country,
            country_code: a.country_code,
            latitude: a.latitude,
            longitude: a.longitude,
        }
    }
}

fn parse_gender(gender: &str) -> Result<unifake::Gender> {
    match gender.to_ascii_lowercase().as_str() {
        "male" | "m" => Ok(unifake::Gender::Male),
        "female" | "f" => Ok(unifake::Gender::Female),
        other => Err(Error::from_reason(format!(
            "gender must be 'male' or 'female', got {other:?}"
        ))),
    }
}

/// JS numbers are f64; convert range bounds to the core's i64
/// (exact for |value| < 2^53, which covers every sane range).
#[allow(clippy::cast_possible_truncation)]
fn to_i64(value: f64) -> i64 {
    value as i64
}

/// Deterministic faker. Same seed = same output as Rust/Python/Go.
/// Note: JS numbers are f64; pass seeds as bigint for full u64 range.
#[napi]
pub struct Faker {
    inner: unifake::Faker,
}

#[napi]
impl Faker {
    #[napi(constructor)]
    pub fn new(seed: Option<BigInt>, locale: Option<String>) -> Result<Self> {
        let seed = seed.map_or(0, |s| s.get_u64().1);
        let locale = match locale {
            Some(code) => {
                unifake::Locale::from_code(&code).map_err(|e| Error::from_reason(e.to_string()))?
            }
            None => unifake::Locale::default(),
        };
        Ok(Self {
            inner: unifake::Faker::with_locale(seed, locale),
        })
    }

    #[napi]
    pub fn seed(&mut self, seed: BigInt) {
        self.inner.seed(seed.get_u64().1);
    }

    // -- Person ------------------------------------------------------

    #[napi(ts_args_type = "gender: \"male\" | \"female\"")]
    pub fn name(&mut self, gender: String) -> Result<PersonName> {
        Ok(self.inner.person().name(parse_gender(&gender)?).into())
    }

    /// Batch with the uniqueness guarantee (see Rust docs).
    #[napi(ts_args_type = "gender: \"male\" | \"female\", count: number")]
    pub fn unique_names(&mut self, gender: String, count: u32) -> Result<Vec<PersonName>> {
        self.inner
            .person()
            .unique_names(parse_gender(&gender)?, count as usize)
            .map(|names| names.into_iter().map(PersonName::from).collect())
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Shard `shard_index` of `shard_count` of the full unique batch
    /// for `seed`: shards are pairwise disjoint (no shared name
    /// entry), so parallel workers can generate without coordination.
    /// Depends only on `seed`, not on this faker's RNG state.
    #[napi(
        ts_args_type = "gender: \"male\" | \"female\", shardIndex: number, shardCount: number, seed: bigint"
    )]
    pub fn unique_names_shard(
        &mut self,
        gender: String,
        shard_index: u32,
        shard_count: u32,
        seed: BigInt,
    ) -> Result<Vec<PersonName>> {
        self.inner
            .person()
            .unique_names_shard(
                seed.get_u64().1,
                parse_gender(&gender)?,
                shard_index as usize,
                shard_count as usize,
            )
            .map(|names| names.into_iter().map(PersonName::from).collect())
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    // -- Address -----------------------------------------------------

    #[napi]
    pub fn address(&mut self) -> Address {
        self.inner.address().address().into()
    }

    #[napi]
    pub fn city(&mut self) -> String {
        self.inner.address().city()
    }

    // -- Internet ----------------------------------------------------

    #[napi]
    pub fn email(&mut self) -> String {
        self.inner.internet().email()
    }

    #[napi]
    pub fn username(&mut self) -> String {
        self.inner.internet().username()
    }

    #[napi]
    pub fn url(&mut self) -> String {
        self.inner.internet().url()
    }

    #[napi]
    pub fn ipv4(&mut self) -> String {
        self.inner.internet().ipv4()
    }

    #[napi]
    pub fn ipv6(&mut self) -> String {
        self.inner.internet().ipv6()
    }

    #[napi]
    pub fn domain_name(&mut self) -> String {
        self.inner.internet().domain_name()
    }

    /// Password of `length` characters (default 16).
    #[napi]
    pub fn password(&mut self, length: Option<u32>) -> String {
        self.inner
            .internet()
            .password(length.unwrap_or(16) as usize)
    }

    // -- Phone / company ---------------------------------------------

    #[napi]
    pub fn phone_number(&mut self) -> String {
        self.inner.phone().phone_number()
    }

    #[napi]
    pub fn company_name(&mut self) -> String {
        self.inner.company().company_name()
    }

    #[napi]
    pub fn job_title(&mut self) -> String {
        self.inner.company().job_title()
    }

    // -- Finance / commerce ------------------------------------------

    /// Test IBAN (valid MOD-97 check digits, all-zero bank code).
    #[napi]
    pub fn iban(&mut self) -> String {
        self.inner.finance().iban()
    }

    /// Luhn-valid test card number on a documented test prefix.
    #[napi]
    pub fn credit_card_number(&mut self) -> String {
        self.inner.finance().credit_card_number()
    }

    #[napi]
    pub fn currency_code(&mut self) -> String {
        self.inner.finance().currency_code()
    }

    /// Amount formatted with two decimals, uniform in
    /// `min_cents..=max_cents` cents (inclusive; swapped if reversed).
    #[napi]
    pub fn amount(&mut self, min_cents: f64, max_cents: f64) -> String {
        self.inner
            .finance()
            .amount(to_i64(min_cents), to_i64(max_cents))
    }

    #[napi]
    pub fn product_name(&mut self) -> String {
        self.inner.commerce().product_name()
    }

    /// Price formatted with two decimals, uniform in
    /// `min_cents..=max_cents` cents (inclusive; swapped if reversed).
    #[napi]
    pub fn price(&mut self, min_cents: f64, max_cents: f64) -> String {
        self.inner
            .commerce()
            .price(to_i64(min_cents), to_i64(max_cents))
    }

    #[napi]
    pub fn sku(&mut self) -> String {
        self.inner.commerce().sku()
    }

    /// ISBN-13, 13 digits, `978`/`979` prefix, valid check digit.
    #[napi]
    pub fn isbn13(&mut self) -> String {
        self.inner.book().isbn13()
    }

    // -- Date / text / ids -------------------------------------------

    /// ISO date `YYYY-MM-DD`, year in 1970..=2030.
    #[napi]
    pub fn date(&mut self) -> String {
        self.inner.datetime().date().to_string_iso()
    }

    /// ISO birthdate `YYYY-MM-DD` whose age at the core's fixed
    /// reference year (2026) is in `min_age..=max_age`.
    #[napi]
    pub fn birthdate(&mut self, min_age: i32, max_age: i32) -> String {
        self.inner
            .datetime()
            .birthdate(min_age, max_age)
            .to_string_iso()
    }

    /// One sentence of `words` words (default 6), capitalized,
    /// ending with a period.
    #[napi]
    pub fn sentence(&mut self, words: Option<u32>) -> String {
        self.inner.text().sentence(words.unwrap_or(6) as usize)
    }

    /// One paragraph of `sentences` sentences (default 3).
    #[napi]
    pub fn paragraph(&mut self, sentences: Option<u32>) -> String {
        self.inner.text().paragraph(sentences.unwrap_or(3) as usize)
    }

    /// URL-style slug of `words` words (default 3), e.g.
    /// `amber-falcon-river`.
    #[napi]
    pub fn slug(&mut self, words: Option<u32>) -> String {
        self.inner.string_id().slug(words.unwrap_or(3) as usize)
    }

    /// Version-4-format UUID.
    #[napi]
    pub fn uuid(&mut self) -> String {
        self.inner.string_id().uuid()
    }

    /// 26-character ULID (deterministic per seed, not time-ordered).
    #[napi]
    pub fn ulid(&mut self) -> String {
        self.inner.string_id().ulid()
    }

    /// Nano-id-style identifier of `length` characters (default 21).
    #[napi]
    pub fn nanoid(&mut self, length: Option<u32>) -> String {
        self.inner.string_id().nanoid(length.unwrap_or(21) as usize)
    }

    // -- Color / misc domains ----------------------------------------

    /// Hex color like `#867227`.
    #[napi]
    pub fn hex_color(&mut self) -> String {
        self.inner.color().hex_color()
    }

    #[napi]
    pub fn color_name(&mut self) -> String {
        self.inner.color().color_name().to_string()
    }

    #[napi]
    pub fn animal(&mut self) -> String {
        self.inner.animal().animal().to_string()
    }

    #[napi]
    pub fn dish(&mut self) -> String {
        self.inner.food().dish().to_string()
    }

    #[napi]
    pub fn vehicle(&mut self) -> String {
        self.inner.vehicle().vehicle()
    }

    #[napi]
    pub fn sport(&mut self) -> String {
        self.inner.sports().sport().to_string()
    }

    #[napi]
    pub fn book_title(&mut self) -> String {
        self.inner.book().title()
    }

    #[napi]
    pub fn music_genre(&mut self) -> String {
        self.inner.music().genre().to_string()
    }

    #[napi]
    pub fn university_name(&mut self) -> String {
        self.inner.education().university_name()
    }

    #[napi]
    pub fn blood_type(&mut self) -> String {
        self.inner.health().blood_type().to_string()
    }

    #[napi]
    pub fn bucket_name(&mut self) -> String {
        self.inner.cloud().bucket_name()
    }

    #[napi]
    pub fn branch_name(&mut self) -> String {
        self.inner.git().branch_name()
    }

    #[napi]
    pub fn avatar_url(&mut self) -> String {
        self.inner.misc().avatar_url()
    }

    #[napi]
    pub fn weather_condition(&mut self) -> String {
        self.inner.misc().weather_condition().to_string()
    }

    // -- Random ------------------------------------------------------

    /// Uniform integer in `min..=max` (inclusive; swapped if
    /// reversed). Exact while the range stays within ±2^53.
    #[napi]
    pub fn int_range(&mut self, min: f64, max: f64) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        {
            self.inner.random().int_range(to_i64(min), to_i64(max)) as f64
        }
    }

    /// Uniform float in `min..max`.
    #[napi]
    pub fn float_range(&mut self, min: f64, max: f64) -> f64 {
        self.inner.random().float_range(min, max)
    }

    /// `true` with `probability` (default 0.5, clamped to 0..=1).
    #[napi]
    pub fn boolean(&mut self, probability: Option<f64>) -> bool {
        self.inner.random().bool(probability.unwrap_or(0.5))
    }
}
