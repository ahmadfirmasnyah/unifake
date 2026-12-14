//! Book generator: composed titles, genres, fictional authors and
//! publishers, ISBN-13s with a valid check digit, page counts, and
//! language editions.
//!
//! Titles are composed from generic word pools and publishers and
//! authors are invented combinations, so no real book title, author,
//! or publisher brand is reproduced. Locale handling: `id_ID` uses
//! Indonesian lists and title patterns; every other locale falls back
//! to the English lists.
//!
//! Provenance: every word list in this file is a curated set of common
//! generic terms written for unifake, not copied from incumbent faker
//! libraries' lists.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pick};
use alloc::format;
use alloc::string::String;

/// Book genres for `en_US`.
const EN_GENRES: &[&str] = &[
    "Literary Fiction",
    "Mystery",
    "Thriller",
    "Romance",
    "Fantasy",
    "Science Fiction",
    "Horror",
    "Historical Fiction",
    "Biography",
    "Memoir",
    "Poetry",
    "Drama",
    "Comedy",
    "Adventure",
    "Crime",
    "Dystopian Fiction",
    "Young Adult Fiction",
    "Children's Books",
    "Fairy Tales",
    "Mythology",
    "Philosophy",
    "Psychology",
    "Business",
    "Economics",
    "Politics",
    "Popular Science",
    "Technology",
    "Health and Wellness",
    "Cooking",
    "Travel",
    "Sports",
    "Music",
    "Art",
    "Photography",
    "Religion and Spirituality",
    "Self-Development",
    "Education",
    "Language",
    "Law",
    "Environment",
    "Astronomy",
    "Mathematics",
    "Short Stories",
    "Graphic Novels",
    "Essays",
    "Literary Criticism",
    "Anthologies",
    "Reference",
];

/// Book genres for `id_ID`.
const ID_GENRES: &[&str] = &[
    "Fiksi Sastra",
    "Misteri",
    "Thriller",
    "Romansa",
    "Fantasi",
    "Fiksi Ilmiah",
    "Horor",
    "Fiksi Sejarah",
    "Biografi",
    "Memoar",
    "Puisi",
    "Drama",
    "Komedi",
    "Petualangan",
    "Kriminal",
    "Fiksi Distopia",
    "Fiksi Remaja",
    "Buku Anak",
    "Dongeng",
    "Mitologi",
    "Filsafat",
    "Psikologi",
    "Bisnis",
    "Ekonomi",
    "Politik",
    "Sains Populer",
    "Teknologi",
    "Kesehatan",
    "Memasak",
    "Perjalanan",
    "Olahraga",
    "Musik",
    "Seni",
    "Fotografi",
    "Agama dan Spiritualitas",
    "Pengembangan Diri",
    "Pendidikan",
    "Bahasa",
    "Hukum",
    "Lingkungan",
    "Astronomi",
    "Matematika",
    "Cerpen",
    "Novel Grafis",
    "Esai",
    "Kritik Sastra",
    "Antologi",
    "Referensi",
];

/// Title adjectives for `en_US`.
const EN_TITLE_ADJECTIVES: &[&str] = &[
    "Silent",
    "Amber",
    "Velvet",
    "Paper",
    "Glass",
    "Hidden",
    "Golden",
    "Scarlet",
    "Quiet",
    "Broken",
    "Endless",
    "Forgotten",
    "Hollow",
    "Electric",
    "Midnight",
    "Northern",
    "Southern",
    "Wandering",
    "Burning",
    "Frozen",
    "Gentle",
    "Restless",
    "Ancient",
    "Modern",
    "Secret",
    "Lonely",
    "Radiant",
    "Shadowed",
    "Silver",
    "Crimson",
    "Emerald",
    "Ivory",
    "Obsidian",
    "Patient",
    "Reckless",
    "Serene",
    "Tempestuous",
    "Unwritten",
    "Vanishing",
    "Whispering",
    "Wild",
    "Winter",
    "Summer",
    "Autumn",
    "Coastal",
    "Mountain",
    "River",
    "Desert",
];

/// Title nouns for `en_US`.
const EN_TITLE_NOUNS: &[&str] = &[
    "Harbor",
    "Garden",
    "Library",
    "Compass",
    "Lantern",
    "Atlas",
    "River",
    "Mountain",
    "Ocean",
    "Forest",
    "Desert",
    "Island",
    "Bridge",
    "Tower",
    "Market",
    "Orchard",
    "Meadow",
    "Valley",
    "Canyon",
    "Glacier",
    "Lighthouse",
    "Archive",
    "Observatory",
    "Workshop",
    "Theatre",
    "Museum",
    "Station",
    "Village",
    "Kingdom",
    "Empire",
    "Republic",
    "Voyage",
    "Journey",
    "Letter",
    "Notebook",
    "Map",
    "Key",
    "Door",
    "Window",
    "Mirror",
    "Clock",
    "Bell",
    "Crown",
    "Sword",
    "Feather",
    "Stone",
    "Flame",
    "Tide",
];

/// Title adjectives for `id_ID`.
const ID_TITLE_ADJECTIVES: &[&str] = &[
    "Sunyi",
    "Keemasan",
    "Tersembunyi",
    "Terlupakan",
    "Tenang",
    "Gelisah",
    "Kuno",
    "Rahasia",
    "Kesepian",
    "Bercahaya",
    "Perak",
    "Merah",
    "Zamrud",
    "Sabar",
    "Berani",
    "Damai",
    "Liar",
    "Musim Hujan",
    "Musim Kemarau",
    "Pesisir",
    "Pegunungan",
    "Sungai",
    "Gurun",
    "Malam",
    "Fajar",
    "Senja",
    "Bening",
    "Gelap",
    "Terang",
    "Jauh",
    "Dekat",
    "Hilang",
    "Kembali",
    "Terakhir",
    "Pertama",
    "Baru",
    "Lama",
    "Indah",
    "Sederhana",
    "Megah",
];

/// Title nouns for `id_ID`.
const ID_TITLE_NOUNS: &[&str] = &[
    "Pelabuhan",
    "Taman",
    "Perpustakaan",
    "Kompas",
    "Lentera",
    "Atlas",
    "Sungai",
    "Gunung",
    "Samudra",
    "Hutan",
    "Gurun",
    "Pulau",
    "Jembatan",
    "Menara",
    "Pasar",
    "Kebun",
    "Lembah",
    "Ngarai",
    "Mercusuar",
    "Arsip",
    "Observatorium",
    "Bengkel",
    "Teater",
    "Museum",
    "Stasiun",
    "Desa",
    "Kerajaan",
    "Kekaisaran",
    "Republik",
    "Pelayaran",
    "Perjalanan",
    "Surat",
    "Catatan",
    "Peta",
    "Kunci",
    "Pintu",
    "Jendela",
    "Cermin",
    "Jam",
    "Lonceng",
    "Mahkota",
    "Pedang",
    "Bulu",
    "Batu",
    "Api",
    "Pasang",
    "Bintang",
    "Bulan",
];

/// Author first names for `en_US` (this module's own list).
const EN_AUTHOR_FIRST_NAMES: &[&str] = &[
    "Amelia",
    "Benjamin",
    "Clara",
    "Daniel",
    "Eleanor",
    "Felix",
    "Grace",
    "Henry",
    "Iris",
    "Jonas",
    "Katherine",
    "Liam",
    "Margaret",
    "Nathan",
    "Olivia",
    "Patrick",
    "Quinn",
    "Rosa",
    "Samuel",
    "Tessa",
    "Umar",
    "Vera",
    "Walter",
    "Xenia",
    "Yusuf",
    "Zara",
    "Arthur",
    "Beatrice",
    "Cedric",
    "Diana",
    "Edmund",
    "Fiona",
    "George",
    "Harriet",
    "Isaac",
    "Julia",
    "Kenneth",
    "Laura",
    "Marcus",
    "Nina",
    "Oscar",
    "Priya",
    "Rupert",
    "Selena",
    "Tobias",
    "Uma",
    "Victor",
    "Wendy",
];

/// Author last names for `en_US` (this module's own list).
const EN_AUTHOR_LAST_NAMES: &[&str] = &[
    "Hartwell",
    "Blackwood",
    "Stonefield",
    "Ashford",
    "Briarwood",
    "Caldwell",
    "Davenport",
    "Ellsworth",
    "Fairbanks",
    "Glenwood",
    "Harrington",
    "Inglewood",
    "Kingsley",
    "Lockwood",
    "Millbrook",
    "Norwood",
    "Oakmont",
    "Pembroke",
    "Quinlan",
    "Ravensworth",
    "Sterling",
    "Thornbury",
    "Underhill",
    "Valebridge",
    "Westfield",
    "Yardley",
    "Zeller",
    "Abernathy",
    "Bexley",
    "Cornhill",
    "Dunfield",
    "Eastwood",
    "Fenwick",
    "Grantham",
    "Hollowbrook",
    "Ironfield",
    "Jessamine",
    "Kirkwood",
    "Lindenwood",
    "Marlowe",
    "Netherfield",
    "Otterbrook",
    "Pemberton",
    "Quarryfield",
    "Rookwood",
    "Sandhurst",
    "Tarnmoor",
    "Ullswater",
];

/// Author first names for `id_ID` (this module's own list).
const ID_AUTHOR_FIRST_NAMES: &[&str] = &[
    "Andi", "Budi", "Citra", "Dewi", "Eko", "Fitri", "Galih", "Hana", "Irfan", "Joko", "Kartika",
    "Lestari", "Made", "Nadia", "Oki", "Putri", "Rudi", "Sari", "Taufik", "Utami", "Vina", "Wahyu",
    "Yuni", "Zainal", "Agus", "Bambang", "Cahya", "Dian", "Endah", "Fajar", "Gita", "Hendra",
    "Intan", "Jaya", "Kusuma", "Laras", "Mega", "Nur", "Okta", "Prasetyo", "Rina", "Slamet",
    "Tari", "Udin", "Wulan", "Yoga", "Zahra", "Arief",
];

/// Author last names for `id_ID` (this module's own list).
const ID_AUTHOR_LAST_NAMES: &[&str] = &[
    "Pratama",
    "Saputra",
    "Saputri",
    "Wijaya",
    "Kusuma",
    "Nugroho",
    "Hidayat",
    "Rahmawati",
    "Firmansyah",
    "Anggraini",
    "Setiawan",
    "Puspita",
    "Ramadhan",
    "Nugraha",
    "Salim",
    "Halim",
    "Gunawan",
    "Hartono",
    "Santoso",
    "Wibowo",
    "Purnama",
    "Mahardika",
    "Nugraheni",
    "Pradana",
    "Aditya",
    "Bagaskara",
    "Cahyono",
    "Darmawan",
    "Erlangga",
    "Fauzi",
    "Ginting",
    "Hakim",
    "Irawan",
    "Jatmiko",
    "Kurniawan",
    "Lubis",
    "Maulana",
    "Nasution",
    "Oktaviani",
    "Permana",
    "Rahardjo",
    "Siregar",
    "Tanjung",
    "Utama",
    "Wardhana",
    "Yuliana",
    "Zulkarnain",
    "Ananda",
];

/// Invented publisher name words for `en_US`.
const EN_PUBLISHER_WORDS: &[&str] = &[
    "Alder",
    "Beacon",
    "Cedar",
    "Driftwood",
    "Ember",
    "Falcon",
    "Granite",
    "Harbor",
    "Ironwood",
    "Juniper",
    "Keystone",
    "Lakeshore",
    "Meadowbrook",
    "Northfield",
    "Oceanview",
    "Pinecrest",
    "Quarry",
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
    "Dunmore",
    "Elmcrest",
    "Fairwind",
    "Glacier",
    "Holloway",
    "Inlet",
    "Jasper",
    "Kestrel",
    "Larkspur",
    "Marigold",
    "Nightingale",
    "Osier",
    "Peregrine",
    "Quill",
    "Rowan",
    "Sable",
    "Thistledown",
    "Umber",
    "Vesper",
    "Wrenfield",
    "Yarrow",
];

/// Publisher suffixes for `en_US`.
const EN_PUBLISHER_SUFFIXES: &[&str] = &[
    "Publishing",
    "Press",
    "Books",
    "Publishing House",
    "Publications",
    "Media",
    "Editions",
    "Print",
];

/// Invented publisher name words for `id_ID`.
const ID_PUBLISHER_WORDS: &[&str] = &[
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
    "Pustaka",
    "Sastra",
    "Wacana",
    "Aksara",
];

/// Language editions for `en_US`.
const EN_LANGUAGE_EDITIONS: &[&str] = &[
    "English Edition",
    "Spanish Edition",
    "French Edition",
    "German Edition",
    "Italian Edition",
    "Portuguese Edition",
    "Dutch Edition",
    "Japanese Edition",
    "Korean Edition",
    "Mandarin Chinese Edition",
    "Hindi Edition",
    "Arabic Edition",
    "Russian Edition",
    "Polish Edition",
    "Turkish Edition",
    "Vietnamese Edition",
    "Thai Edition",
    "Indonesian Edition",
    "Malay Edition",
    "Swedish Edition",
    "Norwegian Edition",
    "Danish Edition",
    "Finnish Edition",
    "Greek Edition",
];

/// Language editions for `id_ID`.
const ID_LANGUAGE_EDITIONS: &[&str] = &[
    "Edisi Bahasa Indonesia",
    "Edisi Bahasa Inggris",
    "Edisi Bahasa Melayu",
    "Edisi Bahasa Jawa",
    "Edisi Bahasa Sunda",
    "Edisi Bahasa Bali",
    "Edisi Bahasa Minangkabau",
    "Edisi Bahasa Bugis",
    "Edisi Bahasa Aceh",
    "Edisi Bahasa Batak",
    "Edisi Bahasa Madura",
    "Edisi Bahasa Banjar",
    "Edisi Bahasa Dayak",
    "Edisi Dwibahasa Indonesia-Inggris",
    "Edisi Dwibahasa Indonesia-Melayu",
    "Edisi Bahasa Arab",
    "Edisi Bahasa Mandarin",
    "Edisi Bahasa Jepang",
    "Edisi Bahasa Korea",
    "Edisi Bahasa Belanda",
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

/// ISBN-13 check digit for the first 12 digits (weights 1 and 3).
fn isbn13_check_digit(first_twelve: &str) -> u8 {
    let mut sum: u32 = 0;
    for (index, byte) in first_twelve.bytes().enumerate() {
        let digit = u32::from(byte.saturating_sub(b'0'));
        sum += if index % 2 == 0 { digit } else { digit * 3 };
    }
    u8::try_from((10 - sum % 10) % 10).unwrap_or(0)
}

/// Book generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Book<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Book<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A composed fictional book title, e.g. `"The Silent Harbor"` or,
    /// for `id_ID`, `"Pelabuhan Sunyi"`. Titles are assembled from
    /// generic word pools, never copied from real books.
    #[must_use]
    pub fn title(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_TITLE_NOUNS);
            let adjective = pick(self.rng, ID_TITLE_ADJECTIVES);
            return match self.rng.next_below(4) {
                0 => format!("{first} {adjective}"),
                1 => format!("{first} dan {second}"),
                2 => format!("Di Balik {first}"),
                _ => format!("Catatan tentang {first} {adjective}"),
            };
        }
        let (first, second) = pick_distinct_pair(self.rng, EN_TITLE_NOUNS);
        let adjective = pick(self.rng, EN_TITLE_ADJECTIVES);
        match self.rng.next_below(4) {
            0 => format!("The {adjective} {first}"),
            1 => format!("{first} of the {second}"),
            2 => format!("The {first} and the {second}"),
            _ => format!("{adjective} {first}: Notes on the {second}"),
        }
    }

    /// A book genre, e.g. `"Science Fiction"` or `"Fiksi Ilmiah"`.
    #[must_use]
    pub fn genre(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_GENRES)
        } else {
            pick(self.rng, EN_GENRES)
        }
    }

    /// A fictional author name from this module's own name lists,
    /// e.g. `"Amelia Hartwell"` or `"Andi Pratama"`.
    #[must_use]
    pub fn author_name(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let first = pick(self.rng, ID_AUTHOR_FIRST_NAMES);
            let last = pick(self.rng, ID_AUTHOR_LAST_NAMES);
            format!("{first} {last}")
        } else {
            let first = pick(self.rng, EN_AUTHOR_FIRST_NAMES);
            let last = pick(self.rng, EN_AUTHOR_LAST_NAMES);
            format!("{first} {last}")
        }
    }

    /// An invented publisher name, e.g. `"Alder Beacon Press"` or,
    /// for `id_ID`, `"Penerbit Lentera Samudra"`.
    #[must_use]
    pub fn publisher(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_PUBLISHER_WORDS);
            return match self.rng.next_below(3) {
                0 => format!("Penerbit {first} {second}"),
                1 => format!("{first} {second} Pustaka"),
                _ => format!("Penerbit {first}"),
            };
        }
        let (first, second) = pick_distinct_pair(self.rng, EN_PUBLISHER_WORDS);
        let suffix = pick(self.rng, EN_PUBLISHER_SUFFIXES);
        match self.rng.next_below(3) {
            0 => format!("{first} {second} {suffix}"),
            1 => format!("{first} & {second} {suffix}"),
            _ => format!("{first} {suffix}"),
        }
    }

    /// An ISBN-13 as 13 digits (no hyphens) starting with `978` or
    /// `979`, with a valid ISBN-13 check digit.
    #[must_use]
    pub fn isbn13(&mut self) -> String {
        let prefix = if self.rng.next_below(4) == 0 {
            "979"
        } else {
            "978"
        };
        let body = format!("{prefix}{}", digits(self.rng, 9));
        let check = isbn13_check_digit(&body);
        format!("{body}{check}")
    }

    /// A plausible page count in `80..=1000`.
    #[must_use]
    pub fn page_count(&mut self) -> u32 {
        80 + u32::try_from(self.rng.next_below(921)).unwrap_or(0)
    }

    /// A language edition label, e.g. `"Spanish Edition"` or
    /// `"Edisi Bahasa Indonesia"`.
    #[must_use]
    pub fn language_edition(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_LANGUAGE_EDITIONS)
        } else {
            pick(self.rng, EN_LANGUAGE_EDITIONS)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        isbn13_check_digit, Book, EN_GENRES, EN_LANGUAGE_EDITIONS, ID_GENRES, ID_LANGUAGE_EDITIONS,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    /// Independent ISBN-13 validation: weighted sum is a multiple of 10.
    fn isbn13_is_valid(isbn: &str) -> bool {
        if isbn.len() != 13 || !isbn.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
        let sum: u32 = isbn
            .bytes()
            .enumerate()
            .map(|(index, byte)| {
                let digit = u32::from(byte - b'0');
                if index % 2 == 0 {
                    digit
                } else {
                    digit * 3
                }
            })
            .sum();
        sum % 10 == 0
    }

    #[test]
    fn isbn13_has_valid_checksum() {
        // Known-valid ISBN-13 prefix/check-digit pair.
        assert_eq!(isbn13_check_digit("978030640615"), 7);
        let mut rng = DeterministicRng::from_seed(42);
        let mut book = Book::new(&mut rng, Locale::default());
        for _ in 0..1_000 {
            let isbn = book.isbn13();
            assert!(
                isbn.starts_with("978") || isbn.starts_with("979"),
                "bad prefix: {isbn}"
            );
            assert!(isbn13_is_valid(&isbn), "bad checksum: {isbn}");
        }
    }

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn all_methods_non_empty_and_in_range() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut book = Book::new(&mut rng, Locale::default());
        for _ in 0..200 {
            assert!(book.title().split_whitespace().count() >= 2);
            assert!(EN_GENRES.contains(&book.genre()));
            assert_eq!(book.author_name().split_whitespace().count(), 2);
            assert_ne!(book.publisher(), "");
            assert!((80..=1000).contains(&book.page_count()));
            assert!(EN_LANGUAGE_EDITIONS.contains(&book.language_edition()));
        }
    }

    #[test]
    fn indonesian_lists_are_used() {
        let mut rng = DeterministicRng::from_seed(11);
        for _ in 0..200 {
            assert!(ID_GENRES.contains(&super::pick(&mut rng, ID_GENRES)));
            assert!(ID_LANGUAGE_EDITIONS.contains(&super::pick(&mut rng, ID_LANGUAGE_EDITIONS)));
        }
        assert!(ID_GENRES.len() >= 40);
        assert!(EN_GENRES.len() >= 40);
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(99);
        let mut rng_b = DeterministicRng::from_seed(99);
        let mut a = Book::new(&mut rng_a, Locale::default());
        let mut b = Book::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.title(), b.title());
            assert_eq!(a.genre(), b.genre());
            assert_eq!(a.author_name(), b.author_name());
            assert_eq!(a.publisher(), b.publisher());
            assert_eq!(a.isbn13(), b.isbn13());
            assert_eq!(a.page_count(), b.page_count());
            assert_eq!(a.language_edition(), b.language_edition());
        }
    }
}
