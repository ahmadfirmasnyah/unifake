//! Python binding for unifake (PyO3). Thin wrapper: all logic lives in
//! the Rust core so seeded output matches every other language.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

fn parse_gender(gender: &str) -> PyResult<unifake::Gender> {
    match gender.to_ascii_lowercase().as_str() {
        "male" | "m" => Ok(unifake::Gender::Male),
        "female" | "f" => Ok(unifake::Gender::Female),
        other => Err(PyValueError::new_err(format!(
            "gender must be 'male' or 'female', got {other:?}"
        ))),
    }
}

fn name_to_dict<'py>(py: Python<'py>, name: &unifake::PersonName) -> PyResult<Bound<'py, PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("first_name", &name.first_name)?;
    dict.set_item("middle_name", &name.middle_name)?;
    dict.set_item("last_name", &name.last_name)?;
    dict.set_item("full_name", name.full_name())?;
    Ok(dict)
}

fn names_to_dicts<'py>(
    py: Python<'py>,
    names: &[unifake::PersonName],
) -> PyResult<Vec<Bound<'py, PyDict>>> {
    names.iter().map(|n| name_to_dict(py, n)).collect()
}

/// Deterministic faker. Same seed = same output as Rust/Node/Go.
#[pyclass]
struct Faker {
    inner: unifake::Faker,
}

#[pymethods]
impl Faker {
    #[new]
    #[pyo3(signature = (seed=0, locale="en_US"))]
    fn new(seed: u64, locale: &str) -> PyResult<Self> {
        let locale = unifake::Locale::from_code(locale)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok(Self {
            inner: unifake::Faker::with_locale(seed, locale),
        })
    }

    fn seed(&mut self, seed: u64) {
        self.inner.seed(seed);
    }

    #[pyo3(signature = (gender="female"))]
    fn name<'py>(&mut self, py: Python<'py>, gender: &str) -> PyResult<Bound<'py, PyDict>> {
        let name = self.inner.person().name(parse_gender(gender)?);
        name_to_dict(py, &name)
    }

    /// Batch with the uniqueness guarantee (see Rust docs).
    #[pyo3(signature = (gender="female", count=1))]
    fn unique_names<'py>(
        &mut self,
        py: Python<'py>,
        gender: &str,
        count: usize,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let names = self
            .inner
            .person()
            .unique_names(parse_gender(gender)?, count)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        names_to_dicts(py, &names)
    }

    /// One disjoint shard of the full-capacity unique batch for `seed`.
    /// Shards with the same seed are pairwise disjoint in every column,
    /// so parallel workers never emit the same name entry. `seed` is a
    /// required keyword: the shard depends on it, not on this faker's
    /// current RNG state.
    #[pyo3(signature = (gender, shard_index, shard_count, *, seed))]
    fn unique_names_shard<'py>(
        &mut self,
        py: Python<'py>,
        gender: &str,
        shard_index: usize,
        shard_count: usize,
        seed: u64,
    ) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let names = self
            .inner
            .person()
            .unique_names_shard(seed, parse_gender(gender)?, shard_index, shard_count)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        names_to_dicts(py, &names)
    }

    // --- address ---

    /// Coherent address record as a dict, including `full_address`.
    fn address<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let record = self.inner.address().address();
        let dict = PyDict::new(py);
        dict.set_item("street_address", &record.street_address)?;
        dict.set_item("city", &record.city)?;
        dict.set_item("state", &record.state)?;
        dict.set_item("postal_code", &record.postal_code)?;
        dict.set_item("country", &record.country)?;
        dict.set_item("country_code", &record.country_code)?;
        dict.set_item("latitude", record.latitude)?;
        dict.set_item("longitude", record.longitude)?;
        dict.set_item("full_address", record.full_address())?;
        Ok(dict)
    }

    fn city(&mut self) -> String {
        self.inner.address().city()
    }

    // --- internet ---

    fn email(&mut self) -> String {
        self.inner.internet().email()
    }

    fn username(&mut self) -> String {
        self.inner.internet().username()
    }

    fn url(&mut self) -> String {
        self.inner.internet().url()
    }

    fn ipv4(&mut self) -> String {
        self.inner.internet().ipv4()
    }

    fn ipv6(&mut self) -> String {
        self.inner.internet().ipv6()
    }

    fn domain_name(&mut self) -> String {
        self.inner.internet().domain_name()
    }

    #[pyo3(signature = (length=16))]
    fn password(&mut self, length: usize) -> String {
        self.inner.internet().password(length)
    }

    // --- phone / company ---

    fn phone_number(&mut self) -> String {
        self.inner.phone().phone_number()
    }

    fn company_name(&mut self) -> String {
        self.inner.company().company_name()
    }

    fn job_title(&mut self) -> String {
        self.inner.company().job_title()
    }

    // --- finance / commerce ---

    fn iban(&mut self) -> String {
        self.inner.finance().iban()
    }

    fn credit_card_number(&mut self) -> String {
        self.inner.finance().credit_card_number()
    }

    fn currency_code(&mut self) -> String {
        self.inner.finance().currency_code()
    }

    #[pyo3(signature = (min_cents=100, max_cents=100_000))]
    fn amount(&mut self, min_cents: i64, max_cents: i64) -> String {
        self.inner.finance().amount(min_cents, max_cents)
    }

    fn product_name(&mut self) -> String {
        self.inner.commerce().product_name()
    }

    #[pyo3(signature = (min_cents=100, max_cents=100_000))]
    fn price(&mut self, min_cents: i64, max_cents: i64) -> String {
        self.inner.commerce().price(min_cents, max_cents)
    }

    fn sku(&mut self) -> String {
        self.inner.commerce().sku()
    }

    fn isbn13(&mut self) -> String {
        self.inner.commerce().isbn13()
    }

    // --- datetime / text / string-id ---

    /// ISO date string, e.g. `"2017-07-20"`.
    fn date(&mut self) -> String {
        self.inner.datetime().date().to_string_iso()
    }

    /// ISO birthdate string for an age in `min_age..=max_age`.
    #[pyo3(signature = (min_age=18, max_age=65))]
    fn birthdate(&mut self, min_age: i32, max_age: i32) -> String {
        self.inner
            .datetime()
            .birthdate(min_age, max_age)
            .to_string_iso()
    }

    #[pyo3(signature = (words=6))]
    fn sentence(&mut self, words: usize) -> String {
        self.inner.text().sentence(words)
    }

    #[pyo3(signature = (sentences=3))]
    fn paragraph(&mut self, sentences: usize) -> String {
        self.inner.text().paragraph(sentences)
    }

    #[pyo3(signature = (words=3))]
    fn slug(&mut self, words: usize) -> String {
        self.inner.text().slug(words)
    }

    fn uuid(&mut self) -> String {
        self.inner.string_id().uuid()
    }

    fn ulid(&mut self) -> String {
        self.inner.string_id().ulid()
    }

    #[pyo3(signature = (length=21))]
    fn nanoid(&mut self, length: usize) -> String {
        self.inner.string_id().nanoid(length)
    }

    // --- color / geo ---

    fn hex_color(&mut self) -> String {
        self.inner.color().hex_color()
    }

    fn color_name(&mut self) -> String {
        self.inner.color().color_name().to_owned()
    }

    /// Random country as a dict: name, code, capital, currency.
    fn country<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let country = self.inner.geo().country();
        let dict = PyDict::new(py);
        dict.set_item("name", country.name)?;
        dict.set_item("code", country.code)?;
        dict.set_item("capital", country.capital)?;
        dict.set_item("currency", country.currency)?;
        Ok(dict)
    }

    // --- phase-2 breadth ---

    fn animal(&mut self) -> String {
        self.inner.animal().animal().to_owned()
    }

    fn dish(&mut self) -> String {
        self.inner.food().dish().to_owned()
    }

    fn vehicle(&mut self) -> String {
        self.inner.vehicle().vehicle()
    }

    fn sport(&mut self) -> String {
        self.inner.sports().sport().to_owned()
    }

    fn book_title(&mut self) -> String {
        self.inner.book().title()
    }

    fn music_genre(&mut self) -> String {
        self.inner.music().genre().to_owned()
    }

    fn university_name(&mut self) -> String {
        self.inner.education().university_name()
    }

    fn blood_type(&mut self) -> String {
        self.inner.health().blood_type().to_owned()
    }

    fn bucket_name(&mut self) -> String {
        self.inner.cloud().bucket_name()
    }

    fn branch_name(&mut self) -> String {
        self.inner.git().branch_name()
    }

    fn avatar_url(&mut self) -> String {
        self.inner.misc().avatar_url()
    }

    fn weather_condition(&mut self) -> String {
        self.inner.misc().weather_condition().to_owned()
    }

    #[pyo3(signature = (count=6, max=49))]
    fn lottery_numbers(&mut self, count: usize, max: u64) -> Vec<u64> {
        self.inner.misc().lottery_numbers(count, max)
    }

    // --- random primitives ---

    #[pyo3(signature = (min=0, max=100))]
    fn int_range(&mut self, min: i64, max: i64) -> i64 {
        self.inner.random().int_range(min, max)
    }

    #[pyo3(signature = (min=0.0, max=1.0))]
    fn float_range(&mut self, min: f64, max: f64) -> f64 {
        self.inner.random().float_range(min, max)
    }

    #[pyo3(signature = (probability=0.5))]
    fn boolean(&mut self, probability: f64) -> bool {
        self.inner.random().bool(probability)
    }

    // --- generic dispatch ---

    /// Generate one field by name as a string, e.g.
    /// `faker.generate("email")`. Accepts the method names above plus
    /// aliases (`phone`, `company`, `product`, `credit_card`, `color`,
    /// `name`, `full_address`). Raises `ValueError` for unknown fields.
    fn generate(&mut self, field: &str) -> PyResult<String> {
        let value = match field {
            "name" | "full_name" => self
                .inner
                .person()
                .name(unifake::Gender::Female)
                .full_name(),
            "address" | "full_address" => self.inner.address().full_address(),
            "city" => self.city(),
            "email" => self.email(),
            "username" => self.username(),
            "url" => self.url(),
            "ipv4" => self.ipv4(),
            "ipv6" => self.ipv6(),
            "domain_name" => self.domain_name(),
            "password" => self.password(16),
            "phone" | "phone_number" => self.phone_number(),
            "company" | "company_name" => self.company_name(),
            "job_title" => self.job_title(),
            "iban" => self.iban(),
            "credit_card" | "credit_card_number" => self.credit_card_number(),
            "currency_code" => self.currency_code(),
            "amount" => self.amount(100, 100_000),
            "product" | "product_name" => self.product_name(),
            "price" => self.price(100, 100_000),
            "sku" => self.sku(),
            "isbn13" => self.isbn13(),
            "date" => self.date(),
            "birthdate" => self.birthdate(18, 65),
            "sentence" => self.sentence(6),
            "paragraph" => self.paragraph(3),
            "slug" => self.slug(3),
            "uuid" => self.uuid(),
            "ulid" => self.ulid(),
            "nanoid" => self.nanoid(21),
            "color" | "hex_color" => self.hex_color(),
            "color_name" => self.color_name(),
            "country" => self.inner.geo().country().name.to_owned(),
            "animal" => self.animal(),
            "dish" => self.dish(),
            "vehicle" => self.vehicle(),
            "sport" => self.sport(),
            "book_title" => self.book_title(),
            "music_genre" => self.music_genre(),
            "university_name" => self.university_name(),
            "blood_type" => self.blood_type(),
            "bucket_name" => self.bucket_name(),
            "branch_name" => self.branch_name(),
            "avatar_url" => self.avatar_url(),
            "weather_condition" => self.weather_condition(),
            "int_range" => self.int_range(0, 100).to_string(),
            "float_range" => self.float_range(0.0, 1.0).to_string(),
            "boolean" => self.boolean(0.5).to_string(),
            other => {
                return Err(PyValueError::new_err(format!(
                    "unknown field {other:?}"
                )))
            }
        };
        Ok(value)
    }
}

#[pymodule]
fn _unifake(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Faker>()?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
