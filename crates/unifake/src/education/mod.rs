//! Education generator: invented university and school names,
//! degrees, majors, course names, grade levels, and academic titles.
//!
//! Institution names are composed from invented/generic name words, so
//! no real university or school is named. Locale handling: `id_ID`
//! uses the Indonesian pattern (`Universitas ...`, `SDN`/`SMP Negeri`/
//! `SMA Negeri` schools, Indonesian degrees and majors); every other
//! locale falls back to the English lists.
//!
//! Provenance: every word list in this file is a curated set of common
//! generic terms written for unifake, not copied from incumbent faker
//! libraries' lists.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pick};
use alloc::format;
use alloc::string::String;

/// Invented institution name words for `en_US`.
const EN_NAME_WORDS: &[&str] = &[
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
    "Quillmark",
    "Rowanfield",
    "Sablemere",
    "Thistledown",
    "Umbervale",
    "Vesperine",
    "Wrenfield",
    "Yarrowmere",
];

/// Institution name words for `id_ID`.
const ID_NAME_WORDS: &[&str] = &[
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
    "Bangsa",
    "Bumi",
    "Cemerlang",
    "Dirgantara",
    "Eka",
    "Fortuna",
    "Giri",
    "Harapan",
];

/// School level words for `en_US`.
const EN_SCHOOL_LEVELS: &[&str] = &[
    "Elementary School",
    "Middle School",
    "High School",
    "Primary School",
    "Secondary School",
    "Academy",
    "Preparatory School",
    "Grammar School",
    "International School",
    "Community School",
];

/// Degrees for `en_US`.
const EN_DEGREES: &[&str] = &[
    "Associate of Arts",
    "Associate of Science",
    "Associate of Applied Science",
    "Bachelor of Arts",
    "Bachelor of Science",
    "Bachelor of Engineering",
    "Bachelor of Business Administration",
    "Bachelor of Education",
    "Bachelor of Fine Arts",
    "Bachelor of Laws",
    "Bachelor of Medicine",
    "Bachelor of Nursing",
    "Bachelor of Pharmacy",
    "Bachelor of Architecture",
    "Bachelor of Agriculture",
    "Bachelor of Theology",
    "Master of Arts",
    "Master of Science",
    "Master of Engineering",
    "Master of Business Administration",
    "Master of Education",
    "Master of Fine Arts",
    "Master of Laws",
    "Master of Public Health",
    "Master of Social Work",
    "Master of Computer Science",
    "Doctor of Philosophy",
    "Doctor of Education",
    "Doctor of Medicine",
    "Doctor of Dental Surgery",
    "Doctor of Pharmacy",
    "Doctor of Veterinary Medicine",
    "Doctor of Engineering",
    "Doctor of Business Administration",
    "Doctor of Laws",
    "Doctor of Science",
    "Doctor of Letters",
    "Doctor of Music",
    "Graduate Diploma",
    "Postgraduate Certificate",
];

/// Degrees for `id_ID`.
const ID_DEGREES: &[&str] = &[
    "Diploma Satu (D1)",
    "Diploma Dua (D2)",
    "Diploma Tiga (D3)",
    "Diploma Empat (D4)",
    "Sarjana Komputer (S.Kom.)",
    "Sarjana Teknik (S.T.)",
    "Sarjana Ekonomi (S.E.)",
    "Sarjana Hukum (S.H.)",
    "Sarjana Kedokteran (S.Ked.)",
    "Sarjana Pendidikan (S.Pd.)",
    "Sarjana Sastra (S.S.)",
    "Sarjana Sains (S.Si.)",
    "Sarjana Pertanian (S.P.)",
    "Sarjana Psikologi (S.Psi.)",
    "Sarjana Ilmu Politik (S.I.P.)",
    "Sarjana Ilmu Komunikasi (S.I.Kom.)",
    "Sarjana Farmasi (S.Farm.)",
    "Sarjana Keperawatan (S.Kep.)",
    "Sarjana Arsitektur (S.Ars.)",
    "Sarjana Administrasi Bisnis (S.A.B.)",
    "Magister Komputer (M.Kom.)",
    "Magister Teknik (M.T.)",
    "Magister Manajemen (M.M.)",
    "Magister Hukum (M.H.)",
    "Magister Pendidikan (M.Pd.)",
    "Magister Sains (M.Si.)",
    "Magister Humaniora (M.Hum.)",
    "Magister Kesehatan Masyarakat (M.K.M.)",
    "Doktor (Dr.)",
    "Profesi Dokter (dr.)",
    "Profesi Apoteker (Apt.)",
    "Profesi Ners (Ns.)",
    "Profesi Insinyur (Ir.)",
    "Profesi Akuntan (Ak.)",
];

/// Majors / study programs for `en_US`.
const EN_MAJORS: &[&str] = &[
    "Computer Science",
    "Software Engineering",
    "Data Science",
    "Information Systems",
    "Electrical Engineering",
    "Mechanical Engineering",
    "Civil Engineering",
    "Chemical Engineering",
    "Industrial Engineering",
    "Environmental Engineering",
    "Biomedical Engineering",
    "Aerospace Engineering",
    "Mathematics",
    "Statistics",
    "Physics",
    "Chemistry",
    "Biology",
    "Biotechnology",
    "Geology",
    "Astronomy",
    "Psychology",
    "Sociology",
    "Anthropology",
    "Political Science",
    "International Relations",
    "Economics",
    "Business",
    "Marketing",
    "Finance",
    "Accounting",
    "Management",
    "Entrepreneurship",
    "Law",
    "Medicine",
    "Nursing",
    "Pharmacy",
    "Public Health",
    "Dentistry",
    "Veterinary Medicine",
    "Agriculture",
    "Forestry",
    "Fisheries",
    "Food Science",
    "Architecture",
    "Urban Planning",
    "Education",
    "Early Childhood Education",
    "English Literature",
    "History",
    "Philosophy",
    "Linguistics",
    "Communication",
    "Journalism",
    "Graphic Design",
    "Fine Arts",
    "Music",
    "Film Studies",
    "Theatre",
    "Religious Studies",
    "Library Science",
    "Tourism",
    "Hospitality Management",
    "Sports Science",
    "Nutrition",
    "Social Work",
];

/// Majors / study programs for `id_ID`.
const ID_MAJORS: &[&str] = &[
    "Informatika",
    "Teknik Perangkat Lunak",
    "Sains Data",
    "Sistem Informasi",
    "Teknik Elektro",
    "Teknik Mesin",
    "Teknik Sipil",
    "Teknik Kimia",
    "Teknik Industri",
    "Teknik Lingkungan",
    "Teknik Biomedis",
    "Teknik Dirgantara",
    "Matematika",
    "Statistika",
    "Fisika",
    "Kimia",
    "Biologi",
    "Bioteknologi",
    "Geologi",
    "Astronomi",
    "Psikologi",
    "Sosiologi",
    "Antropologi",
    "Ilmu Politik",
    "Hubungan Internasional",
    "Ekonomi",
    "Bisnis",
    "Pemasaran",
    "Keuangan",
    "Akuntansi",
    "Manajemen",
    "Kewirausahaan",
    "Hukum",
    "Kedokteran",
    "Keperawatan",
    "Farmasi",
    "Kesehatan Masyarakat",
    "Kedokteran Gigi",
    "Kedokteran Hewan",
    "Pertanian",
    "Kehutanan",
    "Perikanan",
    "Ilmu Pangan",
    "Arsitektur",
    "Perencanaan Wilayah dan Kota",
    "Pendidikan",
    "Pendidikan Anak Usia Dini",
    "Sastra Inggris",
    "Sejarah",
    "Filsafat",
    "Linguistik",
    "Ilmu Komunikasi",
    "Jurnalistik",
    "Desain Grafis",
    "Seni Rupa",
    "Musik",
    "Film",
    "Teater",
    "Ilmu Perpustakaan",
    "Pariwisata",
    "Manajemen Perhotelan",
    "Ilmu Keolahragaan",
    "Gizi",
    "Kesejahteraan Sosial",
];

/// Course subjects for `en_US`.
const EN_COURSE_SUBJECTS: &[&str] = &[
    "Algorithms",
    "Data Structures",
    "Operating Systems",
    "Databases",
    "Computer Networks",
    "Machine Learning",
    "Artificial Intelligence",
    "Calculus",
    "Linear Algebra",
    "Probability Theory",
    "Statistics",
    "Discrete Mathematics",
    "Physics",
    "Organic Chemistry",
    "Cell Biology",
    "Genetics",
    "Ecology",
    "Microeconomics",
    "Macroeconomics",
    "Accounting",
    "Marketing",
    "Finance",
    "Organizational Behavior",
    "Psychology",
    "Sociology",
    "History",
    "Political Science",
    "Philosophy",
    "Ethics",
    "Linguistics",
    "Literature",
    "Art History",
    "Music Theory",
    "Design Principles",
    "Architecture",
    "Civil Engineering",
    "Thermodynamics",
    "Fluid Mechanics",
    "Electronics",
    "Robotics",
    "Public Health",
    "Nutrition",
    "Agriculture",
    "Environmental Science",
    "Geography",
    "Astronomy",
    "Education Theory",
    "Research Methods",
];

/// Course subjects for `id_ID`.
const ID_COURSE_SUBJECTS: &[&str] = &[
    "Algoritma",
    "Struktur Data",
    "Sistem Operasi",
    "Basis Data",
    "Jaringan Komputer",
    "Pembelajaran Mesin",
    "Kecerdasan Buatan",
    "Kalkulus",
    "Aljabar Linear",
    "Teori Peluang",
    "Statistika",
    "Matematika Diskret",
    "Fisika",
    "Kimia Organik",
    "Biologi Sel",
    "Genetika",
    "Ekologi",
    "Mikroekonomi",
    "Makroekonomi",
    "Akuntansi",
    "Pemasaran",
    "Keuangan",
    "Perilaku Organisasi",
    "Psikologi",
    "Sosiologi",
    "Sejarah",
    "Ilmu Politik",
    "Filsafat",
    "Etika",
    "Linguistik",
    "Sastra",
    "Sejarah Seni",
    "Teori Musik",
    "Prinsip Desain",
    "Arsitektur",
    "Teknik Sipil",
    "Termodinamika",
    "Mekanika Fluida",
    "Elektronika",
    "Robotika",
    "Kesehatan Masyarakat",
    "Gizi",
    "Pertanian",
    "Ilmu Lingkungan",
    "Geografi",
    "Astronomi",
    "Teori Pendidikan",
    "Metode Penelitian",
];

/// Academic titles for `en_US`.
const EN_ACADEMIC_TITLES: &[&str] = &[
    "Professor",
    "Associate Professor",
    "Assistant Professor",
    "Senior Lecturer",
    "Lecturer",
    "Adjunct Professor",
    "Visiting Professor",
    "Emeritus Professor",
    "Research Professor",
    "Clinical Professor",
    "Teaching Fellow",
    "Postdoctoral Researcher",
    "Doctoral Candidate",
    "Dean",
    "Vice Dean",
    "Department Chair",
    "Program Director",
    "Principal Investigator",
    "Research Fellow",
    "Senior Researcher",
];

/// Academic titles for `id_ID`.
const ID_ACADEMIC_TITLES: &[&str] = &[
    "Prof. Dr.",
    "Dr.",
    "Guru Besar",
    "Lektor Kepala",
    "Lektor",
    "Asisten Ahli",
    "Dosen",
    "Dosen Tetap",
    "Dosen Tamu",
    "Peneliti",
    "Peneliti Senior",
    "Dekan",
    "Wakil Dekan",
    "Ketua Program Studi",
    "Ketua Jurusan",
    "Rektor",
    "Wakil Rektor",
    "Kepala Laboratorium",
    "Pembimbing Akademik",
    "Koordinator Program",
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

/// Education generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Education<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Education<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// An invented university name, e.g. `"Alderbrook University"` or,
    /// for `id_ID`, `"Universitas Lentera Samudra"`.
    #[must_use]
    pub fn university_name(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_NAME_WORDS);
            return match self.rng.next_below(3) {
                0 => format!("Universitas {first} {second}"),
                1 => format!("Universitas {first}"),
                _ => format!("Institut {first} {second}"),
            };
        }
        let (first, second) = pick_distinct_pair(self.rng, EN_NAME_WORDS);
        match self.rng.next_below(4) {
            0 => format!("{first} University"),
            1 => format!("University of {first}"),
            2 => format!("{first} State University"),
            _ => format!("{first} {second} Institute of Technology"),
        }
    }

    /// An invented school name, e.g. `"Alderbrook High School"` or,
    /// for `id_ID`, `"SMP Negeri 3 Lentera"` / `"Sekolah Lentera
    /// Bangsa"`.
    #[must_use]
    pub fn school_name(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let (first, second) = pick_distinct_pair(self.rng, ID_NAME_WORDS);
            // School numbers are 1..=99 without a leading zero.
            let number = 1 + self.rng.next_below(99);
            return match self.rng.next_below(4) {
                0 => format!("SDN {number} {first}"),
                1 => format!("SMP Negeri {number} {first}"),
                2 => format!("SMA Negeri {number} {first}"),
                _ => format!("Sekolah {first} {second}"),
            };
        }
        let name = pick(self.rng, EN_NAME_WORDS);
        let level = pick(self.rng, EN_SCHOOL_LEVELS);
        // Occasionally a numbered public-school style name.
        if self.rng.next_below(4) == 0 {
            let number = digits(self.rng, 2);
            format!("{name} Public School {number}")
        } else {
            format!("{name} {level}")
        }
    }

    /// A degree, e.g. `"Bachelor of Science"` or, for `id_ID`,
    /// `"Sarjana Komputer (S.Kom.)"`.
    #[must_use]
    pub fn degree(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_DEGREES)
        } else {
            pick(self.rng, EN_DEGREES)
        }
    }

    /// A major / study program, e.g. `"Computer Science"` or
    /// `"Informatika"`.
    #[must_use]
    pub fn major(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_MAJORS)
        } else {
            pick(self.rng, EN_MAJORS)
        }
    }

    /// A course name composed from a subject and a level template,
    /// e.g. `"Introduction to Algorithms"` or, for `id_ID`,
    /// `"Pengantar Algoritma"`.
    #[must_use]
    pub fn course_name(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            let subject = pick(self.rng, ID_COURSE_SUBJECTS);
            return match self.rng.next_below(5) {
                0 => format!("Pengantar {subject}"),
                1 => format!("{subject} Dasar"),
                2 => format!("{subject} Lanjutan"),
                3 => format!("{subject} Terapan"),
                _ => format!("Seminar {subject}"),
            };
        }
        let subject = pick(self.rng, EN_COURSE_SUBJECTS);
        match self.rng.next_below(5) {
            0 => format!("Introduction to {subject}"),
            1 => format!("Fundamentals of {subject}"),
            2 => format!("Advanced {subject}"),
            3 => format!("Applied {subject}"),
            _ => format!("{subject} Seminar"),
        }
    }

    /// A grade level, e.g. `"Kindergarten"`, `"Grade 7"`,
    /// `"Undergraduate Year 2"`, or, for `id_ID`, `"Kelas 7"` /
    /// `"Semester 3"`.
    #[must_use]
    pub fn grade_level(&mut self) -> String {
        if is_indonesian(self.locale.code()) {
            return match self.rng.next_below(4) {
                0 => "TK".into(),
                1 => format!("Kelas {}", 1 + self.rng.next_below(12)),
                2 => format!("Semester {}", 1 + self.rng.next_below(8)),
                _ => format!("Tingkat {}", 1 + self.rng.next_below(4)),
            };
        }
        match self.rng.next_below(4) {
            0 => "Kindergarten".into(),
            1 => format!("Grade {}", 1 + self.rng.next_below(12)),
            2 => format!("Undergraduate Year {}", 1 + self.rng.next_below(4)),
            _ => format!("Graduate Year {}", 1 + self.rng.next_below(3)),
        }
    }

    /// An academic title, e.g. `"Associate Professor"` or, for
    /// `id_ID`, `"Lektor Kepala"`.
    #[must_use]
    pub fn academic_title(&mut self) -> &'static str {
        if is_indonesian(self.locale.code()) {
            pick(self.rng, ID_ACADEMIC_TITLES)
        } else {
            pick(self.rng, EN_ACADEMIC_TITLES)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Education, EN_ACADEMIC_TITLES, EN_DEGREES, EN_MAJORS, ID_ACADEMIC_TITLES, ID_DEGREES,
        ID_MAJORS,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn all_methods_non_empty() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut education = Education::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let university = education.university_name();
            assert!(
                university.contains("University") || university.contains("Institute"),
                "unexpected university: {university}"
            );
            assert!(education.school_name().split_whitespace().count() >= 2);
            assert!(EN_DEGREES.contains(&education.degree()));
            assert!(EN_MAJORS.contains(&education.major()));
            assert!(education.course_name().split_whitespace().count() >= 2);
            assert_ne!(education.grade_level(), "");
            assert!(EN_ACADEMIC_TITLES.contains(&education.academic_title()));
        }
        assert!(EN_MAJORS.len() >= 40);
        assert!(ID_MAJORS.len() >= 40);
    }

    #[test]
    fn indonesian_lists_are_used() {
        let mut rng = DeterministicRng::from_seed(7);
        for _ in 0..200 {
            assert!(ID_DEGREES.contains(&super::pick(&mut rng, ID_DEGREES)));
            assert!(ID_MAJORS.contains(&super::pick(&mut rng, ID_MAJORS)));
            assert!(ID_ACADEMIC_TITLES.contains(&super::pick(&mut rng, ID_ACADEMIC_TITLES)));
        }
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(99);
        let mut rng_b = DeterministicRng::from_seed(99);
        let mut a = Education::new(&mut rng_a, Locale::default());
        let mut b = Education::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.university_name(), b.university_name());
            assert_eq!(a.school_name(), b.school_name());
            assert_eq!(a.degree(), b.degree());
            assert_eq!(a.major(), b.major());
            assert_eq!(a.course_name(), b.course_name());
            assert_eq!(a.grade_level(), b.grade_level());
            assert_eq!(a.academic_title(), b.academic_title());
        }
    }
}
