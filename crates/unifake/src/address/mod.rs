//! Address module: street addresses, cities, states/provinces, postal
//! codes, countries, and coordinates, per locale.
//!
//! Data provenance: the lists in this file are curated common
//! place/street names (well-known real cities, states, provinces, and
//! generic street names) written for unifake, not copied from incumbent
//! faker lists. Generated addresses combine these parts randomly, so a
//! generated street/city/state combination is fictional even though the
//! individual place names are real.
//!
//! Supported locales: `en_US` (United States) and `id_ID` (Indonesia).
//! Any other locale falls back to the `en_US` data.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pick};
use alloc::format;
use alloc::string::String;

#[cfg(feature = "id-address-full")]
mod indonesia;
#[cfg(feature = "id-address-full")]
pub use indonesia::{IndonesianAddress, IndonesianArea, IndonesianVillageKind};

/// One generated address, split into parts. All parts come from the
/// same locale, so the record is internally coherent.
#[derive(Debug, Clone, PartialEq)]
pub struct AddressRecord {
    /// Street address line, e.g. `"742 Evergreen Terrace"` or
    /// `"Jl. Sudirman No. 42"`.
    pub street_address: String,
    /// City name.
    pub city: String,
    /// State (`en_US`) or province (`id_ID`) name.
    pub state: String,
    /// Postal / ZIP code (5 digits in both supported locales).
    pub postal_code: String,
    /// Country name, e.g. `"United States"` or `"Indonesia"`.
    pub country: String,
    /// ISO 3166-1 alpha-2 country code, e.g. `"US"` or `"ID"`.
    pub country_code: String,
    /// Latitude in decimal degrees, within the locale's territory.
    pub latitude: f64,
    /// Longitude in decimal degrees, within the locale's territory.
    pub longitude: f64,
}

impl AddressRecord {
    /// One-line full address:
    /// `"street, city, state postal_code, country"`.
    #[must_use]
    pub fn full_address(&self) -> String {
        format!(
            "{}, {}, {} {}, {}",
            self.street_address, self.city, self.state, self.postal_code, self.country
        )
    }
}

/// Address generator. Obtain via the faker's address accessor.
#[derive(Debug)]
pub struct Address<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Address<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    fn is_indonesian(&self) -> bool {
        self.locale.code() == "id_ID"
    }

    /// Uniform float in `min..max` from the top 53 RNG bits
    /// (integer-derived, identical on every platform).
    fn coord(&mut self, min: f64, max: f64) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let unit = (self.rng.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0);
        min + unit * (max - min)
    }

    /// Street name without a house number, e.g. `"Main Street"` or
    /// `"Jl. Merdeka"`.
    pub fn street_name(&mut self) -> String {
        if self.is_indonesian() {
            format!("Jl. {}", pick(self.rng, ID_STREETS))
        } else {
            format!(
                "{} {}",
                pick(self.rng, US_STREETS),
                pick(self.rng, US_STREET_SUFFIXES)
            )
        }
    }

    /// Street address with a house number, e.g.
    /// `"742 Evergreen Terrace"` or `"Jl. Sudirman No. 42"`.
    pub fn street_address(&mut self) -> String {
        let number = 1 + self.rng.next_below(9_999);
        let street = self.street_name();
        if self.is_indonesian() {
            format!("{street} No. {number}")
        } else {
            format!("{number} {street}")
        }
    }

    /// Sample a coherent Indonesian administrative path without generating a street.
    ///
    /// Available with `id-address-full`; returns `None` without consuming the
    /// seed unless the faker uses `id_ID`. Sampling is uniform over villages.
    #[cfg(feature = "id-address-full")]
    pub fn indonesian_area(&mut self) -> Option<IndonesianArea> {
        self.is_indonesian()
            .then(|| indonesia::area(self.rng.next_index(indonesia::COUNT)))
    }

    /// Generate a complete Indonesian-style test address.
    ///
    /// Uses a correlated geographic and postal snapshot; the street/house
    /// number and RT/RW are synthetic. Existing address methods are unchanged.
    #[cfg(feature = "id-address-full")]
    pub fn indonesian_address(&mut self) -> Option<IndonesianAddress> {
        let area = self.indonesian_area()?;
        let rt = self.fixture_number(25);
        let rw = self.fixture_number(15);
        let number = self.fixture_number(9_999);
        Some(IndonesianAddress {
            street_address: format!("Jl. Contoh No. {number}"),
            rt,
            rw,
            area,
        })
    }

    #[cfg(feature = "id-address-full")]
    fn fixture_number(&mut self, max: u16) -> u16 {
        u16::try_from(self.rng.next_below(u64::from(max)) + 1).expect("bounded fixture number")
    }

    /// Secondary address line: apartment/suite (`en_US`) or
    /// block / RT-RW style (`id_ID`).
    pub fn secondary_address(&mut self) -> String {
        if self.is_indonesian() {
            match self.rng.next_below(3) {
                0 => format!(
                    "Blok {} No. {}",
                    pick(self.rng, ID_BLOCKS),
                    1 + self.rng.next_below(99)
                ),
                1 => format!("RT {}/RW {}", digits(self.rng, 3), digits(self.rng, 3)),
                _ => format!("Kav. {}", 1 + self.rng.next_below(99)),
            }
        } else {
            match self.rng.next_below(4) {
                0 => format!("Apt. {}", 1 + self.rng.next_below(999)),
                1 => format!("Suite {}", 100 + self.rng.next_below(900)),
                2 => format!("Unit {}", 1 + self.rng.next_below(99)),
                _ => format!("#{}", 1 + self.rng.next_below(999)),
            }
        }
    }

    /// City name for the locale.
    pub fn city(&mut self) -> String {
        if self.is_indonesian() {
            String::from(pick(self.rng, ID_CITIES))
        } else {
            String::from(pick(self.rng, US_CITIES))
        }
    }

    /// State (`en_US`) or province (`id_ID`) name.
    pub fn state(&mut self) -> String {
        String::from(self.state_pair().0)
    }

    /// State abbreviation (`en_US`, e.g. `"CA"`) or common province
    /// short form (`id_ID`, e.g. `"Jabar"`, `"DKI"`).
    pub fn state_abbr(&mut self) -> String {
        String::from(self.state_pair().1)
    }

    fn state_pair(&mut self) -> (&'static str, &'static str) {
        let states = if self.is_indonesian() {
            ID_PROVINCES
        } else {
            US_STATES
        };
        states[self.rng.next_index(states.len())]
    }

    /// Postal code: 5 digits in both supported locales, never with a
    /// leading zero.
    pub fn postal_code(&mut self) -> String {
        format!("{}{}", 1 + self.rng.next_below(9), digits(self.rng, 4))
    }

    /// Country name for the locale.
    pub fn country(&mut self) -> String {
        if self.is_indonesian() {
            String::from("Indonesia")
        } else {
            String::from("United States")
        }
    }

    /// ISO 3166-1 alpha-2 country code for the locale (`"US"`/`"ID"`).
    pub fn country_code(&mut self) -> String {
        if self.is_indonesian() {
            String::from("ID")
        } else {
            String::from("US")
        }
    }

    /// Latitude within the locale's territory: roughly `24..50` for
    /// `en_US` (contiguous US), `-11..6` for `id_ID`.
    pub fn latitude(&mut self) -> f64 {
        if self.is_indonesian() {
            self.coord(-11.0, 6.0)
        } else {
            self.coord(24.0, 50.0)
        }
    }

    /// Longitude within the locale's territory: roughly `-125..-66`
    /// for `en_US` (contiguous US), `95..141` for `id_ID`.
    pub fn longitude(&mut self) -> f64 {
        if self.is_indonesian() {
            self.coord(95.0, 141.0)
        } else {
            self.coord(-125.0, -66.0)
        }
    }

    /// A coherent address record: every part from the same locale.
    pub fn address(&mut self) -> AddressRecord {
        let street_address = self.street_address();
        let city = self.city();
        let state = self.state();
        let postal_code = self.postal_code();
        let country = self.country();
        let country_code = self.country_code();
        let latitude = self.latitude();
        let longitude = self.longitude();
        AddressRecord {
            street_address,
            city,
            state,
            postal_code,
            country,
            country_code,
            latitude,
            longitude,
        }
    }

    /// One-line full address, e.g.
    /// `"742 Evergreen Terrace, Springfield, Illinois 62704, United States"`.
    pub fn full_address(&mut self) -> String {
        self.address().full_address()
    }
}

/// US city names (curated common real cities).
const US_CITIES: &[&str] = &[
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
    "Jacksonville",
    "Fort Worth",
    "Columbus",
    "Charlotte",
    "San Francisco",
    "Indianapolis",
    "Seattle",
    "Denver",
    "Boston",
    "Portland",
    "Las Vegas",
    "Memphis",
    "Detroit",
    "Baltimore",
    "Milwaukee",
    "Albuquerque",
    "Tucson",
    "Atlanta",
    "Kansas City",
    "Miami",
    "Minneapolis",
    "Cleveland",
    "Wichita",
    "Arlington",
    "Tampa",
    "New Orleans",
    "Cincinnati",
    "Pittsburgh",
    "Anchorage",
    "St. Louis",
    "Riverside",
    "Lexington",
    "Stockton",
    "Saint Paul",
    "Greensboro",
    "Plano",
    "Lincoln",
    "Orlando",
];

/// Indonesian city names (curated common real cities).
const ID_CITIES: &[&str] = &[
    "Jakarta",
    "Surabaya",
    "Bandung",
    "Medan",
    "Semarang",
    "Makassar",
    "Palembang",
    "Yogyakarta",
    "Denpasar",
    "Balikpapan",
    "Pontianak",
    "Banjarmasin",
    "Manado",
    "Padang",
    "Pekanbaru",
    "Batam",
    "Bogor",
    "Depok",
    "Tangerang",
    "Bekasi",
    "Malang",
    "Solo",
    "Samarinda",
    "Banda Aceh",
    "Jambi",
    "Kupang",
    "Mataram",
    "Ambon",
    "Jayapura",
    "Palu",
    "Kendari",
    "Gorontalo",
    "Bengkulu",
    "Cirebon",
    "Kediri",
    "Magelang",
    "Tegal",
    "Sukabumi",
    "Cimahi",
    "Probolinggo",
    "Pasuruan",
    "Mojokerto",
    "Blitar",
    "Madiun",
    "Salatiga",
    "Pekalongan",
    "Tasikmalaya",
    "Serang",
];

/// The 50 US states as (name, USPS abbreviation).
const US_STATES: &[(&str, &str)] = &[
    ("Alabama", "AL"),
    ("Alaska", "AK"),
    ("Arizona", "AZ"),
    ("Arkansas", "AR"),
    ("California", "CA"),
    ("Colorado", "CO"),
    ("Connecticut", "CT"),
    ("Delaware", "DE"),
    ("Florida", "FL"),
    ("Georgia", "GA"),
    ("Hawaii", "HI"),
    ("Idaho", "ID"),
    ("Illinois", "IL"),
    ("Indiana", "IN"),
    ("Iowa", "IA"),
    ("Kansas", "KS"),
    ("Kentucky", "KY"),
    ("Louisiana", "LA"),
    ("Maine", "ME"),
    ("Maryland", "MD"),
    ("Massachusetts", "MA"),
    ("Michigan", "MI"),
    ("Minnesota", "MN"),
    ("Mississippi", "MS"),
    ("Missouri", "MO"),
    ("Montana", "MT"),
    ("Nebraska", "NE"),
    ("Nevada", "NV"),
    ("New Hampshire", "NH"),
    ("New Jersey", "NJ"),
    ("New Mexico", "NM"),
    ("New York", "NY"),
    ("North Carolina", "NC"),
    ("North Dakota", "ND"),
    ("Ohio", "OH"),
    ("Oklahoma", "OK"),
    ("Oregon", "OR"),
    ("Pennsylvania", "PA"),
    ("Rhode Island", "RI"),
    ("South Carolina", "SC"),
    ("South Dakota", "SD"),
    ("Tennessee", "TN"),
    ("Texas", "TX"),
    ("Utah", "UT"),
    ("Vermont", "VT"),
    ("Virginia", "VA"),
    ("Washington", "WA"),
    ("West Virginia", "WV"),
    ("Wisconsin", "WI"),
    ("Wyoming", "WY"),
];

/// Indonesian provinces as (name, common short form).
const ID_PROVINCES: &[(&str, &str)] = &[
    ("Aceh", "Aceh"),
    ("Sumatera Utara", "Sumut"),
    ("Sumatera Barat", "Sumbar"),
    ("Riau", "Riau"),
    ("Kepulauan Riau", "Kepri"),
    ("Jambi", "Jambi"),
    ("Sumatera Selatan", "Sumsel"),
    ("Bangka Belitung", "Babel"),
    ("Bengkulu", "Bengkulu"),
    ("Lampung", "Lampung"),
    ("DKI Jakarta", "DKI"),
    ("Jawa Barat", "Jabar"),
    ("Banten", "Banten"),
    ("Jawa Tengah", "Jateng"),
    ("DI Yogyakarta", "DIY"),
    ("Jawa Timur", "Jatim"),
    ("Bali", "Bali"),
    ("Nusa Tenggara Barat", "NTB"),
    ("Nusa Tenggara Timur", "NTT"),
    ("Kalimantan Barat", "Kalbar"),
    ("Kalimantan Tengah", "Kalteng"),
    ("Kalimantan Selatan", "Kalsel"),
    ("Kalimantan Timur", "Kaltim"),
    ("Kalimantan Utara", "Kaltara"),
    ("Sulawesi Utara", "Sulut"),
    ("Gorontalo", "Gorontalo"),
    ("Sulawesi Tengah", "Sulteng"),
    ("Sulawesi Selatan", "Sulsel"),
    ("Maluku", "Maluku"),
    ("Papua", "Papua"),
];

/// US street base names (curated common/generic names).
const US_STREETS: &[&str] = &[
    "Main",
    "Oak",
    "Maple",
    "Cedar",
    "Pine",
    "Elm",
    "Washington",
    "Lincoln",
    "Madison",
    "Jefferson",
    "Adams",
    "Jackson",
    "Franklin",
    "Roosevelt",
    "Wilson",
    "Highland",
    "Sunset",
    "River",
    "Lake",
    "Hill",
    "Park",
    "Church",
    "School",
    "Spring",
    "Walnut",
    "Chestnut",
    "Willow",
    "Birch",
    "Magnolia",
    "Evergreen",
    "Meadow",
    "Forest",
    "Valley",
    "Summit",
    "Harbor",
    "Garden",
    "Liberty",
    "Union",
    "Columbia",
    "Broadway",
    "Central",
    "Prospect",
    "Ridge",
    "Hickory",
];

/// US street suffixes.
const US_STREET_SUFFIXES: &[&str] = &[
    "Street",
    "Avenue",
    "Boulevard",
    "Road",
    "Lane",
    "Drive",
    "Court",
    "Place",
    "Terrace",
    "Trail",
    "Circle",
    "Parkway",
];

/// Indonesian street names (curated common real street names: national
/// heroes, concepts, and flowers).
const ID_STREETS: &[&str] = &[
    "Sudirman",
    "Merdeka",
    "Diponegoro",
    "Gajah Mada",
    "Ahmad Yani",
    "Asia Afrika",
    "Malioboro",
    "Thamrin",
    "Gatot Subroto",
    "Pahlawan",
    "Kenanga",
    "Melati",
    "Anggrek",
    "Cempaka",
    "Mawar",
    "Flamboyan",
    "Pancasila",
    "Proklamasi",
    "Veteran",
    "Kartini",
    "Hasanuddin",
    "Imam Bonjol",
    "Teuku Umar",
    "Cut Nyak Dien",
    "Sisingamangaraja",
    "Hayam Wuruk",
    "Majapahit",
    "Sriwijaya",
    "Cendana",
    "Kamboja",
    "Teratai",
    "Bougenville",
    "Sakura",
    "Dahlia",
    "Tulip",
    "Kutilang",
    "Merpati",
    "Garuda",
    "Rajawali",
    "Cendrawasih",
    "Pemuda",
    "Perintis",
    "Kemerdekaan",
    "Reformasi",
];

/// Block labels for Indonesian secondary addresses.
const ID_BLOCKS: &[&str] = &["A", "B", "C", "D", "E", "F", "G", "H"];

#[cfg(test)]
mod tests {
    use super::{Address, AddressRecord};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;
    use alloc::string::String;

    fn generator(seed: u64) -> (DeterministicRng, Locale) {
        (DeterministicRng::from_seed(seed), Locale::default())
    }

    #[test]
    fn postal_code_is_five_digits() {
        let (mut rng, locale) = generator(42);
        let mut address = Address::new(&mut rng, locale);
        for _ in 0..100 {
            let code = address.postal_code();
            assert_eq!(code.len(), 5);
            assert!(code.chars().all(|c| c.is_ascii_digit()));
            assert!(!code.starts_with('0'));
        }
    }

    #[test]
    fn coordinates_are_in_locale_range() {
        let (mut rng, locale) = generator(7);
        let mut address = Address::new(&mut rng, locale);
        for _ in 0..100 {
            let lat = address.latitude();
            let lon = address.longitude();
            // Union of the en_US and id_ID ranges (default locale is
            // feature-dependent).
            assert!((-11.0..50.0).contains(&lat), "lat {lat}");
            assert!((-125.0..141.0).contains(&lon), "lon {lon}");
        }
    }

    #[test]
    fn record_is_coherent_and_formats() {
        let (mut rng, locale) = generator(1);
        let mut address = Address::new(&mut rng, locale);
        let record: AddressRecord = address.address();
        assert_ne!(record.street_address, "");
        assert_ne!(record.city, "");
        assert_ne!(record.state, "");
        assert_eq!(record.country_code.len(), 2);
        let full = record.full_address();
        assert!(full.contains(&record.street_address));
        assert!(full.contains(&record.city));
        assert!(full.contains(&record.postal_code));
        assert!(full.contains(&record.country));
    }

    #[test]
    fn parts_are_non_empty() {
        let (mut rng, locale) = generator(3);
        let mut address = Address::new(&mut rng, locale);
        let parts: [String; 7] = [
            address.street_name(),
            address.street_address(),
            address.secondary_address(),
            address.city(),
            address.state(),
            address.state_abbr(),
            address.full_address(),
        ];
        for part in &parts {
            assert_ne!(part, "");
        }
    }

    #[test]
    fn same_seed_same_address() {
        let (mut rng_a, locale) = generator(99);
        let (mut rng_b, _) = generator(99);
        let a = Address::new(&mut rng_a, locale).full_address();
        let b = Address::new(&mut rng_b, locale).full_address();
        assert_eq!(a, b);
    }
}
