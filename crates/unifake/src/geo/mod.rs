//! Geo module: countries, capitals, currencies, continents,
//! coordinates, geohashes, time zones, units, chemical elements, and
//! languages.
//!
//! Data provenance: curated common reference facts (well-known
//! countries and capitals, the first chemical elements, major
//! languages and time zones) written for unifake, not copied from
//! incumbent faker lists. Unlike the locale-scoped modules, geo data
//! is worldwide; the locale is accepted for API uniformity and does
//! not currently change the output.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;

/// One country with its capital and currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CountryInfo {
    /// Country name, e.g. `"Indonesia"`.
    pub name: &'static str,
    /// ISO 3166-1 alpha-2 code, e.g. `"ID"`.
    pub code: &'static str,
    /// Capital city, e.g. `"Jakarta"`.
    pub capital: &'static str,
    /// ISO 4217 currency code, e.g. `"IDR"`.
    pub currency: &'static str,
}

/// One chemical element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Element {
    /// Element name, e.g. `"Iron"`.
    pub name: &'static str,
    /// Chemical symbol, e.g. `"Fe"`.
    pub symbol: &'static str,
    /// Atomic number (proton count), e.g. `26` for iron.
    pub atomic_number: u8,
}

/// One language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Language {
    /// Language name in English, e.g. `"Indonesian"`.
    pub name: &'static str,
    /// ISO 639-1 code, e.g. `"id"`.
    pub code: &'static str,
}

/// Geography / world-reference generator. Obtain via the faker's geo
/// accessor.
#[derive(Debug)]
pub struct Geo<'a> {
    rng: &'a mut DeterministicRng,
    #[allow(dead_code)] // locale does not scope worldwide data (yet)
    locale: Locale,
}

impl<'a> Geo<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Uniform float in `min..max` from the top 53 RNG bits
    /// (integer-derived, identical on every platform).
    fn coord(&mut self, min: f64, max: f64) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let unit = (self.rng.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0);
        min + unit * (max - min)
    }

    fn country_row(&mut self) -> &'static CountryRow {
        &COUNTRIES[self.rng.next_index(COUNTRIES.len())]
    }

    /// A random country with capital and currency, coherent within
    /// the record.
    pub fn country(&mut self) -> CountryInfo {
        let (name, code, capital, currency, _continent) = *self.country_row();
        CountryInfo {
            name,
            code,
            capital,
            currency,
        }
    }

    /// ISO 3166-1 alpha-2 code of a random country, e.g. `"JP"`.
    /// (Independent draw; use [`Geo::country`] for a coherent record.)
    pub fn country_code(&mut self) -> String {
        String::from(self.country_row().1)
    }

    /// Capital city of a random country.
    pub fn capital(&mut self) -> String {
        String::from(self.country_row().2)
    }

    /// ISO 4217 currency code of a random country, e.g. `"EUR"`.
    pub fn currency_code(&mut self) -> String {
        String::from(self.country_row().3)
    }

    /// Continent name, e.g. `"Asia"`, `"South America"`, `"Oceania"`.
    pub fn continent(&mut self) -> String {
        String::from(self.country_row().4)
    }

    /// Latitude in decimal degrees, `-90..90` (worldwide).
    pub fn latitude(&mut self) -> f64 {
        self.coord(-90.0, 90.0)
    }

    /// Longitude in decimal degrees, `-180..180` (worldwide).
    pub fn longitude(&mut self) -> f64 {
        self.coord(-180.0, 180.0)
    }

    /// A `(latitude, longitude)` pair in decimal degrees.
    pub fn coordinates(&mut self) -> (f64, f64) {
        (self.latitude(), self.longitude())
    }

    /// Geohash (base32) of a random point, `precision` characters
    /// long. Precision is clamped to `1..=12`; higher precision
    /// means a smaller cell (12 is centimetre-scale).
    pub fn geohash(&mut self, precision: usize) -> String {
        let precision = precision.clamp(1, 12);
        let (lat, lon) = self.coordinates();
        encode_geohash(lat, lon, precision)
    }

    /// IANA time-zone name, e.g. `"Asia/Jakarta"`, `"Europe/Berlin"`.
    pub fn timezone(&mut self) -> String {
        String::from(pick(self.rng, TIMEZONES))
    }

    /// Measurement unit as `"name (symbol)"`, e.g. `"kilogram (kg)"`,
    /// `"meter (m)"`. Covers length, mass, volume, time, and
    /// temperature.
    pub fn unit(&mut self) -> String {
        let (name, symbol) = UNITS[self.rng.next_index(UNITS.len())];
        format!("{name} ({symbol})")
    }

    /// A chemical element from the first 30 of the periodic table.
    pub fn element(&mut self) -> Element {
        let (name, symbol, atomic_number) = ELEMENTS[self.rng.next_index(ELEMENTS.len())];
        Element {
            name,
            symbol,
            atomic_number,
        }
    }

    /// A major world language with its ISO 639-1 code.
    pub fn language(&mut self) -> Language {
        let (name, code) = LANGUAGES[self.rng.next_index(LANGUAGES.len())];
        Language { name, code }
    }
}

/// Geohash base32 alphabet (note: `a`, `i`, `l`, `o` are excluded).
const GEOHASH_ALPHABET: &[u8; 32] = b"0123456789bcdefghjkmnpqrstuvwxyz";

/// Encode a coordinate as a geohash of `precision` characters by
/// repeatedly bisecting the longitude/latitude ranges, longitude bit
/// first.
fn encode_geohash(latitude: f64, longitude: f64, precision: usize) -> String {
    let (mut lat_min, mut lat_max) = (-90.0_f64, 90.0_f64);
    let (mut lon_min, mut lon_max) = (-180.0_f64, 180.0_f64);
    let mut hash = String::with_capacity(precision);
    let mut longitude_bit = true;
    while hash.len() < precision {
        let mut bits: u8 = 0;
        for _ in 0..5 {
            bits <<= 1;
            if longitude_bit {
                let mid = (lon_min + lon_max) / 2.0;
                if longitude >= mid {
                    bits |= 1;
                    lon_min = mid;
                } else {
                    lon_max = mid;
                }
            } else {
                let mid = (lat_min + lat_max) / 2.0;
                if latitude >= mid {
                    bits |= 1;
                    lat_min = mid;
                } else {
                    lat_max = mid;
                }
            }
            longitude_bit = !longitude_bit;
        }
        hash.push(char::from(GEOHASH_ALPHABET[usize::from(bits)]));
    }
    hash
}

/// One row of [`COUNTRIES`]: (name, alpha-2 code, capital, currency
/// code, continent).
type CountryRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// Countries as (name, alpha-2 code, capital, currency code,
/// continent). Curated common reference facts.
const COUNTRIES: &[CountryRow] = &[
    ("Indonesia", "ID", "Jakarta", "IDR", "Asia"),
    ("United States", "US", "Washington", "USD", "North America"),
    ("United Kingdom", "GB", "London", "GBP", "Europe"),
    ("Germany", "DE", "Berlin", "EUR", "Europe"),
    ("France", "FR", "Paris", "EUR", "Europe"),
    ("Japan", "JP", "Tokyo", "JPY", "Asia"),
    ("China", "CN", "Beijing", "CNY", "Asia"),
    ("India", "IN", "New Delhi", "INR", "Asia"),
    ("Australia", "AU", "Canberra", "AUD", "Oceania"),
    ("Canada", "CA", "Ottawa", "CAD", "North America"),
    ("Brazil", "BR", "Brasilia", "BRL", "South America"),
    ("Mexico", "MX", "Mexico City", "MXN", "North America"),
    ("Spain", "ES", "Madrid", "EUR", "Europe"),
    ("Italy", "IT", "Rome", "EUR", "Europe"),
    ("Netherlands", "NL", "Amsterdam", "EUR", "Europe"),
    ("Singapore", "SG", "Singapore", "SGD", "Asia"),
    ("Malaysia", "MY", "Kuala Lumpur", "MYR", "Asia"),
    ("Thailand", "TH", "Bangkok", "THB", "Asia"),
    ("Vietnam", "VN", "Hanoi", "VND", "Asia"),
    ("Philippines", "PH", "Manila", "PHP", "Asia"),
    ("South Korea", "KR", "Seoul", "KRW", "Asia"),
    ("Russia", "RU", "Moscow", "RUB", "Europe"),
    ("Egypt", "EG", "Cairo", "EGP", "Africa"),
    ("Nigeria", "NG", "Abuja", "NGN", "Africa"),
    ("South Africa", "ZA", "Pretoria", "ZAR", "Africa"),
    ("Kenya", "KE", "Nairobi", "KES", "Africa"),
    ("Argentina", "AR", "Buenos Aires", "ARS", "South America"),
    ("Chile", "CL", "Santiago", "CLP", "South America"),
    ("Peru", "PE", "Lima", "PEN", "South America"),
    ("Colombia", "CO", "Bogota", "COP", "South America"),
    ("Poland", "PL", "Warsaw", "PLN", "Europe"),
    ("Sweden", "SE", "Stockholm", "SEK", "Europe"),
    ("Norway", "NO", "Oslo", "NOK", "Europe"),
    ("Denmark", "DK", "Copenhagen", "DKK", "Europe"),
    ("Finland", "FI", "Helsinki", "EUR", "Europe"),
    ("Switzerland", "CH", "Bern", "CHF", "Europe"),
    ("Austria", "AT", "Vienna", "EUR", "Europe"),
    ("Belgium", "BE", "Brussels", "EUR", "Europe"),
    ("Portugal", "PT", "Lisbon", "EUR", "Europe"),
    ("Greece", "GR", "Athens", "EUR", "Europe"),
    ("Turkey", "TR", "Ankara", "TRY", "Asia"),
    ("Saudi Arabia", "SA", "Riyadh", "SAR", "Asia"),
    ("United Arab Emirates", "AE", "Abu Dhabi", "AED", "Asia"),
    ("Pakistan", "PK", "Islamabad", "PKR", "Asia"),
    ("Bangladesh", "BD", "Dhaka", "BDT", "Asia"),
    ("New Zealand", "NZ", "Wellington", "NZD", "Oceania"),
    ("Ireland", "IE", "Dublin", "EUR", "Europe"),
    ("Iceland", "IS", "Reykjavik", "ISK", "Europe"),
];

/// IANA time-zone names (curated common zones).
const TIMEZONES: &[&str] = &[
    "Asia/Jakarta",
    "Asia/Makassar",
    "Asia/Jayapura",
    "Asia/Singapore",
    "Asia/Kuala_Lumpur",
    "Asia/Bangkok",
    "Asia/Tokyo",
    "Asia/Shanghai",
    "Asia/Kolkata",
    "Asia/Dubai",
    "Europe/London",
    "Europe/Paris",
    "Europe/Berlin",
    "Europe/Madrid",
    "Europe/Rome",
    "Europe/Moscow",
    "America/New_York",
    "America/Chicago",
    "America/Denver",
    "America/Los_Angeles",
    "America/Toronto",
    "America/Mexico_City",
    "America/Sao_Paulo",
    "America/Argentina/Buenos_Aires",
    "Africa/Cairo",
    "Africa/Lagos",
    "Africa/Johannesburg",
    "Australia/Sydney",
    "Australia/Perth",
    "Pacific/Auckland",
    "UTC",
];

/// Measurement units as (name, symbol).
const UNITS: &[(&str, &str)] = &[
    ("meter", "m"),
    ("kilometer", "km"),
    ("centimeter", "cm"),
    ("millimeter", "mm"),
    ("mile", "mi"),
    ("yard", "yd"),
    ("foot", "ft"),
    ("inch", "in"),
    ("kilogram", "kg"),
    ("gram", "g"),
    ("milligram", "mg"),
    ("tonne", "t"),
    ("pound", "lb"),
    ("ounce", "oz"),
    ("liter", "L"),
    ("milliliter", "mL"),
    ("gallon", "gal"),
    ("second", "s"),
    ("minute", "min"),
    ("hour", "h"),
    ("day", "d"),
    ("degree Celsius", "°C"),
    ("kelvin", "K"),
    ("hectare", "ha"),
    ("square meter", "m²"),
];

/// The first 30 chemical elements as (name, symbol, atomic number).
const ELEMENTS: &[(&str, &str, u8)] = &[
    ("Hydrogen", "H", 1),
    ("Helium", "He", 2),
    ("Lithium", "Li", 3),
    ("Beryllium", "Be", 4),
    ("Boron", "B", 5),
    ("Carbon", "C", 6),
    ("Nitrogen", "N", 7),
    ("Oxygen", "O", 8),
    ("Fluorine", "F", 9),
    ("Neon", "Ne", 10),
    ("Sodium", "Na", 11),
    ("Magnesium", "Mg", 12),
    ("Aluminium", "Al", 13),
    ("Silicon", "Si", 14),
    ("Phosphorus", "P", 15),
    ("Sulfur", "S", 16),
    ("Chlorine", "Cl", 17),
    ("Argon", "Ar", 18),
    ("Potassium", "K", 19),
    ("Calcium", "Ca", 20),
    ("Scandium", "Sc", 21),
    ("Titanium", "Ti", 22),
    ("Vanadium", "V", 23),
    ("Chromium", "Cr", 24),
    ("Manganese", "Mn", 25),
    ("Iron", "Fe", 26),
    ("Cobalt", "Co", 27),
    ("Nickel", "Ni", 28),
    ("Copper", "Cu", 29),
    ("Zinc", "Zn", 30),
];

/// Major languages as (name, ISO 639-1 code).
const LANGUAGES: &[(&str, &str)] = &[
    ("English", "en"),
    ("Indonesian", "id"),
    ("Malay", "ms"),
    ("Spanish", "es"),
    ("French", "fr"),
    ("German", "de"),
    ("Portuguese", "pt"),
    ("Italian", "it"),
    ("Dutch", "nl"),
    ("Russian", "ru"),
    ("Japanese", "ja"),
    ("Korean", "ko"),
    ("Chinese", "zh"),
    ("Arabic", "ar"),
    ("Hindi", "hi"),
    ("Bengali", "bn"),
    ("Urdu", "ur"),
    ("Turkish", "tr"),
    ("Polish", "pl"),
    ("Swedish", "sv"),
    ("Vietnamese", "vi"),
    ("Thai", "th"),
];

#[cfg(test)]
mod tests {
    use super::{encode_geohash, Geo};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    fn generator(seed: u64) -> (DeterministicRng, Locale) {
        (DeterministicRng::from_seed(seed), Locale::default())
    }

    #[test]
    fn geohash_length_and_charset() {
        let (mut rng, locale) = generator(42);
        let mut geo = Geo::new(&mut rng, locale);
        for precision in [1_usize, 5, 8, 12] {
            let hash = geo.geohash(precision);
            assert_eq!(hash.len(), precision);
            assert!(hash
                .chars()
                .all(|c| "0123456789bcdefghjkmnpqrstuvwxyz".contains(c)));
        }
        // Precision is clamped to 1..=12.
        assert_eq!(geo.geohash(0).len(), 1);
        assert_eq!(geo.geohash(99).len(), 12);
    }

    #[test]
    fn geohash_known_vector() {
        // Well-known reference point (Wikipedia geohash example).
        assert_eq!(encode_geohash(57.64911, 10.40744, 11), "u4pruydqqvj");
    }

    #[test]
    fn element_atomic_number_in_range() {
        let (mut rng, locale) = generator(7);
        let mut geo = Geo::new(&mut rng, locale);
        for _ in 0..100 {
            let element = geo.element();
            assert!((1..=30).contains(&element.atomic_number));
            assert_ne!(element.name, "");
            assert_ne!(element.symbol, "");
        }
    }

    #[test]
    fn country_record_is_coherent() {
        let (mut rng, locale) = generator(1);
        let mut geo = Geo::new(&mut rng, locale);
        for _ in 0..50 {
            let country = geo.country();
            assert_ne!(country.name, "");
            assert_eq!(country.code.len(), 2);
            assert_ne!(country.capital, "");
            assert_eq!(country.currency.len(), 3);
        }
        assert_eq!(geo.country_code().len(), 2);
        assert_eq!(geo.currency_code().len(), 3);
        assert_ne!(geo.capital(), "");
        assert_ne!(geo.continent(), "");
    }

    #[test]
    fn coordinates_in_world_range() {
        let (mut rng, locale) = generator(3);
        let mut geo = Geo::new(&mut rng, locale);
        for _ in 0..100 {
            let (lat, lon) = geo.coordinates();
            assert!((-90.0..90.0).contains(&lat), "lat {lat}");
            assert!((-180.0..180.0).contains(&lon), "lon {lon}");
        }
    }

    #[test]
    fn language_timezone_unit_shapes() {
        let (mut rng, locale) = generator(5);
        let mut geo = Geo::new(&mut rng, locale);
        let language = geo.language();
        assert_ne!(language.name, "");
        assert_eq!(language.code.len(), 2);
        assert_ne!(geo.timezone(), "");
        assert!(geo.unit().contains('('));
    }

    #[test]
    fn same_seed_same_country() {
        let (mut rng_a, locale) = generator(99);
        let (mut rng_b, _) = generator(99);
        let a = Geo::new(&mut rng_a, locale).country();
        let b = Geo::new(&mut rng_b, locale).country();
        assert_eq!(a, b);
    }
}
