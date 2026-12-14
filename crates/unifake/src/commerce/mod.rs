//! Commerce generator: departments, product names, prices, and
//! product identifiers (`SKU`, `ISBN-13`, `EAN-13`, `UPC-A`).
//!
//! Locale handling: `en_US` produces English departments and product
//! names in adjective-material-product order (`"Sleek Steel Chair"`);
//! `id_ID` produces Indonesian departments (`"Elektronik"`,
//! `"Pakaian"`, `"Makanan dan Minuman"`, ...) and product names in
//! Indonesian noun-material-adjective order (`"Kursi Kayu Jati
//! Elegan"`). Unknown locales fall back to the English lists.
//! Identifier checksums are locale-independent.
//!
//! Provenance: every word list in this file is a curated set of common
//! generic terms written for unifake, not copied from incumbent faker
//! libraries' lists. No real product or brand names are included.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pattern, pick};
use alloc::format;
use alloc::string::{String, ToString};

/// Store departments for `en_US`.
const EN_DEPARTMENTS: &[&str] = &[
    "Electronics",
    "Clothing",
    "Home and Kitchen",
    "Books",
    "Toys and Games",
    "Sports and Outdoors",
    "Beauty and Personal Care",
    "Health and Wellness",
    "Automotive",
    "Grocery",
    "Office Supplies",
    "Pet Supplies",
    "Garden and Outdoor",
    "Baby Products",
    "Jewelry",
    "Shoes",
    "Furniture",
    "Appliances",
    "Music",
    "Movies and TV",
    "Tools",
    "Arts and Crafts",
    "Luggage",
    "Watches",
    "Video Games",
];

/// Store departments for `id_ID`.
const ID_DEPARTMENTS: &[&str] = &[
    "Elektronik",
    "Pakaian",
    "Makanan dan Minuman",
    "Kesehatan",
    "Kecantikan",
    "Olahraga",
    "Rumah Tangga",
    "Otomotif",
    "Buku",
    "Mainan",
    "Peralatan Kantor",
    "Hewan Peliharaan",
    "Taman",
    "Perabot",
    "Sepatu",
    "Perhiasan",
    "Bayi dan Anak",
    "Musik",
    "Film",
    "Alat Tulis",
    "Dapur",
    "Kebugaran",
    "Perkakas",
    "Seni dan Kerajinan",
    "Tas dan Koper",
];

/// Product adjectives for `en_US`.
const EN_ADJECTIVES: &[&str] = &[
    "Sleek",
    "Durable",
    "Modern",
    "Classic",
    "Compact",
    "Portable",
    "Ergonomic",
    "Premium",
    "Lightweight",
    "Sturdy",
    "Elegant",
    "Rustic",
    "Minimalist",
    "Vintage",
    "Smart",
    "Eco-Friendly",
    "Handcrafted",
    "Luxurious",
    "Practical",
    "Versatile",
    "Cozy",
    "Bold",
    "Refined",
    "Timeless",
    "Innovative",
    "Heavy-Duty",
    "Foldable",
    "Adjustable",
    "Waterproof",
    "Insulated",
];

/// Product adjectives for `id_ID`.
const ID_ADJECTIVES: &[&str] = &[
    "Elegan",
    "Modern",
    "Praktis",
    "Ringan",
    "Kuat",
    "Nyaman",
    "Premium",
    "Ergonomis",
    "Portabel",
    "Canggih",
    "Minimalis",
    "Ramah Lingkungan",
    "Multifungsi",
    "Berkualitas",
    "Klasik",
    "Kokoh",
    "Awet",
    "Stylish",
    "Serbaguna",
    "Mewah",
    "Sederhana",
    "Unik",
    "Tahan Air",
    "Lipat",
    "Antikarat",
    "Hangat",
    "Sejuk",
    "Lembut",
    "Halus",
    "Mungil",
];

/// Product materials for `en_US`.
const EN_MATERIALS: &[&str] = &[
    "Stainless Steel",
    "Cotton",
    "Leather",
    "Plastic",
    "Glass",
    "Bamboo",
    "Ceramic",
    "Aluminum",
    "Wool",
    "Linen",
    "Marble",
    "Granite",
    "Rubber",
    "Silicone",
    "Titanium",
    "Copper",
    "Oak Wood",
    "Recycled Plastic",
    "Carbon Fiber",
    "Porcelain",
    "Brass",
    "Canvas",
    "Denim",
    "Felt",
    "Cork",
    "Teak Wood",
    "Pine Wood",
    "Velvet",
    "Mesh",
    "Nylon",
];

/// Product materials for `id_ID`.
const ID_MATERIALS: &[&str] = &[
    "Baja Tahan Karat",
    "Katun",
    "Kulit",
    "Plastik",
    "Kaca",
    "Bambu",
    "Keramik",
    "Aluminium",
    "Wol",
    "Linen",
    "Marmer",
    "Granit",
    "Karet",
    "Silikon",
    "Titanium",
    "Tembaga",
    "Kayu Jati",
    "Kayu Pinus",
    "Plastik Daur Ulang",
    "Serat Karbon",
    "Porselen",
    "Kuningan",
    "Kanvas",
    "Denim",
    "Rotan",
    "Anyaman",
    "Beludru",
    "Jaring",
    "Nilon",
    "Kulit Sintetis",
];

/// Product nouns for `en_US`.
const EN_PRODUCTS: &[&str] = &[
    "Chair",
    "Table",
    "Lamp",
    "Backpack",
    "Wallet",
    "Headphones",
    "Keyboard",
    "Water Bottle",
    "Jacket",
    "Sneakers",
    "Watch",
    "Sunglasses",
    "Desk",
    "Sofa",
    "Mug",
    "Notebook",
    "Bicycle",
    "Tent",
    "Blender",
    "Toaster",
    "Monitor",
    "Speaker",
    "Mouse",
    "Gloves",
    "Hat",
    "Scarf",
    "Belt",
    "Bag",
    "Phone Case",
    "Umbrella",
    "Mirror",
    "Clock",
    "Shelf",
    "Rug",
    "Curtain",
    "Pillow",
    "Blanket",
    "Kettle",
    "Cookware Set",
    "Cutting Board",
];

/// Product nouns for `id_ID`.
const ID_PRODUCTS: &[&str] = &[
    "Kursi",
    "Meja",
    "Lampu",
    "Tas Ransel",
    "Dompet",
    "Earphone",
    "Papan Ketik",
    "Botol Minum",
    "Jaket",
    "Sepatu",
    "Jam Tangan",
    "Kacamata Hitam",
    "Meja Kerja",
    "Sofa",
    "Cangkir",
    "Buku Catatan",
    "Sepeda",
    "Tenda",
    "Blender",
    "Pemanggang Roti",
    "Monitor",
    "Pengeras Suara",
    "Tetikus",
    "Sarung Tangan",
    "Topi",
    "Syal",
    "Sabuk",
    "Tas",
    "Casing Ponsel",
    "Payung",
    "Cermin",
    "Jam Dinding",
    "Rak",
    "Karpet",
    "Tirai",
    "Bantal",
    "Selimut",
    "Teko",
    "Set Peralatan Masak",
    "Talenan",
];

/// Product colors for `en_US` (used by the full product name).
const EN_COLORS: &[&str] = &[
    "Black",
    "White",
    "Silver",
    "Charcoal",
    "Navy",
    "Crimson",
    "Forest Green",
    "Sand",
    "Ivory",
    "Slate",
    "Burgundy",
    "Olive",
    "Teal",
    "Mustard",
    "Lavender",
    "Coral",
    "Bronze",
    "Pearl",
    "Midnight Blue",
    "Terracotta",
];

/// Product colors for `id_ID` (used by the full product name).
const ID_COLORS: &[&str] = &[
    "Hitam",
    "Putih",
    "Perak",
    "Arang",
    "Biru Dongker",
    "Merah Marun",
    "Hijau Hutan",
    "Pasir",
    "Gading",
    "Abu-Abu",
    "Zaitun",
    "Toska",
    "Kuning Kunyit",
    "Lavender",
    "Koral",
    "Perunggu",
    "Mutiara",
    "Biru Malam",
    "Terakota",
    "Cokelat",
];

/// `SKU` templates: `#` is a digit, `?` an uppercase letter.
const SKU_TEMPLATES: &[&str] = &[
    "???-#####",
    "??-####-??",
    "???-####",
    "??-######",
    "????-####",
];

/// Whether `code` selects the Indonesian lists.
fn is_indonesian(code: &str) -> bool {
    code == "id_ID"
}

/// Pick from the list matching `code` (`id_ID` vs. everything else).
fn localized_pick(rng: &mut DeterministicRng, code: &str, en: &[&str], id: &[&str]) -> String {
    if is_indonesian(code) {
        pick(rng, id).to_string()
    } else {
        pick(rng, en).to_string()
    }
}

/// Product name for locale `code`: adjective-material-product for
/// `en_US`, noun-material-adjective for `id_ID`.
fn product_name_for(rng: &mut DeterministicRng, code: &str) -> String {
    if is_indonesian(code) {
        let product = pick(rng, ID_PRODUCTS);
        let material = pick(rng, ID_MATERIALS);
        let adjective = pick(rng, ID_ADJECTIVES);
        format!("{product} {material} {adjective}")
    } else {
        let adjective = pick(rng, EN_ADJECTIVES);
        let material = pick(rng, EN_MATERIALS);
        let product = pick(rng, EN_PRODUCTS);
        format!("{adjective} {material} {product}")
    }
}

/// Full product name for locale `code`, including a color:
/// adjective-color-material-product for `en_US`,
/// noun-material-color-adjective for `id_ID`.
fn product_for(rng: &mut DeterministicRng, code: &str) -> String {
    if is_indonesian(code) {
        let product = pick(rng, ID_PRODUCTS);
        let material = pick(rng, ID_MATERIALS);
        let color = pick(rng, ID_COLORS);
        let adjective = pick(rng, ID_ADJECTIVES);
        format!("{product} {material} {color} {adjective}")
    } else {
        let adjective = pick(rng, EN_ADJECTIVES);
        let color = pick(rng, EN_COLORS);
        let material = pick(rng, EN_MATERIALS);
        let product = pick(rng, EN_PRODUCTS);
        format!("{adjective} {color} {material} {product}")
    }
}

/// Uniform integer in `min..=max` (inclusive). Swaps if reversed.
fn cents_in_range(rng: &mut DeterministicRng, min: i64, max: i64) -> i64 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    #[allow(clippy::cast_possible_wrap)]
    #[allow(clippy::cast_sign_loss)]
    let span = (i128::from(hi) - i128::from(lo) + 1) as u128;
    if span >= u128::from(u64::MAX) {
        #[allow(clippy::cast_possible_wrap)]
        return rng.next_u64() as i64;
    }
    #[allow(clippy::cast_possible_truncation)]
    let offset = i128::from(rng.next_below(span as u64));
    #[allow(clippy::cast_possible_truncation)]
    {
        (i128::from(lo) + offset) as i64
    }
}

/// Format a cent amount as `"123.45"` (sign kept, always two decimals).
fn format_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let magnitude = i128::from(cents).abs();
    let whole = magnitude / 100;
    let fraction = magnitude % 100;
    format!("{sign}{whole}.{fraction:02}")
}

/// Weighted digit sum: `first_weight` for digits at even (0-based)
/// positions, the other of {1, 3} for odd positions.
fn weighted_digit_sum(digits_only: &str, first_weight: u32) -> u32 {
    let other_weight = if first_weight == 1 { 3 } else { 1 };
    let mut sum: u32 = 0;
    for (index, byte) in digits_only.bytes().enumerate() {
        let weight = if index % 2 == 0 {
            first_weight
        } else {
            other_weight
        };
        sum += weight * u32::from(byte.saturating_sub(b'0'));
    }
    sum
}

/// `EAN-13`/`ISBN-13` check digit for the first twelve digits
/// (weights 1, 3, 1, 3, ... from the left).
fn ean13_check_digit(first_twelve: &str) -> u8 {
    let sum = weighted_digit_sum(first_twelve, 1);
    u8::try_from((10 - (sum % 10)) % 10).unwrap_or(0)
}

/// `UPC-A` check digit for the first eleven digits (weights 3, 1, 3,
/// 1, ... from the left).
fn upc_check_digit(first_eleven: &str) -> u8 {
    let sum = weighted_digit_sum(first_eleven, 3);
    u8::try_from((10 - (sum % 10)) % 10).unwrap_or(0)
}

/// Append a single check digit to `payload`.
fn append_check_digit(mut payload: String, check: u8) -> String {
    payload.push(char::from(b'0' + check));
    payload
}

/// Commerce generator. Obtain via [`crate::Faker`].
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Commerce<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Commerce<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Store department, e.g. `"Electronics"` or, for `id_ID`,
    /// `"Elektronik"` / `"Pakaian"` / `"Makanan dan Minuman"`.
    pub fn department(&mut self) -> String {
        localized_pick(self.rng, self.locale.code(), EN_DEPARTMENTS, ID_DEPARTMENTS)
    }

    /// Product adjective, e.g. `"Sleek"` or `"Elegan"`.
    pub fn product_adjective(&mut self) -> String {
        localized_pick(self.rng, self.locale.code(), EN_ADJECTIVES, ID_ADJECTIVES)
    }

    /// Product material, e.g. `"Stainless Steel"` or `"Kayu Jati"`.
    pub fn product_material(&mut self) -> String {
        localized_pick(self.rng, self.locale.code(), EN_MATERIALS, ID_MATERIALS)
    }

    /// Product name: adjective + material + product, e.g.
    /// `"Sleek Steel Chair"`. For `id_ID` the word order follows
    /// Indonesian grammar: `"Kursi Kayu Jati Elegan"`.
    pub fn product_name(&mut self) -> String {
        product_name_for(self.rng, self.locale.code())
    }

    /// Full product name including a color, e.g.
    /// `"Sleek Charcoal Stainless Steel Chair"` or, for `id_ID`,
    /// `"Kursi Kayu Jati Hitam Elegan"`.
    pub fn product(&mut self) -> String {
        product_for(self.rng, self.locale.code())
    }

    /// Price formatted with two decimals, e.g. `"19.99"`, uniform in
    /// `min_cents..=max_cents` cents (inclusive; swapped if reversed).
    /// No currency symbol or thousands separators.
    pub fn price(&mut self, min_cents: i64, max_cents: i64) -> String {
        format_cents(cents_in_range(self.rng, min_cents, max_cents))
    }

    /// Stock-keeping unit code, e.g. `"ABC-12345"` or `"AB-1234-CD"`
    /// (uppercase letters and digits separated by hyphens).
    pub fn sku(&mut self) -> String {
        let template = pick(self.rng, SKU_TEMPLATES);
        pattern(self.rng, template)
    }

    /// `ISBN-13`: 13 digits starting with the `978` prefix and ending
    /// in a valid check digit, in compact form without hyphens
    /// (hyphen grouping varies by registration group). The number is
    /// checksum-valid but not assigned to a real book.
    pub fn isbn13(&mut self) -> String {
        let body = digits(self.rng, 9);
        let payload = format!("978{body}");
        let check = ean13_check_digit(&payload);
        append_check_digit(payload, check)
    }

    /// `EAN-13` barcode number: 13 digits ending in a valid check
    /// digit. Checksum-valid but not assigned to a real product.
    pub fn ean13(&mut self) -> String {
        let first = 1 + self.rng.next_below(9);
        let body = digits(self.rng, 11);
        let payload = format!("{first}{body}");
        let check = ean13_check_digit(&payload);
        append_check_digit(payload, check)
    }

    /// `UPC-A` barcode number: 12 digits ending in a valid check
    /// digit. Checksum-valid but not assigned to a real product.
    pub fn upc(&mut self) -> String {
        let payload = digits(self.rng, 11);
        let check = upc_check_digit(&payload);
        append_check_digit(payload, check)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        localized_pick, product_for, product_name_for, Commerce, EN_DEPARTMENTS, ID_DEPARTMENTS,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    /// Independent `EAN-13`/`ISBN-13` validation: weights 1, 3 from
    /// the left over all 13 digits (check digit has weight 1), sum a
    /// multiple of 10.
    fn ean13_valid(number: &str) -> bool {
        if number.len() != 13 || !number.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        let sum: u32 = number
            .bytes()
            .enumerate()
            .map(|(index, byte)| {
                let weight = if index % 2 == 0 { 1 } else { 3 };
                weight * u32::from(byte - b'0')
            })
            .sum();
        sum % 10 == 0
    }

    /// Independent `UPC-A` validation: weights 3, 1 from the left over
    /// all 12 digits (check digit has weight 1), sum a multiple of 10.
    fn upc_valid(number: &str) -> bool {
        if number.len() != 12 || !number.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        let sum: u32 = number
            .bytes()
            .enumerate()
            .map(|(index, byte)| {
                let weight = if index % 2 == 0 { 3 } else { 1 };
                weight * u32::from(byte - b'0')
            })
            .sum();
        sum % 10 == 0
    }

    #[test]
    fn isbn13_checksum_and_prefix() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut commerce = Commerce::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let isbn = commerce.isbn13();
            assert!(isbn.starts_with("978"), "{isbn}");
            assert!(ean13_valid(&isbn), "ISBN-13 checksum failed: {isbn}");
        }
    }

    #[test]
    fn ean13_and_upc_checksums() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut commerce = Commerce::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let ean = commerce.ean13();
            assert!(ean13_valid(&ean), "EAN-13 checksum failed: {ean}");
            let upc = commerce.upc();
            assert!(upc_valid(&upc), "UPC checksum failed: {upc}");
        }
    }

    #[test]
    fn departments_and_products_localized() {
        let mut rng = DeterministicRng::from_seed(11);
        let mut commerce = Commerce::new(&mut rng, Locale::default());
        for _ in 0..100 {
            assert_ne!(commerce.department(), "");
            assert_ne!(commerce.product_adjective(), "");
            assert_ne!(commerce.product_material(), "");
            assert!(commerce.product_name().split_whitespace().count() >= 3);
            assert!(commerce.product().split_whitespace().count() >= 4);
        }
        for _ in 0..200 {
            let department = localized_pick(&mut rng, "id_ID", EN_DEPARTMENTS, ID_DEPARTMENTS);
            assert!(
                ID_DEPARTMENTS.contains(&department.as_str()),
                "{department}"
            );
            assert!(
                product_name_for(&mut rng, "id_ID")
                    .split_whitespace()
                    .count()
                    >= 3
            );
            assert!(product_for(&mut rng, "id_ID").split_whitespace().count() >= 4);
            assert!(
                product_name_for(&mut rng, "en_US")
                    .split_whitespace()
                    .count()
                    >= 3
            );
            assert!(product_for(&mut rng, "en_US").split_whitespace().count() >= 4);
        }
    }

    #[test]
    fn price_format_and_bounds() {
        let mut rng = DeterministicRng::from_seed(3);
        let mut commerce = Commerce::new(&mut rng, Locale::default());
        assert_eq!(commerce.price(999, 999), "9.99");
        assert_eq!(commerce.price(5, 5), "0.05");
        assert_eq!(commerce.price(0, 0), "0.00");
        for _ in 0..1_000 {
            let text = commerce.price(100, 9_999);
            let (whole, fraction) = text.split_once('.').unwrap();
            let cents: i64 = whole.parse::<i64>().unwrap() * 100 + fraction.parse::<i64>().unwrap();
            assert!((100..=9_999).contains(&cents), "{text}");
            assert_eq!(fraction.len(), 2, "{text}");
        }
    }

    #[test]
    fn sku_shape() {
        let mut rng = DeterministicRng::from_seed(5);
        let mut commerce = Commerce::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let sku = commerce.sku();
            assert!(sku.contains('-'), "{sku}");
            assert!(
                sku.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-'),
                "{sku}"
            );
            assert!((8..=10).contains(&sku.len()), "{sku}");
        }
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(99);
        let mut rng_b = DeterministicRng::from_seed(99);
        let mut a = Commerce::new(&mut rng_a, Locale::default());
        let mut b = Commerce::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.product_name(), b.product_name());
            assert_eq!(a.isbn13(), b.isbn13());
            assert_eq!(a.price(0, 100_000), b.price(0, 100_000));
            assert_eq!(a.sku(), b.sku());
        }
    }
}
