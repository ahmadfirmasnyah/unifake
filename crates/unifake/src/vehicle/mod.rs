//! Vehicles: types, invented manufacturers and models, license
//! plates, and `VIN`s.
//!
//! Locale handling: `license_plate()` returns an Indonesian-style
//! plate for `id_ID` (e.g. `"B 1234 ABC"`) and a United States-style
//! plate otherwise (e.g. `"ABC-1234"`). Other methods are
//! locale-independent.
//!
//! Provenance: vehicle types, colors, fuel types, and transmissions
//! are curated common generic terms written for unifake.
//! Manufacturer and model names are invented brand-like words, not
//! real manufacturers or models, so generated vehicles never claim to
//! be a real product. No trademarked make or model names are used.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pattern, pick, upper_letters};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// Vehicle body/type names (generic).
const VEHICLE_TYPES: &[&str] = &[
    "Sedan",
    "Hatchback",
    "Coupe",
    "Convertible",
    "SUV",
    "Crossover",
    "Pickup Truck",
    "Minivan",
    "Van",
    "Wagon",
    "Sports Car",
    "Roadster",
    "Limousine",
    "Microcar",
    "City Car",
    "Compact Car",
    "Mid-size Car",
    "Full-size Car",
    "Luxury Car",
    "Electric Car",
    "Hybrid Car",
    "Motorcycle",
    "Scooter",
    "Moped",
    "Bicycle",
    "Electric Bicycle",
    "Tricycle",
    "ATV",
    "UTV",
    "Snowmobile",
    "Bus",
    "Coach Bus",
    "School Bus",
    "Shuttle Bus",
    "Truck",
    "Box Truck",
    "Dump Truck",
    "Tractor Truck",
    "Tractor",
    "Forklift",
    "Camper Van",
    "Motorhome",
    "Travel Trailer",
    "Boat",
    "Sailboat",
    "Motorboat",
    "Yacht",
    "Jet Ski",
    "Helicopter",
    "Airplane",
];

/// Invented manufacturer names (brand-like, not real companies).
const MANUFACTURERS: &[&str] = &[
    "Vantara",
    "Auralis",
    "Brenwick",
    "Dantara",
    "Elowen",
    "Fenwick",
    "Gravion",
    "Iverra",
    "Jovian",
    "Kestrel",
    "Larkspur",
    "Nordvik",
    "Ostara",
    "Pelagia",
    "Quantia",
    "Roventa",
    "Solmar",
    "Trevano",
    "Valora",
    "Westmere",
    "Xenova",
    "Yarwood",
    "Zelora",
    "Ardent",
    "Brinley",
    "Corvath",
    "Estrella",
    "Garrick",
    "Helvion",
    "Isolde",
    "Jarnac",
    "Korvax",
    "Lumiere",
    "Marvella",
    "Novaris",
    "Ondine",
    "Quillon",
    "Renshaw",
    "Sorvane",
    "Talvion",
    "Ulmera",
    "Vireo",
    "Xandria",
    "Ysolde",
    "Zevran",
    "Aldermoor",
    "Briarwood",
    "Cindervale",
    "Dunmore",
    "Emberlyn",
];

/// Invented model name words (combined with an alphanumeric suffix).
const MODEL_WORDS: &[&str] = &[
    "Voyager",
    "Pioneer",
    "Summit",
    "Horizon",
    "Comet",
    "Falcon",
    "Tempest",
    "Aurora",
    "Zephyr",
    "Orion",
    "Vega",
    "Lyra",
    "Atlas",
    "Titan",
    "Nomad",
    "Ranger",
    "Voyageur",
    "Cascade",
    "Ember",
    "Flint",
    "Granite",
    "Harbor",
    "Ion",
    "Jetstream",
    "Kodiak",
    "Lagoon",
    "Monsoon",
    "Nebula",
    "Onyx",
    "Pinnacle",
    "Quasar",
    "Ridgeline",
    "Solstice",
    "Tundra",
    "Umbra",
    "Vertex",
    "Willow",
    "Xenon",
    "Yonder",
    "Zenith",
    "Alpine",
    "Breeze",
    "Canyon",
    "Drifter",
    "Eclipse",
    "Frontier",
    "Glacier",
    "Halcyon",
    "Indigo",
    "Juniper",
];

/// Vehicle paint color names (generic).
const COLORS: &[&str] = &[
    "Black",
    "White",
    "Silver",
    "Gray",
    "Charcoal",
    "Red",
    "Crimson",
    "Burgundy",
    "Blue",
    "Navy Blue",
    "Sky Blue",
    "Teal",
    "Green",
    "Forest Green",
    "Olive",
    "Yellow",
    "Gold",
    "Orange",
    "Brown",
    "Beige",
    "Cream",
    "Ivory",
    "Pearl White",
    "Midnight Black",
    "Graphite",
    "Slate",
    "Bronze",
    "Copper",
    "Champagne",
    "Maroon",
    "Purple",
    "Lavender",
    "Pink",
    "Coral",
    "Turquoise",
    "Mint Green",
    "Sand",
    "Khaki",
    "Rust",
    "Wine Red",
];

/// Fuel / powertrain types (generic).
const FUEL_TYPES: &[&str] = &[
    "Gasoline",
    "Diesel",
    "Electric",
    "Hybrid",
    "Plug-in Hybrid",
    "Hydrogen",
    "Natural Gas",
    "Propane",
    "Ethanol",
    "Biodiesel",
    "Flex Fuel",
    "Kerosene",
    "Solar",
    "Manual Power",
];

/// Transmission types (generic).
const TRANSMISSIONS: &[&str] = &[
    "Automatic",
    "Manual",
    "Continuously Variable",
    "Dual-clutch",
    "Semi-automatic",
    "Automated Manual",
    "Single-speed",
    "Two-speed",
    "Five-speed Manual",
    "Six-speed Manual",
    "Eight-speed Automatic",
    "Ten-speed Automatic",
];

/// Indonesian plate region codes (common examples, generic format).
const ID_PLATE_REGIONS: &[&str] = &[
    "B", "D", "F", "L", "W", "AA", "AB", "AD", "AE", "AG", "BA", "BB", "BD", "BE", "BG", "BH",
    "BK", "BL", "BM", "BN", "DA", "DB", "DD", "DE", "DG", "DH", "DK", "DL", "DM", "DN", "DR", "DS",
    "DT", "E", "G", "H", "K", "M", "N", "P", "R", "S", "T", "Z",
];

/// Characters allowed in a `VIN`: digits and uppercase letters except
/// `I`, `O`, and `Q` (excluded to avoid confusion with `1` and `0`).
const VIN_CHARSET: &[u8] = b"ABCDEFGHJKLMNPRSTUVWXYZ0123456789";

/// `ISO 3779` position weights for the `VIN` check digit; position 9
/// (index 8) is the check digit itself and has weight 0.
const VIN_WEIGHTS: [u32; 17] = [8, 7, 6, 5, 4, 3, 2, 10, 0, 9, 8, 7, 6, 5, 4, 3, 2];

/// Numeric value of a `VIN` character for the check-digit calculation
/// (`ISO 3779` transliteration). Unknown characters count as 0.
fn vin_value(byte: u8) -> u32 {
    match byte {
        b'0'..=b'9' => u32::from(byte - b'0'),
        b'A' | b'J' => 1,
        b'B' | b'K' | b'S' => 2,
        b'C' | b'L' | b'T' => 3,
        b'D' | b'M' | b'U' => 4,
        b'E' | b'N' | b'V' => 5,
        b'F' | b'W' => 6,
        b'G' | b'P' | b'X' => 7,
        b'H' | b'Y' => 8,
        b'R' | b'Z' => 9,
        _ => 0,
    }
}

/// Check character for a 17-character `VIN` whose position 9 is a
/// placeholder: weighted sum modulo 11, with 10 written as `X`.
fn vin_check_char(vin: &[char]) -> char {
    let sum: u32 = vin
        .iter()
        .zip(VIN_WEIGHTS.iter())
        .map(|(c, weight)| {
            let byte = u8::try_from(u32::from(*c)).unwrap_or(b'0');
            vin_value(byte) * weight
        })
        .sum();
    match sum % 11 {
        10 => 'X',
        remainder => char::from(b'0' + u8::try_from(remainder).unwrap_or(0)),
    }
}

/// Vehicle generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Vehicle<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Vehicle<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A vehicle type, e.g. `"SUV"` or `"Pickup Truck"`.
    #[must_use]
    pub fn vehicle_type(&mut self) -> &'static str {
        pick(self.rng, VEHICLE_TYPES)
    }

    /// An invented manufacturer name, e.g. `"Vantara"`. Not a real
    /// company.
    #[must_use]
    pub fn manufacturer(&mut self) -> &'static str {
        pick(self.rng, MANUFACTURERS)
    }

    /// An invented model name with an alphanumeric suffix, e.g.
    /// `"Voyager X7"`, `"Summit 420"`, or `"Comet-R25"`.
    #[must_use]
    pub fn model(&mut self) -> String {
        let word = pick(self.rng, MODEL_WORDS);
        match self.rng.next_below(3) {
            0 => format!(
                "{word} {}{}",
                upper_letters(self.rng, 1),
                digits(self.rng, 1)
            ),
            1 => format!("{word} {}", digits(self.rng, 3)),
            _ => format!(
                "{word}-{}{}",
                upper_letters(self.rng, 1),
                digits(self.rng, 2)
            ),
        }
    }

    /// A full vehicle description: year, invented manufacturer,
    /// invented model, and type, e.g.
    /// `"2019 Vantara Voyager X7 SUV"`. Years range over 1995..=2025.
    #[must_use]
    pub fn vehicle(&mut self) -> String {
        let year = 1995 + self.rng.next_below(31);
        let manufacturer = self.manufacturer();
        let model = self.model();
        let vehicle_type = self.vehicle_type();
        format!("{year} {manufacturer} {model} {vehicle_type}")
    }

    /// A paint color name, e.g. `"Pearl White"`.
    #[must_use]
    pub fn color(&mut self) -> &'static str {
        pick(self.rng, COLORS)
    }

    /// A fuel or powertrain type, e.g. `"Plug-in Hybrid"`.
    #[must_use]
    pub fn fuel_type(&mut self) -> &'static str {
        pick(self.rng, FUEL_TYPES)
    }

    /// A transmission type, e.g. `"Dual-clutch"`.
    #[must_use]
    pub fn transmission(&mut self) -> &'static str {
        pick(self.rng, TRANSMISSIONS)
    }

    /// A license plate in the locale's common format: `"ABC-1234"`
    /// style for `en_US`, `"B 1234 ABC"` style (region code, number,
    /// suffix letters) for `id_ID`.
    #[must_use]
    pub fn license_plate(&mut self) -> String {
        match self.locale.code() {
            "id_ID" => {
                let region = pick(self.rng, ID_PLATE_REGIONS);
                let number = 1000 + self.rng.next_below(9000);
                let suffix = upper_letters(self.rng, 3);
                format!("{region} {number} {suffix}")
            }
            _ => pattern(self.rng, "???-####"),
        }
    }

    /// A 17-character `VIN` using only the valid `VIN` charset
    /// (digits and uppercase letters except `I`, `O`, `Q`), with the
    /// position-9 check digit computed by the `ISO 3779` weighted
    /// modulo-11 method. The `VIN` is structurally valid but does not
    /// identify any real vehicle or manufacturer.
    #[must_use]
    pub fn vin(&mut self) -> String {
        let mut chars: Vec<char> = Vec::with_capacity(17);
        for _ in 0..17 {
            let index = self.rng.next_index(VIN_CHARSET.len());
            chars.push(char::from(VIN_CHARSET[index]));
        }
        chars[8] = vin_check_char(&chars);
        chars.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        vin_check_char, Vehicle, COLORS, FUEL_TYPES, MANUFACTURERS, MODEL_WORDS, TRANSMISSIONS,
        VEHICLE_TYPES, VIN_CHARSET,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn picks_come_from_their_lists() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut vehicle = Vehicle::new(&mut rng, Locale::default());
        for _ in 0..300 {
            assert!(VEHICLE_TYPES.contains(&vehicle.vehicle_type()));
            assert!(MANUFACTURERS.contains(&vehicle.manufacturer()));
            assert!(COLORS.contains(&vehicle.color()));
            assert!(FUEL_TYPES.contains(&vehicle.fuel_type()));
            assert!(TRANSMISSIONS.contains(&vehicle.transmission()));
            let model = vehicle.model();
            assert!(
                MODEL_WORDS.iter().any(|word| model.starts_with(word)),
                "model does not start with a model word: {model}"
            );
            assert!(
                model.chars().any(|c| c.is_ascii_digit()),
                "model has no alphanumeric suffix: {model}"
            );
        }
    }

    #[test]
    fn vehicle_is_well_formed() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut vehicle = Vehicle::new(&mut rng, Locale::default());
        for _ in 0..300 {
            let text = vehicle.vehicle();
            let year: u64 = text[..4].parse().unwrap_or(0);
            assert!((1995..=2025).contains(&year), "bad year: {text}");
            assert!(
                MANUFACTURERS.iter().any(|name| text.contains(name)),
                "no manufacturer: {text}"
            );
            assert!(
                VEHICLE_TYPES.iter().any(|kind| text.ends_with(kind)),
                "no vehicle type: {text}"
            );
        }
    }

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn license_plate_matches_us_format() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut vehicle = Vehicle::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let plate = vehicle.license_plate();
            let bytes = plate.as_bytes();
            assert_eq!(plate.len(), 8, "bad plate: {plate}");
            assert!(bytes[..3].iter().all(u8::is_ascii_uppercase), "{plate}");
            assert_eq!(bytes[3], b'-', "{plate}");
            assert!(bytes[4..].iter().all(u8::is_ascii_digit), "{plate}");
        }
    }

    #[test]
    fn vin_is_structurally_valid() {
        let mut rng = DeterministicRng::from_seed(11);
        let mut vehicle = Vehicle::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let vin = vehicle.vin();
            assert_eq!(vin.len(), 17, "bad VIN length: {vin}");
            assert!(
                vin.bytes().all(|byte| VIN_CHARSET.contains(&byte)),
                "bad VIN charset: {vin}"
            );
            let chars: alloc::vec::Vec<char> = vin.chars().collect();
            assert_eq!(
                chars[8],
                vin_check_char(&chars),
                "bad VIN check digit: {vin}"
            );
        }
    }

    #[test]
    fn lists_are_deep_and_unique() {
        for list in [VEHICLE_TYPES, MANUFACTURERS, MODEL_WORDS, COLORS] {
            assert!(list.len() >= 40, "list too shallow: {}", list.len());
            let mut sorted: alloc::vec::Vec<&str> = list.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), list.len(), "duplicate entries in list");
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Vehicle::new(&mut rng_a, Locale::default());
        let mut b = Vehicle::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.vehicle(), b.vehicle());
            assert_eq!(a.license_plate(), b.license_plate());
            assert_eq!(a.vin(), b.vin());
        }
    }
}
