//! Miscellaneous generators that do not (yet) justify their own module.
//!
//! Grouping rationale: avatar, weather, demographic, measurement,
//! barcode, file/system, and game/lottery values are each small,
//! mostly list- or pattern-based generators. Keeping them together in
//! one `misc` module avoids a proliferation of tiny sibling modules
//! while the API is still settling; any group that grows substantial
//! locale data or coherent record types should graduate to its own
//! module (see `docs/ADDING_A_MODULE.md`) without changing method
//! names. Health-flavoured demographic values such as blood type are
//! deliberately excluded here; they belong to a future health module.
//!
//! Locale handling: demographic labels, occupations, weather
//! conditions, and measurement units are localized for `en_US` and
//! `id_ID`; any other locale falls back to the English lists.
//! Barcodes, files, and games are locale-independent by nature.
//!
//! Provenance: every list in this file is a curated set of common
//! generic terms written for unifake. Avatar URLs use the reserved
//! `example.com` domain (RFC 2606), never a real avatar service, so
//! generated values cannot accidentally fetch a real person's photo.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, lower_letters, pattern, pick, slugify, upper_letters};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Weather conditions for `en_US`.
const EN_WEATHER: &[&str] = &[
    "Sunny",
    "Partly cloudy",
    "Cloudy",
    "Overcast",
    "Light rain",
    "Heavy rain",
    "Thunderstorms",
    "Drizzle",
    "Foggy",
    "Windy",
    "Clear",
    "Snow showers",
    "Hail",
    "Humid",
    "Scattered showers",
];

/// Weather conditions for `id_ID`.
const ID_WEATHER: &[&str] = &[
    "Cerah",
    "Cerah berawan",
    "Berawan",
    "Mendung",
    "Hujan ringan",
    "Hujan lebat",
    "Hujan petir",
    "Gerimis",
    "Berkabut",
    "Berangin",
    "Panas terik",
    "Hujan lokal",
    "Lembap",
    "Berawan tebal",
];

/// Gender labels for `en_US`.
const EN_GENDERS: &[&str] = &["Female", "Male", "Non-binary"];

/// Gender labels for `id_ID`.
const ID_GENDERS: &[&str] = &["Perempuan", "Laki-laki", "Non-biner"];

/// Marital statuses for `en_US`.
const EN_MARITAL: &[&str] = &["Single", "Married", "Divorced", "Widowed", "Separated"];

/// Marital statuses for `id_ID` (civil-registration wording).
const ID_MARITAL: &[&str] = &["Belum Menikah", "Menikah", "Cerai Hidup", "Cerai Mati"];

/// Occupations for `en_US` (this module's own list, independent of
/// the company module's job titles).
const EN_OCCUPATIONS: &[&str] = &[
    "Teacher",
    "Nurse",
    "Software Engineer",
    "Electrician",
    "Plumber",
    "Farmer",
    "Chef",
    "Driver",
    "Accountant",
    "Designer",
    "Mechanic",
    "Pharmacist",
    "Architect",
    "Journalist",
    "Librarian",
    "Carpenter",
    "Dentist",
    "Photographer",
    "Translator",
    "Firefighter",
    "Paramedic",
    "Surveyor",
    "Baker",
    "Tailor",
    "Fisherman",
    "Welder",
    "Barber",
    "Cashier",
    "Engineer",
    "Scientist",
];

/// Occupations for `id_ID`.
const ID_OCCUPATIONS: &[&str] = &[
    "Guru",
    "Perawat",
    "Insinyur Perangkat Lunak",
    "Teknisi Listrik",
    "Tukang Ledeng",
    "Petani",
    "Koki",
    "Sopir",
    "Akuntan",
    "Desainer",
    "Mekanik",
    "Apoteker",
    "Arsitek",
    "Wartawan",
    "Pustakawan",
    "Tukang Kayu",
    "Dokter Gigi",
    "Fotografer",
    "Penerjemah",
    "Pemadam Kebakaran",
    "Paramedis",
    "Juru Ukur",
    "Tukang Roti",
    "Penjahit",
    "Nelayan",
    "Tukang Las",
    "Tukang Cukur",
    "Kasir",
    "Insinyur",
    "Ilmuwan",
    "Pedagang",
    "Pegawai Negeri",
];

/// Length units for `en_US` (metric and imperial mixed).
const EN_LENGTH_UNITS: &[&str] = &[
    "millimeter",
    "centimeter",
    "meter",
    "kilometer",
    "inch",
    "foot",
    "yard",
    "mile",
];

/// Length units for `id_ID` (metric only).
const ID_LENGTH_UNITS: &[&str] = &["milimeter", "sentimeter", "meter", "kilometer"];

/// Mass units for `en_US` (metric and imperial mixed).
const EN_MASS_UNITS: &[&str] = &["gram", "kilogram", "tonne", "ounce", "pound", "stone"];

/// Mass units for `id_ID` (metric only).
const ID_MASS_UNITS: &[&str] = &["gram", "kilogram", "kuintal", "ton"];

/// Temperature units for `en_US`.
const EN_TEMPERATURE_UNITS: &[&str] = &["Celsius", "Fahrenheit", "Kelvin"];

/// Temperature units for `id_ID`.
const ID_TEMPERATURE_UNITS: &[&str] = &["Celsius", "Kelvin"];

/// Clothing sizes (letter scale, locale-independent).
const CLOTHING_SIZES: &[&str] = &["XS", "S", "M", "L", "XL", "XXL", "XXXL"];

/// `Code 39` payload charset: digits, uppercase letters, and the
/// symbols `-`, `.`, `$`, `/`, `+`, `%` (space is legal in the
/// symbology but omitted so values stay token-friendly).
const CODE39_CHARS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-.$/+%";

/// Common file extensions (no leading dot).
const FILE_EXTENSIONS: &[&str] = &[
    "txt", "md", "pdf", "csv", "json", "xml", "html", "css", "js", "ts", "rs", "py", "go", "png",
    "jpg", "gif", "svg", "mp3", "mp4", "zip", "tar", "gz", "log", "sql", "yaml", "toml", "docx",
    "xlsx", "pptx",
];

/// Common MIME types.
const MIME_TYPES: &[&str] = &[
    "text/plain",
    "text/html",
    "text/css",
    "text/csv",
    "application/json",
    "application/xml",
    "application/pdf",
    "application/zip",
    "application/octet-stream",
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/svg+xml",
    "audio/mpeg",
    "video/mp4",
    "application/msword",
    "application/vnd.ms-excel",
];

/// Words used to build plausible file and directory names.
const FILE_WORDS: &[&str] = &[
    "report",
    "summary",
    "invoice",
    "backup",
    "archive",
    "notes",
    "draft",
    "final",
    "budget",
    "schedule",
    "project",
    "assets",
    "images",
    "documents",
    "downloads",
    "shared",
    "private",
    "exports",
    "uploads",
    "data",
    "config",
    "logs",
    "photos",
    "receipts",
    "contracts",
    "presentations",
    "spreadsheets",
    "templates",
    "research",
    "meetings",
];

/// Playing-card ranks, ace through king.
const CARD_RANKS: &[&str] = &[
    "Ace", "2", "3", "4", "5", "6", "7", "8", "9", "10", "Jack", "Queen", "King",
];

/// Playing-card suits.
const CARD_SUITS: &[&str] = &["Spades", "Hearts", "Diamonds", "Clubs"];

/// Chess pieces.
const CHESS_PIECES: &[&str] = &["King", "Queen", "Rook", "Bishop", "Knight", "Pawn"];

/// Miscellaneous generator. Obtain via the `Faker` accessor for this
/// module.
///
/// The methods are grouped by theme (avatar, weather, demographic,
/// measurement, barcode, file/system, game/lottery); see the module
/// documentation for why these groups share one module.
#[derive(Debug)]
pub struct Misc<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Misc<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Whether this generator produces `id_ID` flavored values.
    fn is_id(&self) -> bool {
        self.locale.code() == "id_ID"
    }

    // -- Avatar ------------------------------------------------------

    /// A placeholder avatar URL such as
    /// `https://example.com/avatar/483920.png`. The reserved
    /// `example.com` domain is used on purpose: the URL identifies a
    /// stable fake avatar but never resolves to a real service.
    #[must_use]
    pub fn avatar_url(&mut self) -> String {
        format!("https://example.com/avatar/{}.png", digits(self.rng, 6))
    }

    /// An initials-avatar URL in the style of initials-avatar
    /// services, but on the reserved `example.com` domain, e.g.
    /// `https://example.com/avatar/initials/JD.png?name=John+Doe&background=3fa9c1`.
    ///
    /// Initials are the first letters of the first two words of
    /// `name`, uppercased; an empty or punctuation-only name falls
    /// back to `Anonymous`. The background color is drawn from the
    /// RNG, so the same name yields different URLs across a sequence.
    #[must_use]
    pub fn avatar_initials_url(&mut self, name: &str) -> String {
        let mut initials = String::new();
        let mut query = String::new();
        for word in name.split_whitespace() {
            let cleaned: String = word.chars().filter(char::is_ascii_alphanumeric).collect();
            if cleaned.is_empty() {
                continue;
            }
            if initials.len() < 2 {
                if let Some(first) = cleaned.chars().next() {
                    initials.push(first.to_ascii_uppercase());
                }
            }
            if !query.is_empty() {
                query.push('+');
            }
            query.push_str(&cleaned);
        }
        if initials.is_empty() {
            initials.push('A');
            query = "Anonymous".to_string();
        }
        let mut background = String::with_capacity(6);
        for _ in 0..6 {
            background.push(char::from(b"0123456789abcdef"[self.rng.next_index(16)]));
        }
        format!(
            "https://example.com/avatar/initials/{initials}.png?name={query}&background={background}"
        )
    }

    // -- Weather -----------------------------------------------------

    /// A weather condition such as `Partly cloudy` (`Berawan` for
    /// `id_ID`).
    #[must_use]
    pub fn weather_condition(&mut self) -> &'static str {
        if self.is_id() {
            pick(self.rng, ID_WEATHER)
        } else {
            pick(self.rng, EN_WEATHER)
        }
    }

    /// A temperature in degrees Celsius with one decimal, formatted
    /// such as `23.5°C`, drawn uniformly from `min..=max`.
    ///
    /// If `min > max` the bounds are swapped, so the result always
    /// lies between the two values (inclusive).
    #[must_use]
    pub fn temperature_c(&mut self, min: i32, max: i32) -> String {
        let (low, high) = if min <= max { (min, max) } else { (max, min) };
        // Work in tenths of a degree to stay integer-only and exact.
        let low_tenths = i64::from(low) * 10;
        let span = u64::try_from(i64::from(high) * 10 - low_tenths).unwrap_or(0);
        let offset = i64::try_from(self.rng.next_below(span + 1)).unwrap_or(0);
        let tenths = low_tenths + offset;
        let sign = if tenths < 0 { "-" } else { "" };
        let magnitude = tenths.unsigned_abs();
        format!("{sign}{}.{}°C", magnitude / 10, magnitude % 10)
    }

    /// Relative humidity as a percent, `0..=100`.
    #[must_use]
    pub fn humidity_percent(&mut self) -> u8 {
        u8::try_from(self.rng.next_below(101)).unwrap_or(0)
    }

    /// Wind speed in kilometres per hour, `0..=120`.
    #[must_use]
    pub fn wind_speed_kmh(&mut self) -> u16 {
        u16::try_from(self.rng.next_below(121)).unwrap_or(0)
    }

    // -- Demographic -------------------------------------------------

    /// A gender label such as `Female` (`Perempuan` for `id_ID`).
    #[must_use]
    pub fn gender_label(&mut self) -> &'static str {
        if self.is_id() {
            pick(self.rng, ID_GENDERS)
        } else {
            pick(self.rng, EN_GENDERS)
        }
    }

    /// A marital status such as `Married` (`Menikah` for `id_ID`).
    #[must_use]
    pub fn marital_status(&mut self) -> &'static str {
        if self.is_id() {
            pick(self.rng, ID_MARITAL)
        } else {
            pick(self.rng, EN_MARITAL)
        }
    }

    /// An occupation such as `Teacher` (`Guru` for `id_ID`), from
    /// this module's own list.
    #[must_use]
    pub fn occupation(&mut self) -> &'static str {
        if self.is_id() {
            pick(self.rng, ID_OCCUPATIONS)
        } else {
            pick(self.rng, EN_OCCUPATIONS)
        }
    }

    // -- Measurement -------------------------------------------------

    /// A length unit name such as `kilometer`; `en_US` mixes metric
    /// and imperial units, `id_ID` is metric only.
    #[must_use]
    pub fn length_unit(&mut self) -> &'static str {
        if self.is_id() {
            pick(self.rng, ID_LENGTH_UNITS)
        } else {
            pick(self.rng, EN_LENGTH_UNITS)
        }
    }

    /// A mass unit name such as `kilogram`; `en_US` mixes metric and
    /// imperial units, `id_ID` is metric only.
    #[must_use]
    pub fn mass_unit(&mut self) -> &'static str {
        if self.is_id() {
            pick(self.rng, ID_MASS_UNITS)
        } else {
            pick(self.rng, EN_MASS_UNITS)
        }
    }

    /// A temperature unit name: `Celsius`, `Fahrenheit`, or `Kelvin`
    /// (`Fahrenheit` is not offered for `id_ID`).
    #[must_use]
    pub fn temperature_unit(&mut self) -> &'static str {
        if self.is_id() {
            pick(self.rng, ID_TEMPERATURE_UNITS)
        } else {
            pick(self.rng, EN_TEMPERATURE_UNITS)
        }
    }

    /// A letter clothing size: `XS`, `S`, `M`, `L`, `XL`, `XXL`, or
    /// `XXXL`.
    #[must_use]
    pub fn clothing_size(&mut self) -> &'static str {
        pick(self.rng, CLOTHING_SIZES)
    }

    /// A European shoe size, `35..=48`.
    #[must_use]
    pub fn shoe_size_eu(&mut self) -> u8 {
        35 + u8::try_from(self.rng.next_below(14)).unwrap_or(0)
    }

    // -- Barcode -----------------------------------------------------

    /// A valid EAN-13 barcode: 13 digits whose final digit is the
    /// correct modulo-10 check digit for the first twelve.
    #[must_use]
    pub fn ean13(&mut self) -> String {
        let payload = digits(self.rng, 12);
        let check = ean13_check_digit(&payload);
        format!("{payload}{check}")
    }

    /// A valid UPC-A barcode: 12 digits whose final digit is the
    /// correct modulo-10 check digit for the first eleven.
    #[must_use]
    pub fn upc(&mut self) -> String {
        let payload = digits(self.rng, 11);
        let check = upc_check_digit(&payload);
        format!("{payload}{check}")
    }

    /// A `Code 39` barcode value such as `*K7-2QX4P9*`: a 9-character
    /// payload from the `Code 39` charset (digits, uppercase letters,
    /// `-`, `.`, `$`, `/`, `+`, `%`) wrapped in the `*` start/stop
    /// characters.
    #[must_use]
    pub fn code39(&mut self) -> String {
        // Two pattern-generated blocks joined by a charset symbol keep
        // the value readable while covering letters and digits.
        let left = pattern(self.rng, "??##");
        let right = upper_letters(self.rng, 2) + &digits(self.rng, 2);
        let symbol = char::from(CODE39_CHARS[self.rng.next_index(CODE39_CHARS.len())]);
        format!("*{left}{symbol}{right}*")
    }

    // -- File / system -----------------------------------------------

    /// A plausible file name with extension `ext`, such as
    /// `report-4839.pdf`. A leading dot on `ext` is optional and the
    /// extension is lowercased and stripped of non-alphanumerics; an
    /// empty or punctuation-only `ext` yields a name with no
    /// extension.
    #[must_use]
    pub fn file_name(&mut self, ext: &str) -> String {
        let word = slugify(pick(self.rng, FILE_WORDS));
        let suffix = digits(self.rng, 4);
        let cleaned: String = ext
            .trim_start_matches('.')
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if cleaned.is_empty() {
            format!("{word}-{suffix}")
        } else {
            format!("{word}-{suffix}.{cleaned}")
        }
    }

    /// A common file extension without the dot, such as `pdf`.
    #[must_use]
    pub fn file_extension(&mut self) -> &'static str {
        pick(self.rng, FILE_EXTENSIONS)
    }

    /// A common MIME type such as `application/json`. Independent of
    /// [`Misc::file_extension`]: the two are not guaranteed to match.
    #[must_use]
    pub fn mime_type(&mut self) -> &'static str {
        pick(self.rng, MIME_TYPES)
    }

    /// A POSIX-style directory path such as
    /// `/home/alice/documents/projects`.
    #[must_use]
    pub fn directory_path(&mut self) -> String {
        let user = lower_letters(self.rng, 6);
        let first = slugify(pick(self.rng, FILE_WORDS));
        let second = slugify(pick(self.rng, FILE_WORDS));
        format!("/home/{user}/{first}/{second}")
    }

    /// A plausible file size in bytes, `0..=100_000_000` (100 MB).
    #[must_use]
    pub fn file_size_bytes(&mut self) -> u64 {
        self.rng.next_below(100_000_001)
    }

    // -- Game / lottery ----------------------------------------------

    /// `count` distinct lottery numbers drawn from `1..=max`, sorted
    /// ascending.
    ///
    /// `count` is clamped to `max`, so asking for more numbers than
    /// exist returns every number in `1..=max`; `count == 0` or
    /// `max == 0` returns an empty vector.
    #[must_use]
    pub fn lottery_numbers(&mut self, count: usize, max: u64) -> Vec<u64> {
        if count == 0 || max == 0 {
            return Vec::new();
        }
        let wanted = u64::try_from(count).unwrap_or(u64::MAX).min(max);
        let mut numbers: Vec<u64> = Vec::new();
        if max <= 1_000_000 {
            // Sampling without replacement via the RNG's partial
            // Fisher-Yates; `max` fits in `usize` at this bound.
            let len = usize::try_from(max).unwrap_or(0);
            let take = usize::try_from(wanted).unwrap_or(0);
            numbers = self
                .rng
                .sample_indices(len, take)
                .into_iter()
                .map(|index| u64::try_from(index).unwrap_or(0) + 1)
                .collect();
        } else {
            // Huge ranges: rejection sampling avoids allocating a
            // vector of size `max`. Collisions are rare because
            // `wanted <= count` is caller-bounded in practice.
            while u64::try_from(numbers.len()).unwrap_or(u64::MAX) < wanted {
                let candidate = self.rng.next_below(max) + 1;
                if !numbers.contains(&candidate) {
                    numbers.push(candidate);
                }
            }
        }
        numbers.sort_unstable();
        numbers
    }

    /// A die roll in `1..=sides`. `sides == 0` is treated as a
    /// one-sided die and always returns `1`.
    #[must_use]
    pub fn dice(&mut self, sides: u64) -> u64 {
        self.rng.next_below(sides.max(1)) + 1
    }

    /// A coin flip: `heads` or `tails`.
    #[must_use]
    pub fn coin_flip(&mut self) -> &'static str {
        if self.rng.next_below(2) == 0 {
            "heads"
        } else {
            "tails"
        }
    }

    /// A playing card such as `Ace of Spades` or `10 of Hearts`.
    #[must_use]
    pub fn playing_card(&mut self) -> String {
        let rank = pick(self.rng, CARD_RANKS);
        let suit = pick(self.rng, CARD_SUITS);
        format!("{rank} of {suit}")
    }

    /// A chess piece name: `King`, `Queen`, `Rook`, `Bishop`,
    /// `Knight`, or `Pawn`.
    #[must_use]
    pub fn chess_piece(&mut self) -> &'static str {
        pick(self.rng, CHESS_PIECES)
    }
}

/// EAN-13 check digit for a 12-digit payload: digits in odd
/// positions (from the left, 1-based) weigh 1, even positions weigh 3.
fn ean13_check_digit(payload: &str) -> u32 {
    let sum: u32 = payload
        .bytes()
        .enumerate()
        .map(|(index, byte)| {
            let digit = u32::from(byte.wrapping_sub(b'0'));
            if index % 2 == 0 {
                digit
            } else {
                digit * 3
            }
        })
        .sum();
    (10 - sum % 10) % 10
}

/// UPC-A check digit for an 11-digit payload: digits in odd
/// positions (from the left, 1-based) weigh 3, even positions weigh 1.
fn upc_check_digit(payload: &str) -> u32 {
    let sum: u32 = payload
        .bytes()
        .enumerate()
        .map(|(index, byte)| {
            let digit = u32::from(byte.wrapping_sub(b'0'));
            if index % 2 == 0 {
                digit * 3
            } else {
                digit
            }
        })
        .sum();
    (10 - sum % 10) % 10
}

#[cfg(test)]
mod tests {
    use super::{
        Misc, CARD_RANKS, CARD_SUITS, CHESS_PIECES, CLOTHING_SIZES, CODE39_CHARS, FILE_EXTENSIONS,
        MIME_TYPES,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    /// Verify a full EAN-13/UPC-A code: weighting every digit except
    /// the last with `first_weight` alternating 1/3 must reproduce
    /// the check digit.
    fn check_digit_valid(code: &str, first_weight: u32) -> bool {
        let bytes = code.as_bytes();
        let mut sum = 0_u32;
        for (index, byte) in bytes[..bytes.len() - 1].iter().enumerate() {
            let digit = u32::from(byte - b'0');
            let weight = if index % 2 == 0 {
                first_weight
            } else {
                4 - first_weight
            };
            sum += digit * weight;
        }
        (10 - sum % 10) % 10 == u32::from(bytes[bytes.len() - 1] - b'0')
    }

    #[test]
    fn avatar_urls_use_example_domain() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut misc = Misc::new(&mut rng, Locale::default());
        for _ in 0..100 {
            let url = misc.avatar_url();
            assert!(url.starts_with("https://example.com/avatar/"), "bad: {url}");
            assert_eq!(&url[url.len() - 4..], ".png", "bad: {url}");
            let seed = &url["https://example.com/avatar/".len()..url.len() - 4];
            assert_eq!(seed.len(), 6);
            assert!(seed.chars().all(|c| c.is_ascii_digit()));
        }
        let initials = misc.avatar_initials_url("John Doe");
        assert!(
            initials.starts_with("https://example.com/avatar/initials/JD.png?name=John+Doe"),
            "bad: {initials}"
        );
        let single = misc.avatar_initials_url("Madonna");
        assert!(
            single.contains("/initials/M.png?name=Madonna"),
            "bad: {single}"
        );
        let empty = misc.avatar_initials_url("  !!!  ");
        assert!(
            empty.contains("/initials/A.png?name=Anonymous"),
            "bad: {empty}"
        );
    }

    #[test]
    fn weather_values_in_range() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut misc = Misc::new(&mut rng, Locale::default());
        for _ in 0..500 {
            assert_ne!(misc.weather_condition(), "");
            assert!(misc.humidity_percent() <= 100);
            assert!(misc.wind_speed_kmh() <= 120);
            let temp = misc.temperature_c(-10, 35);
            assert!(temp.ends_with("°C"), "bad temp: {temp}");
            let value: f64 = temp.trim_end_matches("°C").parse().unwrap();
            assert!(
                (-10.0..=35.0).contains(&value),
                "temp out of range: {value}"
            );
        }
        // Swapped and equal bounds behave sanely.
        let swapped = misc.temperature_c(35, -10);
        let value: f64 = swapped.trim_end_matches("°C").parse().unwrap();
        assert!((-10.0..=35.0).contains(&value));
        assert_eq!(misc.temperature_c(20, 20), "20.0°C");
        assert_eq!(misc.temperature_c(-5, -5), "-5.0°C");
    }

    #[test]
    fn demographic_and_measurement_labels() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut misc = Misc::new(&mut rng, Locale::default());
        for _ in 0..200 {
            assert_ne!(misc.gender_label(), "");
            assert_ne!(misc.marital_status(), "");
            assert_ne!(misc.occupation(), "");
            assert_ne!(misc.length_unit(), "");
            assert_ne!(misc.mass_unit(), "");
            assert!(["Celsius", "Fahrenheit", "Kelvin"].contains(&misc.temperature_unit()));
            assert!(CLOTHING_SIZES.contains(&misc.clothing_size()));
            assert!((35..=48).contains(&misc.shoe_size_eu()));
        }
    }

    #[cfg(feature = "locale-id-id")]
    #[test]
    fn id_id_labels_are_indonesian() {
        let mut rng = DeterministicRng::from_seed(11);
        let mut misc = Misc::new(&mut rng, Locale::IdId);
        for _ in 0..200 {
            assert!(super::ID_GENDERS.contains(&misc.gender_label()));
            assert!(super::ID_MARITAL.contains(&misc.marital_status()));
            assert!(super::ID_OCCUPATIONS.contains(&misc.occupation()));
            assert!(super::ID_WEATHER.contains(&misc.weather_condition()));
            // Metric only, no Fahrenheit.
            assert!(super::ID_LENGTH_UNITS.contains(&misc.length_unit()));
            assert!(super::ID_MASS_UNITS.contains(&misc.mass_unit()));
            assert_ne!(misc.temperature_unit(), "Fahrenheit");
        }
    }

    #[test]
    fn barcodes_are_valid() {
        let mut rng = DeterministicRng::from_seed(13);
        let mut misc = Misc::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let ean = misc.ean13();
            assert_eq!(ean.len(), 13, "bad ean13: {ean}");
            assert!(ean.chars().all(|c| c.is_ascii_digit()));
            assert!(check_digit_valid(&ean, 1), "bad ean13 check: {ean}");

            let upc = misc.upc();
            assert_eq!(upc.len(), 12, "bad upc: {upc}");
            assert!(upc.chars().all(|c| c.is_ascii_digit()));
            assert!(check_digit_valid(&upc, 3), "bad upc check: {upc}");

            let code = misc.code39();
            assert_eq!(code.len(), 11, "bad code39: {code}");
            assert!(code.starts_with('*') && code.ends_with('*'));
            assert!(
                code[1..code.len() - 1]
                    .bytes()
                    .all(|byte| CODE39_CHARS.contains(&byte)),
                "bad code39 charset: {code}"
            );
        }
        // Known-good reference codes validate under the same weights.
        assert!(check_digit_valid("5901234123457", 1));
        assert!(check_digit_valid("036000291452", 3));
    }

    #[test]
    fn file_values_are_plausible() {
        let mut rng = DeterministicRng::from_seed(17);
        let mut misc = Misc::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let name = misc.file_name("pdf");
            assert_eq!(&name[name.len() - 4..], ".pdf", "bad file name: {name}");
            let upper = misc.file_name(".TXT");
            assert_eq!(&upper[upper.len() - 4..], ".txt");
            assert!(!misc.file_name("").contains('.'));
            assert!(FILE_EXTENSIONS.contains(&misc.file_extension()));
            assert!(MIME_TYPES.contains(&misc.mime_type()));
            let path = misc.directory_path();
            assert!(path.starts_with("/home/"), "bad path: {path}");
            assert_eq!(path.matches('/').count(), 4, "bad path: {path}");
            assert!(misc.file_size_bytes() <= 100_000_000);
        }
    }

    #[test]
    fn games_are_in_range_and_distinct() {
        let mut rng = DeterministicRng::from_seed(19);
        let mut misc = Misc::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let numbers = misc.lottery_numbers(6, 49);
            assert_eq!(numbers.len(), 6);
            assert!(numbers.iter().all(|n| (1..=49).contains(n)));
            let mut sorted = numbers.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(numbers, sorted, "not distinct/sorted: {numbers:?}");
            assert!((1..=6).contains(&misc.dice(6)));
            assert!((1..=20).contains(&misc.dice(20)));
            assert!(["heads", "tails"].contains(&misc.coin_flip()));
            let card = misc.playing_card();
            let (rank, suit) = card.split_once(" of ").unwrap();
            assert!(CARD_RANKS.contains(&rank), "bad rank: {card}");
            assert!(CARD_SUITS.contains(&suit), "bad suit: {card}");
            assert!(CHESS_PIECES.contains(&misc.chess_piece()));
        }
        // Clamping and degenerate inputs.
        assert_eq!(misc.lottery_numbers(10, 5), alloc::vec![1, 2, 3, 4, 5]);
        assert_eq!(misc.lottery_numbers(0, 49).len(), 0);
        assert_eq!(misc.lottery_numbers(6, 0).len(), 0);
        assert_eq!(misc.dice(0), 1);
        assert_eq!(misc.dice(1), 1);
        // Huge range still yields distinct sorted values.
        let big = misc.lottery_numbers(5, u64::MAX);
        assert_eq!(big.len(), 5);
        let mut deduped = big.clone();
        deduped.dedup();
        assert_eq!(big, deduped);
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Misc::new(&mut rng_a, Locale::default());
        let mut b = Misc::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.avatar_url(), b.avatar_url());
            assert_eq!(a.ean13(), b.ean13());
            assert_eq!(a.upc(), b.upc());
            assert_eq!(a.code39(), b.code39());
            assert_eq!(a.lottery_numbers(6, 49), b.lottery_numbers(6, 49));
            assert_eq!(a.playing_card(), b.playing_card());
            assert_eq!(a.temperature_c(-5, 30), b.temperature_c(-5, 30));
        }
    }
}
