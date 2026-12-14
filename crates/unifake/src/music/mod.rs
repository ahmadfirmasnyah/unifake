//! Music generator: genres, instruments, invented artist names and
//! record labels, composed album and song titles, key signatures, and
//! tempos.
//!
//! Artist names, album titles, song titles, and labels are composed
//! from generic word pools, so no real artist, recording title, or
//! label brand is reproduced. Locale handling: `id_ID` uses Indonesian
//! genre/instrument lists (including traditional instruments) and
//! Indonesian title patterns; every other locale falls back to the
//! English lists. Key signatures and tempos are locale-independent.
//!
//! Provenance: every word list in this file is a curated set of common
//! generic terms written for unifake, not copied from incumbent faker
//! libraries' lists.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;

/// Music genres for `en_US`.
const EN_GENRES: &[&str] = &[
    "Pop",
    "Rock",
    "Jazz",
    "Blues",
    "Classical",
    "Hip Hop",
    "Electronic",
    "Dance",
    "Country",
    "Folk",
    "Reggae",
    "Metal",
    "Punk",
    "Indie Rock",
    "Alternative",
    "Rhythm and Blues",
    "Soul",
    "Funk",
    "Disco",
    "House",
    "Techno",
    "Trance",
    "Ambient",
    "Lo-Fi",
    "Synthwave",
    "Gospel",
    "Bluegrass",
    "Americana",
    "Latin",
    "Salsa",
    "Bossa Nova",
    "Flamenco",
    "Afrobeat",
    "K-Pop",
    "J-Pop",
    "World Music",
    "New Age",
    "Chillout",
    "Drum and Bass",
    "Dubstep",
    "Trap",
    "Acoustic",
    "Instrumental",
    "Choral",
    "Opera",
    "Symphonic",
    "Chamber Music",
    "Swing",
    "Bebop",
    "Fusion",
    "Progressive Rock",
    "Psychedelic Rock",
    "Garage Rock",
    "Shoegaze",
    "Dream Pop",
    "Emo",
    "Hardcore",
    "Ska",
];

/// Music genres for `id_ID`.
const ID_GENRES: &[&str] = &[
    "Pop Indonesia",
    "Rock",
    "Jazz",
    "Blues",
    "Klasik",
    "Hip Hop",
    "Elektronik",
    "Dangdut",
    "Keroncong",
    "Campursari",
    "Gamelan",
    "Musik Tradisional",
    "Lagu Daerah",
    "Qasidah",
    "Nasyid",
    "Reggae",
    "Metal",
    "Punk",
    "Indie",
    "Alternatif",
    "Soul",
    "Funk",
    "Disko",
    "House",
    "Tekno",
    "Ambient",
    "Lo-Fi",
    "Rohani",
    "Folk",
    "Akustik",
    "Instrumental",
    "Paduan Suara",
    "Orkestra",
    "Keroncong Modern",
    "Dangdut Koplo",
    "Pop Melayu",
    "Rock Melayu",
    "Jazz Fusion",
    "Bossa Nova",
    "Salsa",
    "Afrobeat",
    "K-Pop",
    "Musik Dunia",
    "New Age",
    "Chillout",
    "Drum and Bass",
    "Dubstep",
    "Ska",
];

/// Instruments for `en_US`.
const EN_INSTRUMENTS: &[&str] = &[
    "Piano",
    "Guitar",
    "Acoustic Guitar",
    "Electric Guitar",
    "Bass Guitar",
    "Violin",
    "Viola",
    "Cello",
    "Double Bass",
    "Flute",
    "Clarinet",
    "Oboe",
    "Bassoon",
    "Saxophone",
    "Trumpet",
    "Trombone",
    "French Horn",
    "Tuba",
    "Drums",
    "Percussion",
    "Harp",
    "Organ",
    "Synthesizer",
    "Keyboard",
    "Banjo",
    "Mandolin",
    "Ukulele",
    "Harmonica",
    "Accordion",
    "Bagpipes",
    "Marimba",
    "Xylophone",
    "Vibraphone",
    "Timpani",
    "Tambourine",
    "Triangle",
    "Cymbals",
    "Congas",
    "Bongos",
    "Djembe",
    "Cajon",
    "Kalimba",
    "Ocarina",
    "Recorder",
    "Piccolo",
    "English Horn",
    "Cornet",
    "Euphonium",
    "Didgeridoo",
    "Sitar",
    "Tabla",
    "Erhu",
    "Shamisen",
    "Koto",
    "Balalaika",
    "Bouzouki",
    "Fiddle",
    "Dulcimer",
    "Autoharp",
    "Lute",
    "Theremin",
    "Melodica",
    "Steel Drum",
    "Hang Drum",
    "Handpan",
];

/// Instruments for `id_ID`, including traditional instruments.
const ID_INSTRUMENTS: &[&str] = &[
    "Piano",
    "Gitar",
    "Gitar Akustik",
    "Gitar Elektrik",
    "Gitar Bass",
    "Biola",
    "Biola Alto",
    "Cello",
    "Kontrabas",
    "Seruling",
    "Klarinet",
    "Saksofon",
    "Terompet",
    "Trombon",
    "Drum",
    "Perkusi",
    "Harpa",
    "Organ",
    "Synthesizer",
    "Keyboard",
    "Ukulele",
    "Harmonika",
    "Akordion",
    "Angklung",
    "Kolintang",
    "Sasando",
    "Tifa",
    "Rebana",
    "Kecapi",
    "Suling",
    "Kendang",
    "Bonang",
    "Saron",
    "Gender",
    "Gambang",
    "Kenong",
    "Gong",
    "Calung",
    "Arumba",
    "Talempong",
    "Saluang",
    "Gambus",
    "Kulintang",
    "Gendang",
    "Kempul",
    "Demung",
    "Peking",
    "Slenthem",
];

/// Artist/title adjectives for `en_US`.
const EN_ADJECTIVES: &[&str] = &[
    "Velvet",
    "Paper",
    "Electric",
    "Midnight",
    "Hollow",
    "Amber",
    "Scarlet",
    "Golden",
    "Silent",
    "Wandering",
    "Burning",
    "Frozen",
    "Gentle",
    "Restless",
    "Lonely",
    "Radiant",
    "Shadowed",
    "Silver",
    "Crimson",
    "Emerald",
    "Ivory",
    "Patient",
    "Reckless",
    "Serene",
    "Vanishing",
    "Whispering",
    "Wild",
    "Coastal",
    "Northern",
    "Southern",
    "Ancient",
    "Modern",
    "Secret",
    "Broken",
    "Endless",
    "Forgotten",
    "Glass",
    "Hidden",
    "Quiet",
    "Unwritten",
    "Winter",
    "Summer",
    "Autumn",
    "River",
    "Mountain",
    "Desert",
    "Lunar",
    "Solar",
];

/// Artist/title nouns (singular) for `en_US`.
const EN_NOUNS: &[&str] = &[
    "Comet",
    "Harbor",
    "Garden",
    "Lantern",
    "Compass",
    "River",
    "Mountain",
    "Ocean",
    "Forest",
    "Island",
    "Bridge",
    "Tower",
    "Meadow",
    "Valley",
    "Canyon",
    "Glacier",
    "Lighthouse",
    "Archive",
    "Observatory",
    "Station",
    "Village",
    "Voyage",
    "Journey",
    "Letter",
    "Notebook",
    "Map",
    "Key",
    "Mirror",
    "Clock",
    "Bell",
    "Crown",
    "Feather",
    "Stone",
    "Flame",
    "Tide",
    "Moon",
    "Star",
    "Rain",
    "Wind",
    "Snow",
    "Ember",
    "Willow",
    "Cedar",
    "Falcon",
    "Aurora",
    "Meadowlark",
    "Nightingale",
];

/// Artist/title nouns (plural) for `en_US` band-style names.
const EN_PLURAL_NOUNS: &[&str] = &[
    "Comets",
    "Lanterns",
    "Wanderers",
    "Harvesters",
    "Cartographers",
    "Nightingales",
    "Falcons",
    "Willows",
    "Embers",
    "Tides",
    "Mirrors",
    "Clocks",
    "Bells",
    "Feathers",
    "Stones",
    "Flames",
    "Stars",
    "Rivers",
    "Mountains",
    "Islands",
    "Bridges",
    "Towers",
    "Meadows",
    "Valleys",
    "Canyons",
    "Glaciers",
    "Lighthouses",
    "Archives",
    "Stations",
    "Villages",
    "Voyagers",
    "Letters",
    "Notebooks",
    "Maps",
    "Keys",
    "Crowns",
    "Gardens",
    "Harbors",
    "Compasses",
    "Forests",
    "Oceans",
    "Deserts",
    "Orchards",
    "Markets",
    "Theatres",
    "Museums",
    "Workshops",
];

/// Invented one-word stage names for `en_US` solo artists.
const EN_STAGE_NAMES: &[&str] = &[
    "Alderline",
    "Briarveil",
    "Cindermark",
    "Dawnspire",
    "Emberfall",
    "Frosthaven",
    "Goldmere",
    "Hollowbrook",
    "Ironvale",
    "Juniperly",
    "Kestrelune",
    "Larkspur",
    "Marigold",
    "Nightjar",
    "Osierly",
    "Peregrine",
    "Quillmark",
    "Rowanfield",
    "Sablemere",
    "Thistledown",
    "Umberly",
    "Vesperine",
    "Wrenfield",
    "Yarrowmere",
    "Zephyra",
    "Amberline",
    "Bluepine",
    "Copperfield",
    "Dawnlight",
    "Elmcrest",
    "Fairwind",
    "Glacierly",
    "Havenmere",
    "Inletine",
    "Jasperly",
    "Kitefield",
    "Lindenmere",
    "Mistraline",
    "Northvale",
    "Oceanmere",
];

/// Artist/title adjectives for `id_ID`.
const ID_ADJECTIVES: &[&str] = &[
    "Sunyi",
    "Keemasan",
    "Tersembunyi",
    "Tenang",
    "Gelisah",
    "Kuno",
    "Rahasia",
    "Bercahaya",
    "Perak",
    "Zamrud",
    "Sabar",
    "Berani",
    "Damai",
    "Liar",
    "Bening",
    "Gelap",
    "Terang",
    "Jauh",
    "Hilang",
    "Kembali",
    "Terakhir",
    "Pertama",
    "Baru",
    "Indah",
    "Sederhana",
    "Megah",
    "Malam",
    "Fajar",
    "Senja",
    "Pesisir",
    "Pegunungan",
    "Sungai",
    "Gurun",
    "Musim Hujan",
    "Musim Kemarau",
    "Kesepian",
    "Terlupakan",
    "Dekat",
    "Lama",
    "Rindu",
];

/// Artist/title nouns for `id_ID`.
const ID_NOUNS: &[&str] = &[
    "Komet",
    "Pelabuhan",
    "Taman",
    "Lentera",
    "Kompas",
    "Sungai",
    "Gunung",
    "Samudra",
    "Hutan",
    "Pulau",
    "Jembatan",
    "Menara",
    "Lembah",
    "Ngarai",
    "Mercusuar",
    "Arsip",
    "Stasiun",
    "Desa",
    "Pelayaran",
    "Perjalanan",
    "Surat",
    "Catatan",
    "Peta",
    "Kunci",
    "Cermin",
    "Jam",
    "Lonceng",
    "Mahkota",
    "Bulu",
    "Batu",
    "Api",
    "Pasang",
    "Bulan",
    "Bintang",
    "Hujan",
    "Angin",
    "Embun",
    "Bara",
    "Cemara",
    "Elang",
    "Aurora",
    "Senja",
    "Fajar",
    "Malam",
    "Rindu",
    "Kenangan",
    "Mimpi",
    "Harapan",
];

/// Song-title verbs (base form) for `en_US` templates.
const EN_SONG_VERBS: &[&str] = &[
    "Falls",
    "Rises",
    "Burns",
    "Shines",
    "Waits",
    "Sings",
    "Dances",
    "Drifts",
    "Returns",
    "Disappears",
    "Glows",
    "Echoes",
    "Wanders",
    "Sleeps",
    "Wakes",
    "Breaks",
    "Mends",
    "Floats",
    "Turns",
    "Fades",
];

/// Key signatures: the 15 major and 15 minor keys.
const KEY_SIGNATURES: &[&str] = &[
    "C major",
    "G major",
    "D major",
    "A major",
    "E major",
    "B major",
    "F-sharp major",
    "C-sharp major",
    "F major",
    "B-flat major",
    "E-flat major",
    "A-flat major",
    "D-flat major",
    "G-flat major",
    "C-flat major",
    "A minor",
    "E minor",
    "B minor",
    "F-sharp minor",
    "C-sharp minor",
    "G-sharp minor",
    "D-sharp minor",
    "A-sharp minor",
    "D minor",
    "G minor",
    "C minor",
    "F minor",
    "B-flat minor",
    "E-flat minor",
    "A-flat minor",
];

/// Invented record-label name words for `en_US`.
const EN_LABEL_WORDS: &[&str] = &[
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

/// Invented record-label name words for `id_ID`.
const ID_LABEL_WORDS: &[&str] = &[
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
    "Nada",
    "Irama",
    "Senandung",
    "Gema",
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

/// Music generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Music<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Music<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A music genre, e.g. `"Jazz"` or, for `id_ID`, `"Dangdut"`.
    #[must_use]
    pub fn genre(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_GENRES)
        } else {
            pick(self.rng, EN_GENRES)
        }
    }

    /// A musical instrument, e.g. `"Cello"` or, for `id_ID`,
    /// `"Angklung"`.
    #[must_use]
    pub fn instrument(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_INSTRUMENTS)
        } else {
            pick(self.rng, EN_INSTRUMENTS)
        }
    }

    /// An invented artist name, e.g. `"The Velvet Comets"`, a one-word
    /// stage name, or, for `id_ID`, `"Lentera Senja"`.
    #[must_use]
    pub fn artist_name(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_NOUNS);
            let adjective = pick(self.rng, ID_ADJECTIVES);
            return match self.rng.next_below(3) {
                0 => format!("{first} {adjective}"),
                1 => format!("{first} dan {second}"),
                _ => format!("Senandung {first}"),
            };
        }
        match self.rng.next_below(3) {
            0 => {
                let adjective = pick(self.rng, EN_ADJECTIVES);
                let noun = pick(self.rng, EN_PLURAL_NOUNS);
                format!("The {adjective} {noun}")
            }
            1 => {
                let (first, second) = pick_distinct_pair(self.rng, EN_NOUNS);
                format!("{first} {second}")
            }
            _ => pick(self.rng, EN_STAGE_NAMES).into(),
        }
    }

    /// A composed fictional album title, e.g. `"Velvet Harbor"` or,
    /// for `id_ID`, `"Pelabuhan Sunyi"`.
    #[must_use]
    pub fn album_title(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_NOUNS);
            let adjective = pick(self.rng, ID_ADJECTIVES);
            return match self.rng.next_below(3) {
                0 => format!("{first} {adjective}"),
                1 => format!("{first} dan {second}"),
                _ => format!("Catatan {first}"),
            };
        }
        let (first, second) = pick_distinct_pair(self.rng, EN_NOUNS);
        let adjective = pick(self.rng, EN_ADJECTIVES);
        match self.rng.next_below(3) {
            0 => format!("{adjective} {first}"),
            1 => format!("{first} of the {second}"),
            _ => format!("The {adjective} {first} Sessions"),
        }
    }

    /// A composed fictional song title, e.g. `"When the Lantern
    /// Falls"` or, for `id_ID`, `"Senja di Pelabuhan"`.
    #[must_use]
    pub fn song_title(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_NOUNS);
            let adjective = pick(self.rng, ID_ADJECTIVES);
            return match self.rng.next_below(4) {
                0 => format!("{first} {adjective}"),
                1 => format!("{first} di {second}"),
                2 => format!("Untuk {first}"),
                _ => format!("{first} dan {second}"),
            };
        }
        let (first, second) = pick_distinct_pair(self.rng, EN_NOUNS);
        let adjective = pick(self.rng, EN_ADJECTIVES);
        let verb = pick(self.rng, EN_SONG_VERBS);
        match self.rng.next_below(4) {
            0 => format!("{adjective} {first}"),
            1 => format!("{first} in the {second}"),
            2 => format!("When the {first} {verb}"),
            _ => format!("{first} and {second}"),
        }
    }

    /// A key signature: one of the 15 major or 15 minor keys, e.g.
    /// `"E-flat major"` or `"F-sharp minor"`.
    #[must_use]
    pub fn key_signature(&mut self) -> &'static str {
        pick(self.rng, KEY_SIGNATURES)
    }

    /// A tempo in beats per minute, in `40..=208`.
    #[must_use]
    pub fn tempo_bpm(&mut self) -> u16 {
        40 + u16::try_from(self.rng.next_below(169)).unwrap_or(0)
    }

    /// An invented record-label name, e.g. `"Alder Beacon Records"`
    /// or, for `id_ID`, `"Lentera Nada Records"`.
    #[must_use]
    pub fn record_label(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_LABEL_WORDS);
            return match self.rng.next_below(3) {
                0 => format!("{first} {second} Records"),
                1 => format!("{first} Rekaman"),
                _ => format!("Label {first} {second}"),
            };
        }
        let (first, second) = pick_distinct_pair(self.rng, EN_LABEL_WORDS);
        match self.rng.next_below(3) {
            0 => format!("{first} {second} Records"),
            1 => format!("{first} Records"),
            _ => format!("{first} & {second} Music"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Music, EN_GENRES, EN_INSTRUMENTS, ID_GENRES, ID_INSTRUMENTS, KEY_SIGNATURES};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn all_methods_non_empty_and_in_range() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut music = Music::new(&mut rng, Locale::default());
        for _ in 0..200 {
            assert!(EN_GENRES.contains(&music.genre()));
            assert!(EN_INSTRUMENTS.contains(&music.instrument()));
            assert_ne!(music.artist_name(), "");
            assert!(music.album_title().split_whitespace().count() >= 2);
            assert!(music.song_title().split_whitespace().count() >= 2);
            assert!(KEY_SIGNATURES.contains(&music.key_signature()));
            assert!((40..=208).contains(&music.tempo_bpm()));
            assert_ne!(music.record_label(), "");
        }
        assert!(EN_GENRES.len() >= 40);
        assert!(EN_INSTRUMENTS.len() >= 40);
        assert_eq!(KEY_SIGNATURES.len(), 30);
    }

    #[test]
    fn indonesian_lists_are_used() {
        let mut rng = DeterministicRng::from_seed(7);
        for _ in 0..200 {
            assert!(ID_GENRES.contains(&super::pick(&mut rng, ID_GENRES)));
            assert!(ID_INSTRUMENTS.contains(&super::pick(&mut rng, ID_INSTRUMENTS)));
        }
        assert!(ID_GENRES.len() >= 40);
        assert!(ID_INSTRUMENTS.len() >= 40);
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(99);
        let mut rng_b = DeterministicRng::from_seed(99);
        let mut a = Music::new(&mut rng_a, Locale::default());
        let mut b = Music::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.genre(), b.genre());
            assert_eq!(a.instrument(), b.instrument());
            assert_eq!(a.artist_name(), b.artist_name());
            assert_eq!(a.album_title(), b.album_title());
            assert_eq!(a.song_title(), b.song_title());
            assert_eq!(a.key_signature(), b.key_signature());
            assert_eq!(a.tempo_bpm(), b.tempo_bpm());
            assert_eq!(a.record_label(), b.record_label());
        }
    }
}
