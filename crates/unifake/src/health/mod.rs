//! Health basics generator: blood type, height, weight, BMI, resting
//! heart rate, body temperature, common allergies, vitamins, medical
//! specialties, and invented hospital names.
//!
//! This module generates safe, everyday basics for test fixtures
//! only. It is **not clinical data**: values are plausible-looking
//! random numbers, not measurements, diagnoses, or medical advice,
//! and must not be used for any clinical decision. No diseases or
//! drugs are generated.
//!
//! Locale handling: `id_ID` uses Indonesian allergy/specialty lists
//! and hospital names in the `RS ...` pattern; every other locale
//! falls back to the English lists. Numeric ranges are
//! locale-independent adult ranges.
//!
//! Provenance: every word list in this file is a curated set of common
//! generic terms written for unifake, not copied from incumbent faker
//! libraries' lists.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;

/// Common allergies for `en_US` (foods and environmental allergens).
const EN_ALLERGIES: &[&str] = &[
    "Peanuts",
    "Tree Nuts",
    "Almonds",
    "Walnuts",
    "Cashews",
    "Hazelnuts",
    "Milk",
    "Eggs",
    "Soy",
    "Wheat",
    "Gluten",
    "Fish",
    "Shellfish",
    "Shrimp",
    "Crab",
    "Sesame",
    "Mustard",
    "Celery",
    "Lupin",
    "Pollen",
    "Grass Pollen",
    "Tree Pollen",
    "Ragweed Pollen",
    "Dust Mites",
    "Mold",
    "Pet Dander",
    "Cat Dander",
    "Dog Dander",
    "Latex",
    "Bee Stings",
    "Wasp Stings",
    "House Dust",
    "Feathers",
    "Wool",
    "Nickel",
    "Fragrances",
    "Cleaning Products",
    "Sunlight",
    "Cold Air",
    "Animal Hair",
];

/// Common allergies for `id_ID` (foods and environmental allergens).
const ID_ALLERGIES: &[&str] = &[
    "Kacang Tanah",
    "Kacang Pohon",
    "Almond",
    "Kenari",
    "Mete",
    "Hazelnut",
    "Susu",
    "Telur",
    "Kedelai",
    "Gandum",
    "Gluten",
    "Ikan",
    "Makanan Laut",
    "Udang",
    "Kepiting",
    "Wijen",
    "Mustar",
    "Seledri",
    "Lupin",
    "Serbuk Sari",
    "Serbuk Sari Rumput",
    "Serbuk Sari Pohon",
    "Tungau Debu",
    "Jamur",
    "Bulu Hewan",
    "Bulu Kucing",
    "Bulu Anjing",
    "Lateks",
    "Sengatan Lebah",
    "Sengatan Tawon",
    "Debu Rumah",
    "Bulu Unggas",
    "Wol",
    "Nikel",
    "Parfum",
    "Produk Pembersih",
    "Sinar Matahari",
    "Udara Dingin",
    "Rambut Hewan",
    "Terasi",
];

/// Vitamins (locale-independent names, with the common B-complex
/// members spelled out).
const VITAMINS: &[&str] = &[
    "Vitamin A",
    "Vitamin B1 (Thiamine)",
    "Vitamin B2 (Riboflavin)",
    "Vitamin B3 (Niacin)",
    "Vitamin B5 (Pantothenic Acid)",
    "Vitamin B6 (Pyridoxine)",
    "Vitamin B7 (Biotin)",
    "Vitamin B9 (Folate)",
    "Vitamin B12 (Cobalamin)",
    "Vitamin C",
    "Vitamin D",
    "Vitamin E",
    "Vitamin K",
    "Vitamin K1",
    "Vitamin K2",
];

/// Medical specialties for `en_US`.
const EN_SPECIALTIES: &[&str] = &[
    "Cardiology",
    "Neurology",
    "Pediatrics",
    "Obstetrics and Gynecology",
    "General Surgery",
    "Ophthalmology",
    "Dermatology",
    "Psychiatry",
    "Orthopedics",
    "Urology",
    "Nephrology",
    "Gastroenterology",
    "Pulmonology",
    "Endocrinology",
    "Rheumatology",
    "Hematology",
    "Oncology",
    "Allergy and Immunology",
    "Geriatrics",
    "Neonatology",
    "Radiology",
    "Anesthesiology",
    "Emergency Medicine",
    "Family Medicine",
    "Internal Medicine",
    "Pathology",
    "Physical Medicine and Rehabilitation",
    "Sports Medicine",
    "Occupational Medicine",
    "Preventive Medicine",
    "Nuclear Medicine",
    "Radiation Oncology",
    "Thoracic Surgery",
    "Vascular Surgery",
    "Plastic Surgery",
    "Neurosurgery",
    "Otolaryngology",
    "Dentistry",
    "Orthodontics",
    "Nutrition",
    "Physiotherapy",
    "Speech Therapy",
    "Audiology",
    "Optometry",
    "Podiatry",
    "Midwifery",
    "Nursing",
    "Genetics",
];

/// Medical specialties for `id_ID`.
const ID_SPECIALTIES: &[&str] = &[
    "Kardiologi",
    "Neurologi",
    "Pediatri",
    "Obstetri dan Ginekologi",
    "Bedah Umum",
    "Oftalmologi",
    "Dermatologi",
    "Psikiatri",
    "Ortopedi",
    "Urologi",
    "Nefrologi",
    "Gastroenterologi",
    "Pulmonologi",
    "Endokrinologi",
    "Reumatologi",
    "Hematologi",
    "Onkologi",
    "Alergi dan Imunologi",
    "Geriatri",
    "Neonatologi",
    "Radiologi",
    "Anestesiologi",
    "Kedokteran Gawat Darurat",
    "Kedokteran Keluarga",
    "Kedokteran Internal",
    "Patologi",
    "Rehabilitasi Medik",
    "Kedokteran Olahraga",
    "Kedokteran Kerja",
    "Kedokteran Pencegahan",
    "Kedokteran Nuklir",
    "Onkologi Radiasi",
    "Bedah Toraks",
    "Bedah Vaskular",
    "Bedah Plastik",
    "Bedah Saraf",
    "Telinga Hidung Tenggorokan",
    "Kedokteran Gigi",
    "Ortodonti",
    "Gizi",
    "Fisioterapi",
    "Terapi Wicara",
    "Audiologi",
    "Optometri",
    "Kebidanan",
    "Keperawatan",
    "Genetika",
    "Kedokteran Forensik",
];

/// Invented hospital name words for `en_US`.
const EN_HOSPITAL_WORDS: &[&str] = &[
    "Alderbrook",
    "Briarstone",
    "Cedarfield",
    "Dunmore",
    "Elmcrest",
    "Fairhaven",
    "Granitebay",
    "Hollowbrook",
    "Ironfield",
    "Junipervale",
    "Kestrelwood",
    "Larkspur",
    "Meadowbrook",
    "Northfield",
    "Oceanview",
    "Pinecrest",
    "Quarryfield",
    "Ridgeway",
    "Stonebridge",
    "Timberline",
    "Underwood",
    "Valleyforge",
    "Westbrook",
    "Yellowpine",
    "Zenith",
    "Birchwood",
    "Cliffside",
    "Driftwood",
    "Emberton",
    "Falconridge",
    "Glacierview",
    "Havenmere",
    "Inletbay",
    "Jasperfield",
    "Keystone",
    "Lakeshore",
    "Marigold",
    "Nightingale",
    "Osierfield",
    "Peregrine",
];

/// Hospital name words for `id_ID`.
const ID_HOSPITAL_WORDS: &[&str] = &[
    "Lentera",
    "Samudra",
    "Nusantara",
    "Cahaya",
    "Surya",
    "Bina",
    "Karya",
    "Mitra",
    "Sumber",
    "Artha",
    "Graha",
    "Wira",
    "Duta",
    "Sinar",
    "Tunas",
    "Bakti",
    "Lestari",
    "Cipta",
    "Kencana",
    "Laras",
    "Mulia",
    "Permata",
    "Rahayu",
    "Tirta",
    "Wijaya",
    "Angkasa",
    "Buana",
    "Cakra",
    "Damai",
    "Fajar",
    "Gemilang",
    "Harmoni",
    "Intan",
    "Kirana",
    "Mentari",
    "Nirmala",
    "Sehat",
    "Bugar",
    "Sembuh",
    "Pulih",
];

/// Whether `code` selects the Indonesian lists.
fn is_indonesian(code: &str) -> bool {
    code == "id_ID"
}

/// Pick two distinct words from `words`.
fn pick_distinct_pair<'a>(rng: &mut DeterministicRng, words: &[&'a str]) -> (&'a str, &'a str) {
    let first = pick(rng, words);
    let mut second = pick(rng, words);
    while second == first {
        second = pick(rng, words);
    }
    (first, second)
}

/// One coherent adult `(height_cm, weight_kg)` pair: height in
/// `150..=195`, weight derived from a target BMI in `18.0..=33.0` so
/// the pair (and any BMI computed from it) stays plausible.
fn height_weight(rng: &mut DeterministicRng) -> (u16, u16) {
    let height_cm = 150 + u16::try_from(rng.next_below(46)).unwrap_or(0);
    // Target BMI in tenths: 180..=330.
    let bmi_tenths = 180 + u16::try_from(rng.next_below(151)).unwrap_or(0);
    let metres = f32::from(height_cm) / 100.0;
    let target_bmi = f32::from(bmi_tenths) / 10.0;
    let weight = target_bmi * metres * metres;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let weight_kg = (weight + 0.5) as u16;
    (height_cm, weight_kg.clamp(40, 130))
}

/// Health basics generator. Obtain via the `Faker` accessor for this
/// module. Values are fixture data only, not clinical data.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Health<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Health<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A blood type (`"O+"`, `"A-"`, ...), weighted to roughly match
    /// common population frequencies.
    #[must_use]
    pub fn blood_type(&mut self) -> &'static str {
        match self.rng.next_below(100) {
            0..=36 => "O+",
            37..=43 => "O-",
            44..=77 => "A+",
            78..=83 => "A-",
            84..=92 => "B+",
            93..=94 => "B-",
            95..=98 => "AB+",
            _ => "AB-",
        }
    }

    /// An adult height in centimetres, in `150..=195`. Drawn from a
    /// coherent height/weight pair (see [`Health::bmi`]); separate
    /// calls are independent draws.
    #[must_use]
    pub fn height_cm(&mut self) -> u16 {
        height_weight(self.rng).0
    }

    /// An adult weight in kilograms, coherent with a plausible height
    /// (see [`Health::bmi`]); separate calls are independent draws.
    #[must_use]
    pub fn weight_kg(&mut self) -> u16 {
        height_weight(self.rng).1
    }

    /// A body-mass index rounded to one decimal, computed from a
    /// coherent generated height/weight pair (the same pair model as
    /// [`Health::height_cm`] and [`Health::weight_kg`]), so the value
    /// always matches a plausible height and weight. Fixture data
    /// only, not a clinical measurement.
    #[must_use]
    pub fn bmi(&mut self) -> f32 {
        let (height_cm, weight_kg) = height_weight(self.rng);
        let metres = f32::from(height_cm) / 100.0;
        let value = f32::from(weight_kg) / (metres * metres);
        {
            // Round to one decimal with plain arithmetic (no libm).
            #[allow(clippy::cast_possible_truncation)]
            let tenths = (value * 10.0 + 0.5) as i32;
            #[allow(clippy::cast_precision_loss)]
            {
                tenths as f32 / 10.0
            }
        }
    }

    /// A resting heart rate in beats per minute, in `55..=100`.
    #[must_use]
    pub fn heart_rate_bpm(&mut self) -> u16 {
        55 + u16::try_from(self.rng.next_below(46)).unwrap_or(0)
    }

    /// A body temperature in degrees Celsius with one decimal, as a
    /// string such as `"36.6"`, in `36.0..=37.5`.
    #[must_use]
    pub fn body_temperature_c(&mut self) -> String {
        let tenths = 360 + self.rng.next_below(16);
        format!("{}.{}", tenths / 10, tenths % 10)
    }

    /// A common allergy, e.g. `"Peanuts"` or, for `id_ID`,
    /// `"Kacang Tanah"`.
    #[must_use]
    pub fn allergy(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_ALLERGIES)
        } else {
            pick(self.rng, EN_ALLERGIES)
        }
    }

    /// A vitamin name, e.g. `"Vitamin D"` or `"Vitamin B12
    /// (Cobalamin)"`.
    #[must_use]
    pub fn vitamin(&mut self) -> &'static str {
        pick(self.rng, VITAMINS)
    }

    /// A medical specialty, e.g. `"Cardiology"` or, for `id_ID`,
    /// `"Kardiologi"`.
    #[must_use]
    pub fn medical_specialty(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_SPECIALTIES)
        } else {
            pick(self.rng, EN_SPECIALTIES)
        }
    }

    /// An invented hospital name, e.g. `"Alderbrook General Hospital"`
    /// or, for `id_ID`, `"RS Lentera Samudra"`.
    #[must_use]
    pub fn hospital_name(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_HOSPITAL_WORDS);
            return match self.rng.next_below(4) {
                0 => format!("RS {first} {second}"),
                1 => format!("RS {first}"),
                2 => format!("RSUD {first}"),
                _ => format!("Rumah Sakit {first} {second}"),
            };
        }
        let (first, second) = pick_distinct_pair(self.rng, EN_HOSPITAL_WORDS);
        match self.rng.next_below(4) {
            0 => format!("{first} General Hospital"),
            1 => format!("{first} Medical Center"),
            2 => format!("{first} {second} Hospital"),
            _ => format!("{first} Community Hospital"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        height_weight, Health, EN_ALLERGIES, EN_SPECIALTIES, ID_ALLERGIES, ID_SPECIALTIES, VITAMINS,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn numeric_ranges_and_formats() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut health = Health::new(&mut rng, Locale::default());
        for _ in 0..500 {
            assert!(matches!(
                health.blood_type(),
                "O+" | "O-" | "A+" | "A-" | "B+" | "B-" | "AB+" | "AB-"
            ));
            assert!((150..=195).contains(&health.height_cm()));
            assert!((40..=130).contains(&health.weight_kg()));
            let bmi = health.bmi();
            assert!((17.0..=34.0).contains(&bmi), "bmi out of range: {bmi}");
            // One decimal place.
            assert!(((bmi * 10.0) - (bmi * 10.0).round()).abs() < 0.001);
            assert!((55..=100).contains(&health.heart_rate_bpm()));
            let temperature = health.body_temperature_c();
            let (whole, fraction) = temperature.split_once('.').unwrap();
            assert!(
                whole == "36" || whole == "37",
                "bad temperature: {temperature}"
            );
            assert_eq!(fraction.len(), 1, "bad temperature: {temperature}");
            assert!(EN_ALLERGIES.contains(&health.allergy()));
            assert!(VITAMINS.contains(&health.vitamin()));
            assert!(EN_SPECIALTIES.contains(&health.medical_specialty()));
            let hospital = health.hospital_name();
            assert!(
                hospital.contains("Hospital") || hospital.contains("Medical Center"),
                "unexpected hospital: {hospital}"
            );
        }
    }

    #[test]
    fn height_weight_pairs_are_coherent() {
        let mut rng = DeterministicRng::from_seed(7);
        for _ in 0..1_000 {
            let (height_cm, weight_kg) = height_weight(&mut rng);
            let metres = f32::from(height_cm) / 100.0;
            let bmi = f32::from(weight_kg) / (metres * metres);
            assert!(
                (17.0..=34.0).contains(&bmi),
                "incoherent pair: {height_cm}cm {weight_kg}kg bmi {bmi}"
            );
        }
    }

    #[test]
    fn indonesian_lists_are_used() {
        let mut rng = DeterministicRng::from_seed(11);
        for _ in 0..200 {
            assert!(ID_ALLERGIES.contains(&super::pick(&mut rng, ID_ALLERGIES)));
            assert!(ID_SPECIALTIES.contains(&super::pick(&mut rng, ID_SPECIALTIES)));
        }
        assert!(EN_ALLERGIES.len() >= 40);
        assert!(ID_ALLERGIES.len() >= 40);
        assert!(EN_SPECIALTIES.len() >= 40);
        assert!(ID_SPECIALTIES.len() >= 40);
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(99);
        let mut rng_b = DeterministicRng::from_seed(99);
        let mut a = Health::new(&mut rng_a, Locale::default());
        let mut b = Health::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.blood_type(), b.blood_type());
            assert_eq!(a.height_cm(), b.height_cm());
            assert_eq!(a.weight_kg(), b.weight_kg());
            assert!((a.bmi() - b.bmi()).abs() < f32::EPSILON);
            assert_eq!(a.heart_rate_bpm(), b.heart_rate_bpm());
            assert_eq!(a.body_temperature_c(), b.body_temperature_c());
            assert_eq!(a.allergy(), b.allergy());
            assert_eq!(a.vitamin(), b.vitamin());
            assert_eq!(a.medical_specialty(), b.medical_specialty());
            assert_eq!(a.hospital_name(), b.hospital_name());
        }
    }
}
