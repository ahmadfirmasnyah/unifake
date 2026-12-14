//! Hardware data: devices, manufacturers, models, and specs.
//!
//! Manufacturer, CPU, and operating-system names are invented, so
//! generated fixtures never claim to describe a real product. Spec
//! values (RAM, storage, screen size) come from realistic sets.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pattern, pick};
use alloc::format;
use alloc::string::String;

/// Common device categories.
const DEVICE_TYPES: &[&str] = &[
    "laptop",
    "desktop",
    "tablet",
    "smartphone",
    "smartwatch",
    "server",
    "workstation",
    "mini PC",
    "all-in-one computer",
    "gaming console",
    "handheld console",
    "e-reader",
    "smart TV",
    "monitor",
    "printer",
    "scanner",
    "router",
    "network switch",
    "access point",
    "security camera",
    "smart speaker",
    "drone",
    "VR headset",
    "AR glasses",
];

/// Invented manufacturer names.
const MANUFACTURERS: &[&str] = &[
    "Zylith Technologies",
    "Kavora Systems",
    "Trunex Labs",
    "Velmo Industries",
    "Ondrix Computing",
    "Paxion Devices",
    "Ruvanto Electronics",
    "Selkora Technologies",
    "Mavendra Systems",
    "Quorix Labs",
    "Hexalume Industries",
    "Bravon Computing",
    "Tavira Devices",
    "Nolume Electronics",
    "Kestara Systems",
    "Vantor Technologies",
    "Lumora Labs",
    "Orvian Industries",
    "Nexora Computing",
    "Talvion Devices",
    "Zendra Electronics",
    "Kovaris Systems",
    "Altivon Technologies",
    "Rovexa Labs",
];

/// Invented Indonesian-flavoured manufacturer names for `id_ID`.
const ID_MANUFACTURERS: &[&str] = &[
    "Arunika Teknologi",
    "Banyara Sistem",
    "Cendara Labs",
    "Danara Elektronik",
    "Kiralume Teknologi",
    "Larasatya Sistem",
    "Mahesara Teknologi",
    "Sagara Sistem",
];

/// Model-number templates; `#` is a digit and `?` an uppercase letter.
const MODEL_TEMPLATES: &[&str] = &[
    "??-####",
    "?####-??",
    "??####?",
    "####-??##",
    "??-##?#",
    "?#-####",
    "??##-??",
    "####?##?",
];

/// Invented CPU family names.
const CPU_FAMILIES: &[&str] = &[
    "Vantor", "Kavora", "Zylith", "Ondrix", "Quorix", "Tavira", "Nolume", "Ruvanto", "Selkora",
    "Mavendra", "Hexalume", "Bravon", "Paxion", "Trunex", "Velmo", "Kovaris",
];

/// Realistic RAM sizes in gigabytes.
const RAM_GB: &[u32] = &[2, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256];

/// Realistic storage sizes in gigabytes.
const STORAGE_GB: &[u32] = &[
    32, 64, 128, 256, 512, 1000, 1024, 2000, 2048, 4000, 4096, 8000, 8192, 16000,
];

/// Common screen sizes in inches, as decimal strings.
const SCREEN_SIZES: &[&str] = &[
    "5.5", "6.1", "6.7", "7.0", "8.3", "10.1", "11.6", "12.5", "13.3", "14.0", "15.6", "16.0",
    "17.3", "21.5", "24.0", "27.0", "32.0", "43.0",
];

/// Invented operating-system names.
const OS_NAMES: &[&str] = &[
    "AurorixOS",
    "VantorOS",
    "KestaraOS",
    "OndiraOS",
    "PolarixOS",
    "NebulixOS",
    "ZefiraOS",
    "LumoraOS",
    "OrbitraOS",
    "CascaraOS",
    "EmberixOS",
    "HarboraOS",
    "SummitraOS",
    "WilloraOS",
    "QuartzaOS",
    "MeridraOS",
];

/// Hardware generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
pub struct Hardware<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Hardware<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A device category such as `laptop`, `tablet`, or `server`.
    #[must_use]
    pub fn device_type(&mut self) -> &'static str {
        pick(self.rng, DEVICE_TYPES)
    }

    /// An invented manufacturer name such as `Zylith Technologies`.
    /// For `id_ID`, Indonesian-flavoured invented names appear often.
    #[must_use]
    pub fn manufacturer(&mut self) -> &'static str {
        if self.locale.code() == "id_ID" && self.rng.next_below(2) == 0 {
            pick(self.rng, ID_MANUFACTURERS)
        } else {
            pick(self.rng, MANUFACTURERS)
        }
    }

    /// A model number such as `ZX-4820` or `K7315-QA`.
    #[must_use]
    pub fn model_number(&mut self) -> String {
        let template = pick(self.rng, MODEL_TEMPLATES);
        pattern(self.rng, template)
    }

    /// An invented CPU name such as `Vantor ZX7-4820`.
    #[must_use]
    pub fn cpu_name(&mut self) -> String {
        let family = pick(self.rng, CPU_FAMILIES);
        let series = pattern(self.rng, "??#");
        format!("{family} {series}-{}", digits(self.rng, 4))
    }

    /// A realistic RAM size in gigabytes, from 2 to 256.
    #[must_use]
    pub fn ram_gb(&mut self) -> u32 {
        RAM_GB[self.rng.next_index(RAM_GB.len())]
    }

    /// A realistic storage size in gigabytes, from 32 to 16000.
    #[must_use]
    pub fn storage_gb(&mut self) -> u32 {
        STORAGE_GB[self.rng.next_index(STORAGE_GB.len())]
    }

    /// A common screen size in inches as a string, such as `"15.6"`.
    #[must_use]
    pub fn screen_size_inches(&mut self) -> String {
        String::from(pick(self.rng, SCREEN_SIZES))
    }

    /// An invented operating-system name with a version, such as
    /// `AurorixOS 14.2`.
    #[must_use]
    pub fn os_name(&mut self) -> String {
        let name = pick(self.rng, OS_NAMES);
        let major = 1 + self.rng.next_below(20);
        let minor = self.rng.next_below(10);
        format!("{name} {major}.{minor}")
    }

    /// A 12-character alphanumeric serial number such as
    /// `C02XL0ABJ1H3`.
    #[must_use]
    pub fn serial_number(&mut self) -> String {
        pattern(self.rng, "??**#**#**#*")
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Hardware, DEVICE_TYPES, ID_MANUFACTURERS, MANUFACTURERS, RAM_GB, SCREEN_SIZES, STORAGE_GB,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn picks_come_from_curated_lists() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut hardware = Hardware::new(&mut rng, Locale::default());
        for _ in 0..500 {
            assert!(DEVICE_TYPES.contains(&hardware.device_type()));
            assert!(MANUFACTURERS.contains(&hardware.manufacturer()));
            assert!(RAM_GB.contains(&hardware.ram_gb()));
            assert!(STORAGE_GB.contains(&hardware.storage_gb()));
            assert!(SCREEN_SIZES.contains(&hardware.screen_size_inches().as_str()));
        }
        assert_eq!(DEVICE_TYPES.len(), 24);
        assert_eq!(MANUFACTURERS.len(), 24);
    }

    #[test]
    fn id_id_manufacturers_appear() {
        let mut rng = DeterministicRng::from_seed(7);
        // `id_ID` may not be compiled in; fall back to the default
        // locale, in which case only the general list is expected.
        let locale = Locale::from_code("id_ID").unwrap_or_default();
        let is_id = locale.code() == "id_ID";
        let mut hardware = Hardware::new(&mut rng, locale);
        let mut saw_id_name = false;
        for _ in 0..500 {
            let name = hardware.manufacturer();
            assert!(
                MANUFACTURERS.contains(&name) || ID_MANUFACTURERS.contains(&name),
                "unknown manufacturer: {name}"
            );
            saw_id_name |= ID_MANUFACTURERS.contains(&name);
        }
        if is_id {
            assert!(saw_id_name, "no id_ID manufacturer in 500 draws");
        }
    }

    #[test]
    fn composed_shapes() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut hardware = Hardware::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let model = hardware.model_number();
            assert!(
                (7..=9).contains(&model.len())
                    && model
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-'),
                "bad model number: {model}"
            );
            let cpu = hardware.cpu_name();
            assert!(cpu.contains(' ') && cpu.contains('-'), "bad cpu: {cpu}");
            let os = hardware.os_name();
            assert!(os.contains("OS "), "bad os name: {os}");
            let serial = hardware.serial_number();
            assert_eq!(serial.len(), 12, "bad serial: {serial}");
            assert!(
                serial
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()),
                "bad serial charset: {serial}"
            );
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Hardware::new(&mut rng_a, Locale::default());
        let mut b = Hardware::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.device_type(), b.device_type());
            assert_eq!(a.manufacturer(), b.manufacturer());
            assert_eq!(a.model_number(), b.model_number());
            assert_eq!(a.cpu_name(), b.cpu_name());
            assert_eq!(a.ram_gb(), b.ram_gb());
            assert_eq!(a.storage_gb(), b.storage_gb());
            assert_eq!(a.screen_size_inches(), b.screen_size_inches());
            assert_eq!(a.os_name(), b.os_name());
            assert_eq!(a.serial_number(), b.serial_number());
        }
    }
}
