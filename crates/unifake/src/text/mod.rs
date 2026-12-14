//! Placeholder text: words, sentences, paragraphs, slugs, titles,
//! and lines.
//!
//! Words come from small curated lists (common English plus classic
//! lorem words for the default locale, common Indonesian words for
//! `id_ID`), not from any external corpus, so licensing is trivial
//! and output is identical in every binding for a given seed. All
//! words are lowercase ASCII single tokens, which keeps slugs and
//! titles simple.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{pick, slugify};
use alloc::string::String;
use alloc::vec::Vec;

/// Curated words for the default (`en_US`) locale: common English
/// mixed with classic lorem vocabulary.
const EN_WORDS: &[&str] = &[
    "time",
    "year",
    "people",
    "way",
    "day",
    "world",
    "life",
    "hand",
    "part",
    "child",
    "eye",
    "woman",
    "place",
    "work",
    "week",
    "case",
    "point",
    "house",
    "water",
    "room",
    "mother",
    "area",
    "money",
    "story",
    "fact",
    "month",
    "right",
    "study",
    "book",
    "word",
    "business",
    "issue",
    "side",
    "kind",
    "head",
    "service",
    "friend",
    "father",
    "power",
    "hour",
    "game",
    "line",
    "member",
    "law",
    "car",
    "city",
    "name",
    "team",
    "minute",
    "idea",
    "body",
    "back",
    "parent",
    "face",
    "level",
    "office",
    "door",
    "health",
    "person",
    "art",
    "history",
    "party",
    "result",
    "change",
    "morning",
    "reason",
    "girl",
    "boy",
    "moment",
    "air",
    "teacher",
    "force",
    "love",
    "human",
    "light",
    "voice",
    "wife",
    "police",
    "mind",
    "price",
    "report",
    "garden",
    "river",
    "market",
    "window",
    "bridge",
    "summer",
    "winter",
    "letter",
    "music",
    "paper",
    "stone",
    "cloud",
    "field",
    "ocean",
    "mountain",
    "forest",
    "island",
    "village",
    "journey",
    "memory",
    "future",
    "present",
    "simple",
    "bright",
    "quiet",
    "gentle",
    "rapid",
    "golden",
    "silver",
    "happy",
    "clever",
    "brave",
    "calm",
    "proud",
    "lorem",
    "ipsum",
    "dolor",
    "amet",
    "consectetur",
    "adipiscing",
    "elit",
    "eiusmod",
    "tempor",
    "incididunt",
    "labore",
    "dolore",
    "magna",
    "aliqua",
    "enim",
    "minim",
    "veniam",
    "quis",
    "nostrud",
    "ullamco",
    "laboris",
    "aliquip",
    "commodo",
    "consequat",
    "duis",
    "aute",
    "irure",
    "voluptate",
    "velit",
    "esse",
    "cillum",
    "fugiat",
    "nulla",
    "pariatur",
    "excepteur",
    "sint",
    "occaecat",
    "cupidatat",
    "proident",
    "sunt",
    "culpa",
    "officia",
    "deserunt",
    "mollit",
    "anim",
    "laborum",
];

/// Curated common Indonesian words for `id_ID`.
const ID_WORDS: &[&str] = &[
    "waktu", "tahun", "orang", "cara", "hari", "rumah", "kota", "jalan", "buku", "anak", "ibu",
    "bapak", "teman", "kerja", "sekolah", "pasar", "pagi", "malam", "air", "tanah", "angin",
    "hujan", "matahari", "bulan", "bintang", "laut", "gunung", "sungai", "pohon", "bunga",
    "makanan", "minuman", "cerita", "bahasa", "negara", "dunia", "hidup", "cinta", "hati",
    "pikiran", "tangan", "mata", "kaki", "kepala", "pintu", "jendela", "meja", "kursi", "kertas",
    "pena", "komputer", "telepon", "mobil", "motor", "sepeda", "kereta", "pesawat", "kapal",
    "desa", "sawah", "kebun", "hutan", "langit", "awan", "api", "batu", "pasir", "garam", "gula",
    "kopi", "teh", "nasi", "roti", "buah", "sayur", "ikan", "ayam", "daging", "susu", "telur",
    "kasih", "sayang", "rindu", "senja", "fajar", "pelangi", "embun", "ombak", "danau", "pulau",
    "rimba", "ladang", "kampung", "keluarga", "sahabat", "guru", "murid", "dokter", "petani",
    "nelayan", "pedagang", "seniman", "penulis", "pembaca", "pelajar", "pekerja", "pemimpin",
];

/// Capitalize the first ASCII letter of `word`, leaving the rest
/// untouched. Curated words are lowercase ASCII, so this is exact.
fn capitalize(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut chars = word.chars();
    if let Some(first) = chars.next() {
        out.push(first.to_ascii_uppercase());
        out.push_str(chars.as_str());
    }
    out
}

/// Join `parts` with `separator` (manual join keeps this module free
/// of any extra `alloc` trait imports).
fn join(parts: &[String], separator: &str) -> String {
    let mut out = String::new();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            out.push_str(separator);
        }
        out.push_str(part);
    }
    out
}

/// Placeholder-text generator. Obtain via the `Faker` accessor for
/// this module.
#[derive(Debug)]
pub struct Text<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Text<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// The curated word list for this locale.
    fn word_list(&self) -> &'static [&'static str] {
        match self.locale.code() {
            "id_ID" => ID_WORDS,
            _ => EN_WORDS,
        }
    }

    /// One random lowercase word, e.g. `garden` or `rumah`.
    #[must_use]
    pub fn word(&mut self) -> String {
        let list = self.word_list();
        String::from(pick(self.rng, list))
    }

    /// `count` random lowercase words (may repeat).
    #[must_use]
    pub fn words(&mut self, count: usize) -> Vec<String> {
        (0..count).map(|_| self.word()).collect()
    }

    /// One sentence of `word_count` words: first word capitalized,
    /// words space-separated, ending with a period. `word_count` is
    /// clamped to at least 1 so the result is always a sentence.
    #[must_use]
    pub fn sentence(&mut self, word_count: usize) -> String {
        let words = self.words(word_count.max(1));
        let mut sentence = join(&words, " ");
        sentence = capitalize(&sentence);
        sentence.push('.');
        sentence
    }

    /// `count` sentences (each 4..=12 words) joined with single
    /// spaces. `sentences(0)` is the empty string.
    #[must_use]
    pub fn sentences(&mut self, count: usize) -> String {
        let sentences: Vec<String> = (0..count)
            .map(|_| {
                let word_count = 4 + usize::try_from(self.rng.next_below(9)).unwrap_or(0);
                self.sentence(word_count)
            })
            .collect();
        join(&sentences, " ")
    }

    /// One paragraph of `sentence_count` sentences.
    /// `paragraph(0)` is the empty string.
    #[must_use]
    pub fn paragraph(&mut self, sentence_count: usize) -> String {
        self.sentences(sentence_count)
    }

    /// `count` paragraphs, each of 3..=6 sentences.
    #[must_use]
    pub fn paragraphs(&mut self, count: usize) -> Vec<String> {
        (0..count)
            .map(|_| {
                let sentence_count = 3 + usize::try_from(self.rng.next_below(4)).unwrap_or(0);
                self.paragraph(sentence_count)
            })
            .collect()
    }

    /// URL-style slug of `word_count` words, e.g.
    /// `quiet-garden-river`. Only lowercase ASCII letters, digits,
    /// and single hyphens; no leading or trailing hyphen.
    /// `slug(0)` is the empty string.
    #[must_use]
    pub fn slug(&mut self, word_count: usize) -> String {
        let words = self.words(word_count);
        slugify(&join(&words, " "))
    }

    /// Title of `word_count` words in Title Case, e.g.
    /// `Quiet Garden River`. `title(0)` is the empty string.
    #[must_use]
    pub fn title(&mut self, word_count: usize) -> String {
        let titled: Vec<String> = self
            .words(word_count)
            .iter()
            .map(|word| capitalize(word))
            .collect();
        join(&titled, " ")
    }

    /// `count` lines of text, each 3..=8 words, first word
    /// capitalized, no trailing period.
    #[must_use]
    pub fn lines(&mut self, count: usize) -> Vec<String> {
        (0..count)
            .map(|_| {
                let word_count = 3 + usize::try_from(self.rng.next_below(6)).unwrap_or(0);
                let words = self.words(word_count);
                capitalize(&join(&words, " "))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn word_and_words() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut text = Text::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let word = text.word();
            assert_ne!(word, "");
            assert!(word.chars().all(|c| c.is_ascii_lowercase()), "word {word}");
        }
        assert_eq!(text.words(0).len(), 0);
        assert_eq!(text.words(7).len(), 7);
    }

    #[test]
    fn sentence_shape() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut text = Text::new(&mut rng, Locale::default());
        for word_count in [1_usize, 2, 5, 12] {
            let sentence = text.sentence(word_count);
            assert!(sentence.ends_with('.'), "sentence {sentence}");
            assert!(
                sentence
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase()),
                "sentence {sentence}"
            );
            assert_eq!(sentence.split_whitespace().count(), word_count);
        }
        // Clamped to one word, still a sentence.
        let sentence = text.sentence(0);
        assert!(sentence.ends_with('.'));
        assert_eq!(sentence.split_whitespace().count(), 1);

        let many = text.sentences(3);
        assert_eq!(many.matches('.').count(), 3);
        assert_eq!(text.sentences(0), "");
        assert_eq!(text.paragraph(0), "");
        let paragraph = text.paragraph(4);
        assert_eq!(paragraph.matches('.').count(), 4);
    }

    #[test]
    fn slug_charset() {
        let mut rng = DeterministicRng::from_seed(99);
        let mut text = Text::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let slug = text.slug(4);
            assert!(
                slug.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "slug {slug}"
            );
            assert!(!slug.starts_with('-') && !slug.ends_with('-'));
            assert!(!slug.contains("--"), "slug {slug}");
            assert_eq!(slug.split('-').count(), 4);
        }
        assert_eq!(text.slug(0), "");
    }

    #[test]
    fn title_paragraphs_lines_and_determinism() {
        let mut rng = DeterministicRng::from_seed(3);
        let mut text = Text::new(&mut rng, Locale::default());
        let title = text.title(3);
        assert_eq!(title.split_whitespace().count(), 3);
        assert!(title
            .split_whitespace()
            .all(|word| word.chars().next().is_some_and(|c| c.is_ascii_uppercase())));
        assert_eq!(text.title(0), "");

        let paragraphs = text.paragraphs(3);
        assert_eq!(paragraphs.len(), 3);
        assert!(paragraphs.iter().all(|p| p.ends_with('.')));
        assert_eq!(text.paragraphs(0).len(), 0);

        let lines = text.lines(5);
        assert_eq!(lines.len(), 5);
        assert!(lines
            .iter()
            .all(|line| !line.is_empty() && !line.ends_with('.')));

        let mut rng_a = DeterministicRng::from_seed(1234);
        let mut rng_b = DeterministicRng::from_seed(1234);
        let mut a = Text::new(&mut rng_a, Locale::default());
        let mut b = Text::new(&mut rng_b, Locale::default());
        assert_eq!(a.sentence(6), b.sentence(6));
        assert_eq!(a.paragraph(2), b.paragraph(2));
    }
}
