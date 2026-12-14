//! Relational record generation: declare tables and fields, get
//! back rows whose foreign keys point at real parent rows.
//!
//! This is the seeding/testing-database module: a small schema DSL
//! plus JSON output, in the spirit of relational faker tools.
//!
//! Architecture note: generator modules must not import each other
//! (shared needs live in the foundations layer), so this module
//! deliberately does **not** import the person, address, company, or
//! text modules. Names, cities, companies, and words come from the
//! small curated lists below, duplicated by design. The trade-off is
//! less variety than the dedicated modules; the win is that schema
//! generation stays self-contained and module boundaries stay clean.
//! Emails and usernames are still coherent with the generated names
//! (derived from them), and always use the reserved `example.com`
//! domain so generated data can never collide with a real mailbox.

use crate::error::{Error, Result};
use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pick, slugify};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write as _};

/// Curated first names for the default (`en_US`) locale.
const EN_FIRST_NAMES: &[&str] = &[
    "James",
    "Mary",
    "John",
    "Patricia",
    "Robert",
    "Jennifer",
    "Michael",
    "Linda",
    "William",
    "Elizabeth",
    "David",
    "Barbara",
    "Richard",
    "Susan",
    "Joseph",
    "Jessica",
    "Thomas",
    "Sarah",
    "Charles",
    "Karen",
    "Daniel",
    "Nancy",
    "Matthew",
    "Lisa",
    "Anthony",
    "Betty",
    "Mark",
    "Margaret",
    "Donald",
    "Sandra",
    "Steven",
    "Ashley",
    "Paul",
    "Kimberly",
    "Andrew",
    "Emily",
];

/// Curated last names for the default (`en_US`) locale.
const EN_LAST_NAMES: &[&str] = &[
    "Smith",
    "Johnson",
    "Williams",
    "Brown",
    "Jones",
    "Garcia",
    "Miller",
    "Davis",
    "Rodriguez",
    "Martinez",
    "Hernandez",
    "Lopez",
    "Gonzalez",
    "Wilson",
    "Anderson",
    "Thomas",
    "Taylor",
    "Moore",
    "Jackson",
    "Martin",
    "Lee",
    "Perez",
    "Thompson",
    "White",
    "Harris",
    "Sanchez",
    "Clark",
    "Ramirez",
    "Lewis",
    "Robinson",
    "Walker",
    "Young",
    "Allen",
    "King",
    "Wright",
    "Scott",
];

/// Curated first names for `id_ID`.
const ID_FIRST_NAMES: &[&str] = &[
    "Budi", "Agus", "Bambang", "Joko", "Slamet", "Hendra", "Rudi", "Andi", "Dedi", "Eko", "Siti",
    "Dewi", "Sri", "Ani", "Rina", "Fitri", "Nur", "Wulan", "Ratna", "Indah", "Putra", "Putri",
    "Rizky", "Fajar", "Dian", "Bayu", "Galih", "Intan", "Yoga", "Tania", "Arief", "Lestari",
    "Bagus", "Citra", "Dimas", "Mega",
];

/// Curated last names for `id_ID`.
const ID_LAST_NAMES: &[&str] = &[
    "Santoso",
    "Wijaya",
    "Saputra",
    "Saputri",
    "Pratama",
    "Nugroho",
    "Kusuma",
    "Hidayat",
    "Rahmawati",
    "Firmansyah",
    "Setiawan",
    "Handoko",
    "Puspita",
    "Anggraini",
    "Nugraha",
    "Prasetyo",
    "Utama",
    "Maharani",
    "Ramadhan",
    "Fauzi",
    "Hartono",
    "Gunawan",
    "Salim",
    "Halim",
    "Susanto",
    "Wibowo",
    "Kurniawan",
    "Maulana",
    "Sari",
    "Lubis",
    "Nasution",
    "Pangestu",
    "Siregar",
    "Hakim",
    "Yulianto",
    "Permata",
];

/// Curated cities for the default (`en_US`) locale.
const EN_CITIES: &[&str] = &[
    "New York",
    "Los Angeles",
    "Chicago",
    "Houston",
    "Phoenix",
    "Philadelphia",
    "San Antonio",
    "San Diego",
    "Dallas",
    "Austin",
    "Seattle",
    "Denver",
    "Boston",
    "Portland",
    "Atlanta",
    "Miami",
    "Minneapolis",
    "Cleveland",
    "Tampa",
    "St. Louis",
];

/// Curated cities for `id_ID`.
const ID_CITIES: &[&str] = &[
    "Jakarta",
    "Surabaya",
    "Bandung",
    "Medan",
    "Semarang",
    "Makassar",
    "Palembang",
    "Tangerang",
    "Depok",
    "Bekasi",
    "Bogor",
    "Yogyakarta",
    "Solo",
    "Malang",
    "Denpasar",
    "Balikpapan",
    "Pontianak",
    "Manado",
    "Banjarmasin",
    "Batam",
    "Pekanbaru",
];

/// Company name cores for the default (`en_US`) locale.
const EN_COMPANY_CORES: &[&str] = &[
    "Acme",
    "Northwind",
    "Globex",
    "Initech",
    "Umbrella",
    "Stark",
    "Wayne",
    "Cyberdyne",
    "Aperture",
    "Hooli",
    "Pied Piper",
    "Vertex",
    "Quantum",
    "Nimbus",
    "Harbor",
    "Summit",
    "Beacon",
    "Atlas",
    "Orion",
    "Zephyr",
];

/// Company name suffixes for the default (`en_US`) locale.
const EN_COMPANY_SUFFIXES: &[&str] = &[
    "Labs",
    "Systems",
    "Technologies",
    "Industries",
    "Group",
    "Solutions",
    "Networks",
    "Dynamics",
    "Works",
    "Partners",
];

/// Company name cores for `id_ID`.
const ID_COMPANY_CORES: &[&str] = &[
    "Nusantara",
    "Garuda",
    "Bumi",
    "Cahaya",
    "Sinar",
    "Mega",
    "Prima",
    "Jaya",
    "Makmur",
    "Sejahtera",
    "Karya",
    "Bintang",
    "Samudra",
    "Arunika",
    "Wijaya",
    "Sentosa",
    "Anugerah",
    "Berkat",
    "Citra",
    "Dharma",
];

/// Company name suffixes for `id_ID`.
const ID_COMPANY_SUFFIXES: &[&str] = &[
    "Abadi",
    "Sejahtera",
    "Makmur",
    "Sentosa",
    "Utama",
    "Prima",
    "Jaya",
    "Karya",
    "Teknologi",
    "Digital",
];

/// Curated words for the default (`en_US`) locale.
const EN_WORDS: &[&str] = &[
    "alpha", "bravo", "cedar", "delta", "ember", "falcon", "garden", "harbor", "island", "journey",
    "kitten", "lemon", "meadow", "nectar", "ocean", "piano", "quartz", "river", "saddle", "tiger",
    "umbra", "velvet", "willow", "xenon", "yellow", "zephyr", "amber", "breeze", "cobalt", "dune",
];

/// Curated words for `id_ID`.
const ID_WORDS: &[&str] = &[
    "angin", "bintang", "cahaya", "danau", "embun", "gunung", "hujan", "indah", "karya", "laut",
    "matahari", "melati", "ombak", "pagi", "pelangi", "pulau", "rimba", "sawah", "senja", "sungai",
    "surya", "tanah", "tunas", "wangi", "bumi", "langit", "bunga", "pohon", "kota", "desa",
];

/// Kind of value a field generates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldKind {
    /// Auto-incrementing integer id, starting at 1 per table.
    Id,
    /// Random first name (curated list for the locale).
    FirstName,
    /// Random last name (curated list for the locale).
    LastName,
    /// Random full name, `First Last`.
    FullName,
    /// Coherent email derived from a generated name, always on the
    /// reserved `example.com` domain.
    Email,
    /// Coherent username derived from a generated name, lowercase
    /// with a numeric suffix.
    Username,
    /// Random city (curated list for the locale).
    City,
    /// Random company name (curated cores/suffixes for the locale).
    Company,
    /// Uniform integer in the inclusive range; swapped if reversed.
    IntRange(i64, i64),
    /// Random boolean.
    Bool,
    /// Random version-4 UUID string.
    Uuid,
    /// Random lowercase word (curated list for the locale).
    Word,
    /// Foreign key: the `Id` of a random row from the table at this
    /// index in the schema slice. The referenced table must appear
    /// earlier in the slice, have an `Id` field, and have at least
    /// one row; otherwise generation fails with
    /// [`Error::InvalidArgument`].
    ForeignKey(usize),
}

/// One field of a table: a name and the kind of value to generate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    /// Field (column) name, used as the record key and JSON key.
    pub name: String,
    /// Kind of value to generate for this field.
    pub kind: FieldKind,
}

impl FieldSpec {
    /// Create a field spec from a name and kind.
    #[must_use]
    pub fn new(name: impl Into<String>, kind: FieldKind) -> Self {
        Self {
            name: name.into(),
            kind,
        }
    }
}

/// One table of a schema: a name, a row count, and its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableSpec {
    /// Table name, used as the key in generated output and JSON.
    pub name: String,
    /// Number of rows to generate.
    pub count: usize,
    /// Fields (columns) of each row, in output order.
    pub fields: Vec<FieldSpec>,
}

impl TableSpec {
    /// Create a table spec from a name, row count, and fields.
    #[must_use]
    pub fn new(name: impl Into<String>, count: usize, fields: Vec<FieldSpec>) -> Self {
        Self {
            name: name.into(),
            count,
            fields,
        }
    }

    /// Whether this table has an `Id` field (required to be the
    /// target of a foreign key).
    fn has_id(&self) -> bool {
        self.fields.iter().any(|field| field.kind == FieldKind::Id)
    }
}

/// One generated field value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Integer value (ids, foreign keys, integer ranges).
    Int(i64),
    /// Boolean value.
    Bool(bool),
    /// Text value (names, emails, cities, UUIDs, ...).
    Text(String),
}

impl Value {
    /// JSON representation of this value: numbers and booleans bare,
    /// text as a quoted, escaped JSON string.
    #[must_use]
    pub fn to_json(&self) -> String {
        match self {
            Self::Int(value) => format!("{value}"),
            Self::Bool(value) => format!("{value}"),
            Self::Text(value) => quote_json(value),
        }
    }

    /// Plain string form: the text itself for [`Value::Text`], the
    /// decimal/boolean spelling otherwise.
    #[must_use]
    pub fn as_string(&self) -> String {
        match self {
            Self::Int(value) => format!("{value}"),
            Self::Bool(value) => format!("{value}"),
            Self::Text(value) => value.clone(),
        }
    }
}

impl fmt::Display for Value {
    /// Same as [`Value::as_string`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.as_string())
    }
}

/// One generated row: ordered `(field name, value)` pairs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Fields in schema order.
    pub fields: Vec<(String, Value)>,
}

impl Record {
    /// Value of the field named `name`, if present.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.fields
            .iter()
            .find(|(field_name, _)| field_name == name)
            .map(|(_, value)| value)
    }

    /// JSON object for this row, e.g. `{"id":1,"name":"Ada"}`.
    /// Keys and text values are escaped.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::from("{");
        for (index, (name, value)) in self.fields.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&quote_json(name));
            out.push(':');
            out.push_str(&value.to_json());
        }
        out.push('}');
        out
    }
}

/// Quote and escape `text` as a JSON string.
fn quote_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            c if u32::from(c) < 0x20 => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Relational schema generator. Obtain via the `Faker` accessor for
/// this module.
#[derive(Debug)]
pub struct Schema<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Schema<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Whether this schema generates `id_ID` flavored values.
    fn is_indonesian(&self) -> bool {
        self.locale.code() == "id_ID"
    }

    /// Random first name from the curated locale list.
    fn first_name(&mut self) -> &'static str {
        if self.is_indonesian() {
            pick(self.rng, ID_FIRST_NAMES)
        } else {
            pick(self.rng, EN_FIRST_NAMES)
        }
    }

    /// Random last name from the curated locale list.
    fn last_name(&mut self) -> &'static str {
        if self.is_indonesian() {
            pick(self.rng, ID_LAST_NAMES)
        } else {
            pick(self.rng, EN_LAST_NAMES)
        }
    }

    /// Random version-4 UUID string from two RNG words.
    fn uuid(&mut self) -> String {
        let mut bytes = [0_u8; 16];
        bytes[..8].copy_from_slice(&self.rng.next_u64().to_be_bytes());
        bytes[8..].copy_from_slice(&self.rng.next_u64().to_be_bytes());
        bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
        bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC 4122 variant
        let mut out = String::with_capacity(36);
        for (index, byte) in bytes.iter().enumerate() {
            if matches!(index, 4 | 6 | 8 | 10) {
                out.push('-');
            }
            // Writing to a String cannot fail.
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    /// Uniform integer in `lo..=hi` (inclusive, swapped if reversed).
    fn int_range(&mut self, min: i64, max: i64) -> i64 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let span = i128::from(hi) - i128::from(lo) + 1;
        if span > i128::from(u64::MAX) {
            #[allow(clippy::cast_possible_wrap)]
            return self.rng.next_u64() as i64;
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let offset = i128::from(self.rng.next_below(span as u64));
        #[allow(clippy::cast_possible_truncation)]
        {
            (i128::from(lo) + offset) as i64
        }
    }

    /// Generate one field value. `row_id` is this row's id (for
    /// `Id` fields); `parent_ids` holds the generated ids of every
    /// earlier table (for foreign keys, already validated).
    fn field_value(
        &mut self,
        kind: FieldKind,
        row_id: i64,
        parent_ids: &[Vec<i64>],
    ) -> Result<Value> {
        let value = match kind {
            FieldKind::Id => Value::Int(row_id),
            FieldKind::FirstName => Value::Text(String::from(self.first_name())),
            FieldKind::LastName => Value::Text(String::from(self.last_name())),
            FieldKind::FullName => {
                let first = self.first_name();
                let last = self.last_name();
                Value::Text(format!("{first} {last}"))
            }
            FieldKind::Email => {
                let first = slugify(self.first_name());
                let last = slugify(self.last_name());
                let number = digits(self.rng, 2);
                Value::Text(format!("{first}.{last}{number}@example.com"))
            }
            FieldKind::Username => {
                let first = slugify(self.first_name());
                let last = slugify(self.last_name());
                let number = digits(self.rng, 3);
                Value::Text(format!("{first}.{last}{number}"))
            }
            FieldKind::City => {
                let city = if self.is_indonesian() {
                    pick(self.rng, ID_CITIES)
                } else {
                    pick(self.rng, EN_CITIES)
                };
                Value::Text(String::from(city))
            }
            FieldKind::Company => {
                let company = if self.is_indonesian() {
                    let core = pick(self.rng, ID_COMPANY_CORES);
                    let suffix = pick(self.rng, ID_COMPANY_SUFFIXES);
                    let form = pick(self.rng, &["PT", "CV"]);
                    format!("{form} {core} {suffix}")
                } else {
                    let core = pick(self.rng, EN_COMPANY_CORES);
                    let suffix = pick(self.rng, EN_COMPANY_SUFFIXES);
                    format!("{core} {suffix}")
                };
                Value::Text(company)
            }
            FieldKind::IntRange(min, max) => Value::Int(self.int_range(min, max)),
            FieldKind::Bool => Value::Bool(self.rng.next_below(2) == 0),
            FieldKind::Uuid => Value::Text(self.uuid()),
            FieldKind::Word => {
                let word = if self.is_indonesian() {
                    pick(self.rng, ID_WORDS)
                } else {
                    pick(self.rng, EN_WORDS)
                };
                Value::Text(String::from(word))
            }
            FieldKind::ForeignKey(table_index) => {
                // Validated before generation; this is a defensive
                // re-check so a bad key can never panic or dangle.
                let Some(ids) = parent_ids.get(table_index).filter(|ids| !ids.is_empty()) else {
                    return Err(Error::InvalidArgument {
                        message: format!(
                            "foreign key references table index {table_index}, \
                             which has no generated ids"
                        ),
                    });
                };
                Value::Int(ids[self.rng.next_index(ids.len())])
            }
        };
        Ok(value)
    }

    /// Validate every foreign key before generating anything, so a
    /// bad schema fails without consuming RNG output.
    fn validate(tables: &[TableSpec]) -> Result<()> {
        for (index, table) in tables.iter().enumerate() {
            for field in &table.fields {
                if let FieldKind::ForeignKey(target) = field.kind {
                    if target >= index {
                        return Err(Error::InvalidArgument {
                            message: format!(
                                "field '{}' of table '{}' is a foreign key to table \
                                 index {target}, but only earlier tables (index < \
                                 {index}) can be referenced",
                                field.name, table.name
                            ),
                        });
                    }
                    let parent = &tables[target];
                    if !parent.has_id() {
                        return Err(Error::InvalidArgument {
                            message: format!(
                                "field '{}' of table '{}' references table '{}', \
                                 which has no Id field",
                                field.name, table.name, parent.name
                            ),
                        });
                    }
                    if parent.count == 0 {
                        return Err(Error::InvalidArgument {
                            message: format!(
                                "field '{}' of table '{}' references table '{}', \
                                 which generates zero rows",
                                field.name, table.name, parent.name
                            ),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Generate all tables in order, returning `(table name, rows)`
    /// pairs in schema order.
    ///
    /// `Id` fields auto-increment from 1 within each table.
    /// `ForeignKey(t)` picks a random generated id from table `t`,
    /// so referential integrity holds by construction.
    ///
    /// # Errors
    /// Returns [`Error::InvalidArgument`] if a foreign key references
    /// its own table or a later table, a table without an `Id`
    /// field, or a table with zero rows. Validation happens before
    /// any generation, so a failed call consumes no RNG output.
    pub fn generate(&mut self, tables: &[TableSpec]) -> Result<Vec<(String, Vec<Record>)>> {
        Self::validate(tables)?;
        let mut generated: Vec<(String, Vec<Record>)> = Vec::with_capacity(tables.len());
        let mut parent_ids: Vec<Vec<i64>> = Vec::with_capacity(tables.len());
        for table in tables {
            let mut records = Vec::with_capacity(table.count);
            for row in 0..table.count {
                let row_id = i64::try_from(row + 1).unwrap_or(i64::MAX);
                let mut fields = Vec::with_capacity(table.fields.len());
                for field in &table.fields {
                    let value = self.field_value(field.kind, row_id, &parent_ids)?;
                    fields.push((field.name.clone(), value));
                }
                records.push(Record { fields });
            }
            // Collect this table's ids (from its first Id field) so
            // later tables can reference them.
            let ids = table
                .fields
                .iter()
                .find(|field| field.kind == FieldKind::Id)
                .map_or_else(Vec::new, |id_field| {
                    records
                        .iter()
                        .filter_map(|record| match record.get(&id_field.name) {
                            Some(Value::Int(id)) => Some(*id),
                            _ => None,
                        })
                        .collect()
                });
            parent_ids.push(ids);
            generated.push((table.name.clone(), records));
        }
        Ok(generated)
    }

    /// Generate all tables and serialize the whole database as one
    /// JSON object: `{"users":[{"id":1,...}],"posts":[...]}`.
    ///
    /// # Errors
    /// Same as [`Schema::generate`]: [`Error::InvalidArgument`] for
    /// an invalid foreign key.
    pub fn records_json(&mut self, tables: &[TableSpec]) -> Result<String> {
        let generated = self.generate(tables)?;
        let mut out = String::from("{");
        for (index, (name, records)) in generated.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&quote_json(name));
            out.push_str(":[");
            for (row_index, record) in records.iter().enumerate() {
                if row_index > 0 {
                    out.push(',');
                }
                out.push_str(&record.to_json());
            }
            out.push(']');
        }
        out.push('}');
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    /// users (id, name, email) <- posts (id, `author_id`, title word).
    fn sample_schema() -> Vec<TableSpec> {
        alloc::vec![
            TableSpec::new(
                "users",
                5,
                alloc::vec![
                    FieldSpec::new("id", FieldKind::Id),
                    FieldSpec::new("name", FieldKind::FullName),
                    FieldSpec::new("email", FieldKind::Email),
                    FieldSpec::new("username", FieldKind::Username),
                    FieldSpec::new("city", FieldKind::City),
                    FieldSpec::new("company", FieldKind::Company),
                    FieldSpec::new("age", FieldKind::IntRange(18, 90)),
                    FieldSpec::new("active", FieldKind::Bool),
                    FieldSpec::new("uuid", FieldKind::Uuid),
                ],
            ),
            TableSpec::new(
                "posts",
                20,
                alloc::vec![
                    FieldSpec::new("id", FieldKind::Id),
                    FieldSpec::new("author_id", FieldKind::ForeignKey(0)),
                    FieldSpec::new("tag", FieldKind::Word),
                ],
            ),
        ]
    }

    #[test]
    fn ids_sequential_and_foreign_keys_resolve() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut schema = Schema::new(&mut rng, Locale::default());
        let generated = schema.generate(&sample_schema()).unwrap();
        assert_eq!(generated.len(), 2);
        assert_eq!(generated[0].0, "users");
        assert_eq!(generated[1].0, "posts");

        let users = &generated[0].1;
        assert_eq!(users.len(), 5);
        let mut user_ids = Vec::new();
        for (index, user) in users.iter().enumerate() {
            let expected = i64::try_from(index + 1).unwrap();
            assert_eq!(user.get("id"), Some(&Value::Int(expected)));
            user_ids.push(expected);
            match user.get("email") {
                Some(Value::Text(email)) => {
                    assert!(email.ends_with("@example.com"), "email {email}");
                    assert!(email.contains('.'), "email {email}");
                }
                other => panic!("unexpected email value {other:?}"),
            }
            match user.get("age") {
                Some(Value::Int(age)) => assert!((18..=90).contains(age)),
                other => panic!("unexpected age value {other:?}"),
            }
            match user.get("uuid") {
                Some(Value::Text(uuid)) => {
                    assert_eq!(uuid.len(), 36);
                    assert_eq!(&uuid[8..9], "-");
                    assert_eq!(&uuid[13..14], "-");
                    assert_eq!(&uuid[14..15], "4");
                    assert_eq!(&uuid[18..19], "-");
                    assert_eq!(&uuid[23..24], "-");
                }
                other => panic!("unexpected uuid value {other:?}"),
            }
            assert!(user.get("missing").is_none());
        }

        let posts = &generated[1].1;
        assert_eq!(posts.len(), 20);
        for (index, post) in posts.iter().enumerate() {
            let expected = i64::try_from(index + 1).unwrap();
            assert_eq!(post.get("id"), Some(&Value::Int(expected)));
            match post.get("author_id") {
                Some(Value::Int(author_id)) => {
                    assert!(
                        user_ids.contains(author_id),
                        "author_id {author_id} not in {user_ids:?}"
                    );
                }
                other => panic!("unexpected author_id value {other:?}"),
            }
        }
    }

    #[test]
    fn bad_foreign_keys_error() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut schema = Schema::new(&mut rng, Locale::default());

        // Self-reference.
        let self_ref = alloc::vec![TableSpec::new(
            "nodes",
            3,
            alloc::vec![
                FieldSpec::new("id", FieldKind::Id),
                FieldSpec::new("parent_id", FieldKind::ForeignKey(0)),
            ],
        )];
        assert!(matches!(
            schema.generate(&self_ref),
            Err(Error::InvalidArgument { .. })
        ));

        // Forward reference.
        let forward = alloc::vec![
            TableSpec::new(
                "posts",
                3,
                alloc::vec![
                    FieldSpec::new("id", FieldKind::Id),
                    FieldSpec::new("author_id", FieldKind::ForeignKey(1)),
                ],
            ),
            TableSpec::new("users", 3, alloc::vec![FieldSpec::new("id", FieldKind::Id)]),
        ];
        assert!(schema.generate(&forward).is_err());

        // Parent without an Id field.
        let no_id = alloc::vec![
            TableSpec::new(
                "users",
                3,
                alloc::vec![FieldSpec::new("name", FieldKind::FirstName)],
            ),
            TableSpec::new(
                "posts",
                3,
                alloc::vec![FieldSpec::new("author_id", FieldKind::ForeignKey(0))],
            ),
        ];
        assert!(schema.generate(&no_id).is_err());

        // Parent with zero rows.
        let zero_rows = alloc::vec![
            TableSpec::new("users", 0, alloc::vec![FieldSpec::new("id", FieldKind::Id)]),
            TableSpec::new(
                "posts",
                3,
                alloc::vec![FieldSpec::new("author_id", FieldKind::ForeignKey(0))],
            ),
        ];
        assert!(schema.generate(&zero_rows).is_err());
        assert!(schema.records_json(&zero_rows).is_err());
    }

    #[test]
    fn json_shape_and_escaping() {
        let mut rng = DeterministicRng::from_seed(99);
        let mut schema = Schema::new(&mut rng, Locale::default());
        let json = schema.records_json(&sample_schema()).unwrap();
        assert!(json.starts_with("{\"users\":[{\"id\":1,"), "json {json}");
        assert!(
            json.contains("],\"posts\":[{\"id\":1,\"author_id\":"),
            "json {json}"
        );
        assert!(json.ends_with("]}"), "json {json}");
        assert!(json.contains("@example.com"), "json {json}");

        assert_eq!(schema.records_json(&[]).unwrap(), "{}");
        assert_eq!(schema.generate(&[]).unwrap().len(), 0);

        let record = Record {
            fields: alloc::vec![
                (String::from("id"), Value::Int(1)),
                (String::from("ok"), Value::Bool(true)),
                (
                    String::from("text"),
                    Value::Text(String::from("a\"b\\c\nd\u{0001}")),
                ),
            ],
        };
        assert_eq!(
            record.to_json(),
            "{\"id\":1,\"ok\":true,\"text\":\"a\\\"b\\\\c\\nd\\u0001\"}"
        );
        assert_eq!(Value::Int(-3).to_json(), "-3");
        assert_eq!(Value::Bool(false).as_string(), "false");
        assert_eq!(Value::Text(String::from("x")).as_string(), "x");
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(1234);
        let mut rng_b = DeterministicRng::from_seed(1234);
        let mut a = Schema::new(&mut rng_a, Locale::default());
        let mut b = Schema::new(&mut rng_b, Locale::default());
        assert_eq!(
            a.records_json(&sample_schema()).unwrap(),
            b.records_json(&sample_schema()).unwrap()
        );
    }
}
