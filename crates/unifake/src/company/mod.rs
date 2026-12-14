//! Company and job generator: company names, suffixes, catch phrases,
//! buzzword phrases, industries, and job titles/departments/levels/areas.
//!
//! Locale handling: `en_US` produces English company names with suffixes
//! such as `Inc.`/`LLC`; `id_ID` produces Indonesian names prefixed with
//! the legal-form markers `PT`/`CV` (optionally closed by `Tbk`) and
//! Indonesian job vocabulary. Unknown locales fall back to the English
//! lists.
//!
//! Provenance: every word list in this file is a curated set of common
//! generic terms written for unifake, not copied from incumbent faker
//! libraries' lists. No real company or brand names are included; name
//! words are generic nouns and invented surname-style words, so a
//! generated name is a plausible-sounding fiction, not a reference to a
//! real business.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::{String, ToString};

/// Generic name words for `en_US` company names.
const EN_NAME_WORDS: &[&str] = &[
    "Summit",
    "Harbor",
    "Beacon",
    "Pinnacle",
    "Cascade",
    "Vertex",
    "Atlas",
    "Nova",
    "Ember",
    "Granite",
    "Willow",
    "Cedar",
    "Falcon",
    "Onyx",
    "Quartz",
    "Sierra",
    "Tundra",
    "Zephyr",
    "Aurora",
    "Borealis",
    "Cobalt",
    "Driftwood",
    "Everline",
    "Frostline",
    "Goldleaf",
    "Highland",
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
    "Alder",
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
    "Zinc",
    "Amberline",
    "Bluepine",
    "Copperfield",
    "Dawnlight",
];

/// Invented surname-style words for `en_US` company names.
const EN_SURNAMES: &[&str] = &[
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
    "Vernwood",
    "Wexford",
    "Yarborough",
    "Zennor",
    "Aldergrove",
    "Brackenfield",
    "Copperhill",
    "Dalesford",
    "Emberton",
    "Foxglove",
    "Greyhaven",
    "Hawthorne",
    "Ivybridge",
    "Juniperfield",
];

/// Trade words that follow a surname-style word, e.g. "Hartwell Logistics".
const EN_TRADE_WORDS: &[&str] = &[
    "Logistics",
    "Systems",
    "Technologies",
    "Solutions",
    "Industries",
    "Ventures",
    "Capital",
    "Labs",
    "Works",
    "Dynamics",
    "Networks",
    "Consulting",
    "Software",
    "Energy",
    "Foods",
    "Health",
    "Media",
    "Security",
    "Robotics",
    "Analytics",
    "Materials",
    "Design",
    "Digital",
    "Global",
    "Partners",
    "Associates",
    "Enterprises",
    "Holdings",
    "Group",
    "International",
];

/// Company suffixes for `en_US`.
const EN_SUFFIXES: &[&str] = &[
    "Inc.", "LLC", "Ltd.", "Corp.", "Company", "Group", "Holdings", "Partners", "PLC", "LLP",
];

/// Indonesian name words for `id_ID` company names.
const ID_NAME_WORDS: &[&str] = &[
    "Nusantara",
    "Sejahtera",
    "Berkah",
    "Mandiri",
    "Makmur",
    "Sentosa",
    "Abadi",
    "Jaya",
    "Prima",
    "Utama",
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
    "Mega",
    "Sinar",
    "Tunas",
    "Bakti",
    "Lestari",
    "Maju",
    "Bersama",
    "Cipta",
    "Daya",
    "Guna",
    "Hasil",
    "Indah",
    "Kencana",
    "Laras",
    "Mulia",
    "Nusa",
    "Putra",
    "Rukun",
    "Sari",
    "Terang",
    "Unggul",
    "Wahana",
    "Yasa",
    "Agung",
    "Buana",
    "Cakra",
    "Damai",
    "Elok",
    "Fajar",
    "Gemilang",
    "Harmoni",
    "Intan",
    "Jelita",
    "Kirana",
    "Lentera",
    "Mentari",
    "Nirmala",
    "Permata",
    "Rahayu",
    "Samudra",
    "Tirta",
    "Utami",
    "Wijaya",
    "Yudha",
    "Angkasa",
    "Bumi",
    "Cemerlang",
    "Dirgantara",
    "Eka",
    "Fortuna",
    "Giri",
    "Harapan",
    "Inti",
    "Jasa",
    "Lintas",
    "Mekar",
];

/// Legal-form markers for `id_ID` companies.
const ID_SUFFIXES: &[&str] = &["PT", "CV", "Tbk"];

/// Catch-phrase verbs for `en_US` (imperative form).
const EN_CATCH_VERBS: &[&str] = &[
    "Streamline",
    "Empower",
    "Transform",
    "Accelerate",
    "Simplify",
    "Elevate",
    "Unlock",
    "Reimagine",
    "Optimize",
    "Connect",
    "Automate",
    "Scale",
    "Deliver",
    "Drive",
    "Enable",
    "Harness",
    "Orchestrate",
    "Revolutionize",
    "Personalize",
    "Amplify",
    "Cultivate",
    "Ignite",
    "Modernize",
    "Pioneer",
    "Reinvent",
    "Strengthen",
    "Unleash",
    "Visualize",
];

/// Catch-phrase adjectives for `en_US`.
const EN_CATCH_ADJECTIVES: &[&str] = &[
    "seamless",
    "scalable",
    "intelligent",
    "intuitive",
    "robust",
    "agile",
    "dynamic",
    "trusted",
    "innovative",
    "efficient",
    "secure",
    "flexible",
    "integrated",
    "data-driven",
    "customer-focused",
    "cloud-native",
    "real-time",
    "sustainable",
    "personalized",
    "mission-critical",
    "adaptive",
    "connected",
    "effortless",
    "future-ready",
    "global",
    "human-centered",
    "insightful",
    "resilient",
    "smart",
    "transparent",
];

/// Catch-phrase nouns for `en_US` (plural).
const EN_CATCH_NOUNS: &[&str] = &[
    "workflows",
    "platforms",
    "solutions",
    "experiences",
    "ecosystems",
    "operations",
    "insights",
    "services",
    "networks",
    "journeys",
    "processes",
    "products",
    "teams",
    "outcomes",
    "infrastructure",
    "applications",
    "marketplaces",
    "communities",
    "partnerships",
    "possibilities",
];

/// Buzzword adjectives for `en_US` business-speak phrases.
const EN_BS_ADJECTIVES: &[&str] = &[
    "synergistic",
    "scalable",
    "holistic",
    "disruptive",
    "next-generation",
    "cloud-native",
    "data-driven",
    "customer-centric",
    "end-to-end",
    "mission-critical",
    "value-added",
    "best-in-class",
    "cutting-edge",
    "seamless",
    "agile",
    "robust",
    "innovative",
    "strategic",
    "integrated",
    "dynamic",
    "frictionless",
    "hyperlocal",
    "modular",
    "proactive",
    "turnkey",
    "vertical",
    "virtual",
    "world-class",
    "zero-touch",
    "cross-platform",
];

/// Buzzword nouns for `en_US` business-speak phrases (plural).
const EN_BS_NOUNS: &[&str] = &[
    "solutions",
    "platforms",
    "ecosystems",
    "paradigms",
    "synergies",
    "infrastructures",
    "methodologies",
    "frameworks",
    "architectures",
    "interfaces",
    "networks",
    "services",
    "products",
    "applications",
    "markets",
    "communities",
    "experiences",
    "workflows",
    "channels",
    "deliverables",
    "initiatives",
    "portals",
    "schemas",
    "supply-chains",
    "technologies",
];

/// Catch-phrase verbs for `id_ID`.
const ID_CATCH_VERBS: &[&str] = &[
    "Mewujudkan",
    "Menghadirkan",
    "Mempercepat",
    "Menyederhanakan",
    "Meningkatkan",
    "Membangun",
    "Menghubungkan",
    "Memberdayakan",
    "Mengoptimalkan",
    "Menciptakan",
    "Mengembangkan",
    "Melayani",
    "Mendorong",
    "Menginspirasi",
    "Menjembatani",
    "Menggerakkan",
    "Menerangi",
    "Menyatukan",
    "Menguatkan",
    "Membuka",
];

/// Catch-phrase nouns for `id_ID`.
const ID_CATCH_NOUNS: &[&str] = &[
    "solusi",
    "layanan",
    "platform",
    "pengalaman",
    "ekosistem",
    "proses",
    "produk",
    "jaringan",
    "inovasi",
    "teknologi",
    "kemitraan",
    "masa depan",
    "peluang",
    "komunitas",
    "bisnis",
    "pertumbuhan",
    "konektivitas",
    "transformasi",
];

/// Catch-phrase adjectives for `id_ID`.
const ID_CATCH_ADJECTIVES: &[&str] = &[
    "digital",
    "terpercaya",
    "inovatif",
    "efisien",
    "aman",
    "cerdas",
    "berkelanjutan",
    "terpadu",
    "modern",
    "unggul",
    "praktis",
    "andal",
    "adaptif",
    "inklusif",
    "profesional",
    "berkualitas",
    "terdepan",
    "ramah lingkungan",
];

/// Buzzword nouns for `id_ID` business-speak phrases (capitalized).
const ID_BS_NOUNS: &[&str] = &[
    "Solusi",
    "Ekosistem",
    "Platform",
    "Layanan",
    "Kemitraan",
    "Inovasi",
    "Teknologi",
    "Jaringan",
    "Transformasi",
    "Kolaborasi",
    "Infrastruktur",
    "Digitalisasi",
];

/// Industries for `en_US`.
const EN_INDUSTRIES: &[&str] = &[
    "Technology",
    "Healthcare",
    "Finance",
    "Manufacturing",
    "Retail",
    "Education",
    "Energy",
    "Transportation",
    "Agriculture",
    "Hospitality",
    "Media and Entertainment",
    "Real Estate",
    "Construction",
    "Telecommunications",
    "Pharmaceuticals",
    "Automotive",
    "Food and Beverage",
    "Logistics",
    "Legal Services",
    "Consulting",
    "Insurance",
    "Cybersecurity",
    "E-commerce",
    "Biotechnology",
    "Aerospace",
    "Mining",
    "Tourism",
    "Publishing",
    "Fisheries",
    "Forestry",
];

/// Industries for `id_ID`.
const ID_INDUSTRIES: &[&str] = &[
    "Teknologi Informasi",
    "Kesehatan",
    "Keuangan",
    "Manufaktur",
    "Ritel",
    "Pendidikan",
    "Energi",
    "Transportasi",
    "Pertanian",
    "Perhotelan",
    "Media dan Hiburan",
    "Properti",
    "Konstruksi",
    "Telekomunikasi",
    "Farmasi",
    "Otomotif",
    "Makanan dan Minuman",
    "Logistik",
    "Layanan Hukum",
    "Konsultasi",
    "Asuransi",
    "Keamanan Siber",
    "Perdagangan Elektronik",
    "Bioteknologi",
    "Dirgantara",
    "Pertambangan",
    "Pariwisata",
    "Penerbitan",
    "Perikanan",
    "Kehutanan",
];

/// Base job titles for `en_US`.
const EN_JOB_TITLES: &[&str] = &[
    "Software Engineer",
    "Data Analyst",
    "Data Scientist",
    "Product Manager",
    "Project Manager",
    "Marketing Specialist",
    "Sales Representative",
    "Account Executive",
    "Financial Analyst",
    "Accountant",
    "Human Resources Specialist",
    "Operations Manager",
    "Customer Support Specialist",
    "Quality Assurance Engineer",
    "Business Analyst",
    "Graphic Designer",
    "Content Writer",
    "Systems Administrator",
    "Network Engineer",
    "Security Analyst",
    "Supply Chain Coordinator",
    "Legal Counsel",
    "Research Scientist",
    "Office Manager",
    "Business Development Manager",
    "UX Designer",
    "DevOps Engineer",
    "Product Designer",
    "Technical Writer",
    "Recruiter",
    "Auditor",
    "Consultant",
    "Architect",
    "Database Administrator",
    "Machine Learning Engineer",
    "Site Reliability Engineer",
];

/// Base job titles for `id_ID`.
const ID_JOB_TITLES: &[&str] = &[
    "Insinyur Perangkat Lunak",
    "Analis Data",
    "Ilmuwan Data",
    "Manajer Produk",
    "Manajer Proyek",
    "Spesialis Pemasaran",
    "Perwakilan Penjualan",
    "Eksekutif Akun",
    "Analis Keuangan",
    "Akuntan",
    "Spesialis Sumber Daya Manusia",
    "Manajer Operasional",
    "Spesialis Layanan Pelanggan",
    "Insinyur Penjaminan Mutu",
    "Analis Bisnis",
    "Desainer Grafis",
    "Penulis Konten",
    "Administrator Sistem",
    "Insinyur Jaringan",
    "Analis Keamanan",
    "Koordinator Rantai Pasok",
    "Penasihat Hukum",
    "Peneliti",
    "Manajer Kantor",
    "Manajer Pengembangan Bisnis",
    "Desainer Pengalaman Pengguna",
    "Insinyur DevOps",
    "Desainer Produk",
    "Penulis Teknis",
    "Perekrut",
    "Auditor",
    "Konsultan",
    "Arsitek",
    "Administrator Basis Data",
    "Insinyur Pembelajaran Mesin",
    "Insinyur Keandalan Sistem",
];

/// Job departments for `en_US`.
const EN_DEPARTMENTS: &[&str] = &[
    "Engineering",
    "Marketing",
    "Sales",
    "Finance",
    "Human Resources",
    "Operations",
    "Customer Support",
    "Legal",
    "Research and Development",
    "Information Technology",
    "Design",
    "Product",
    "Quality Assurance",
    "Security",
    "Administration",
    "Procurement",
    "Logistics",
    "Business Development",
    "Communications",
    "Data",
];

/// Job departments for `id_ID`.
const ID_DEPARTMENTS: &[&str] = &[
    "Teknik",
    "Pemasaran",
    "Penjualan",
    "Keuangan",
    "Sumber Daya Manusia",
    "Operasional",
    "Layanan Pelanggan",
    "Hukum",
    "Riset dan Pengembangan",
    "Teknologi Informasi",
    "Desain",
    "Produk",
    "Penjaminan Mutu",
    "Keamanan",
    "Administrasi",
    "Pengadaan",
    "Logistik",
    "Pengembangan Bisnis",
    "Komunikasi",
    "Data",
];

/// Seniority levels for `en_US`.
const EN_LEVELS: &[&str] = &[
    "Intern",
    "Entry-Level",
    "Junior",
    "Associate",
    "Mid-Level",
    "Senior",
    "Staff",
    "Lead",
    "Principal",
    "Manager",
    "Senior Manager",
    "Director",
    "Vice President",
    "Executive",
];

/// Seniority levels for `id_ID`.
const ID_LEVELS: &[&str] = &[
    "Magang",
    "Staf",
    "Junior",
    "Senior",
    "Pemimpin Tim",
    "Supervisor",
    "Manajer",
    "Manajer Senior",
    "Kepala Divisi",
    "Direktur",
    "Wakil Presiden",
    "Eksekutif",
];

/// Level prefixes that read naturally before a base job title (`en_US`).
const EN_TITLE_LEVELS: &[&str] = &["Junior", "Senior", "Lead", "Principal", "Staff"];

/// Level prefixes that read naturally before a base job title (`id_ID`).
const ID_TITLE_LEVELS: &[&str] = &["Junior", "Senior"];

/// Job areas for `en_US`.
const EN_AREAS: &[&str] = &[
    "Software Engineering",
    "Data Science",
    "Product Management",
    "Marketing",
    "Sales",
    "Finance",
    "Human Resources",
    "Operations",
    "Customer Support",
    "Design",
    "Quality Assurance",
    "Security",
    "Legal",
    "Research",
    "Supply Chain",
    "Business Development",
    "Content",
    "Administration",
    "Infrastructure",
    "Analytics",
];

/// Job areas for `id_ID`.
const ID_AREAS: &[&str] = &[
    "Rekayasa Perangkat Lunak",
    "Ilmu Data",
    "Manajemen Produk",
    "Pemasaran",
    "Penjualan",
    "Keuangan",
    "Sumber Daya Manusia",
    "Operasional",
    "Layanan Pelanggan",
    "Desain",
    "Penjaminan Mutu",
    "Keamanan",
    "Hukum",
    "Riset",
    "Rantai Pasok",
    "Pengembangan Bisnis",
    "Konten",
    "Administrasi",
    "Infrastruktur",
    "Analitik",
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

/// Pick two distinct words from `words`.
fn pick_distinct_pair<'a>(rng: &mut DeterministicRng, words: &[&'a str]) -> (&'a str, &'a str) {
    let first = pick(rng, words);
    let mut second = pick(rng, words);
    while second == first {
        second = pick(rng, words);
    }
    (first, second)
}

/// Uppercase the first ASCII letter of `text`.
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut out = String::with_capacity(text.len());
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

/// Company suffix list for `code`.
fn suffixes_for(code: &str) -> &'static [&'static str] {
    if is_indonesian(code) {
        ID_SUFFIXES
    } else {
        EN_SUFFIXES
    }
}

/// Company name for locale `code`.
fn company_name_for(rng: &mut DeterministicRng, code: &str) -> String {
    if is_indonesian(code) {
        let (first, second) = pick_distinct_pair(rng, ID_NAME_WORDS);
        return match rng.next_below(3) {
            0 => format!("PT {first} {second}"),
            1 => format!("CV {first} {second}"),
            _ => format!("PT {first} {second} Tbk"),
        };
    }
    let suffix = pick(rng, EN_SUFFIXES);
    match rng.next_below(3) {
        0 => {
            let (first, second) = pick_distinct_pair(rng, EN_NAME_WORDS);
            format!("{first} {second} {suffix}")
        }
        1 => {
            let (first, second) = pick_distinct_pair(rng, EN_SURNAMES);
            format!("{first} & {second} {suffix}")
        }
        _ => {
            let surname = pick(rng, EN_SURNAMES);
            let trade = pick(rng, EN_TRADE_WORDS);
            format!("{surname} {trade} {suffix}")
        }
    }
}

/// Catch phrase for locale `code`.
fn catch_phrase_for(rng: &mut DeterministicRng, code: &str) -> String {
    if is_indonesian(code) {
        let verb = pick(rng, ID_CATCH_VERBS);
        let noun = pick(rng, ID_CATCH_NOUNS);
        let adjective = pick(rng, ID_CATCH_ADJECTIVES);
        format!("{verb} {noun} {adjective}")
    } else {
        let verb = pick(rng, EN_CATCH_VERBS);
        let adjective = pick(rng, EN_CATCH_ADJECTIVES);
        let noun = pick(rng, EN_CATCH_NOUNS);
        format!("{verb} {adjective} {noun}")
    }
}

/// Buzzword phrase for locale `code`.
fn bs_for(rng: &mut DeterministicRng, code: &str) -> String {
    if is_indonesian(code) {
        let noun = pick(rng, ID_BS_NOUNS);
        let (first, second) = pick_distinct_pair(rng, ID_CATCH_ADJECTIVES);
        format!("{noun} {first} {second}")
    } else {
        let (first, second) = pick_distinct_pair(rng, EN_BS_ADJECTIVES);
        let noun = pick(rng, EN_BS_NOUNS);
        let first = capitalize(first);
        format!("{first} {second} {noun}")
    }
}

/// Job title for locale `code`.
fn job_title_for(rng: &mut DeterministicRng, code: &str) -> String {
    let indonesian = is_indonesian(code);
    match rng.next_below(3) {
        0 => localized_pick(rng, code, EN_JOB_TITLES, ID_JOB_TITLES),
        1 => {
            let level = if indonesian {
                pick(rng, ID_TITLE_LEVELS)
            } else {
                pick(rng, EN_TITLE_LEVELS)
            };
            let title = localized_pick(rng, code, EN_JOB_TITLES, ID_JOB_TITLES);
            format!("{level} {title}")
        }
        _ => {
            if indonesian {
                let department = pick(rng, ID_DEPARTMENTS);
                format!("Kepala {department}")
            } else {
                let department = pick(rng, EN_DEPARTMENTS);
                format!("Head of {department}")
            }
        }
    }
}

/// Company and job generator. Obtain via [`crate::Faker`].
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Company<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Company<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Fictional company name, e.g. `"Summit Harbor Inc."`,
    /// `"Hartwell & Stonefield LLC"`, or for `id_ID`
    /// `"PT Nusantara Sejahtera"` / `"CV Berkah Mandiri"`.
    pub fn company_name(&mut self) -> String {
        company_name_for(self.rng, self.locale.code())
    }

    /// Company legal-form suffix for the locale: `Inc.`/`LLC`/`Ltd.`/...
    /// for `en_US`, `PT`/`CV`/`Tbk` for `id_ID`.
    pub fn company_suffix(&mut self) -> String {
        pick(self.rng, suffixes_for(self.locale.code())).to_string()
    }

    /// Marketing catch phrase, e.g. `"Streamline seamless workflows"`
    /// or, for `id_ID`, `"Mewujudkan solusi digital terpercaya"`.
    pub fn catch_phrase(&mut self) -> String {
        catch_phrase_for(self.rng, self.locale.code())
    }

    /// Buzzword business-speak phrase, e.g.
    /// `"Synergistic scalable solutions"`.
    pub fn bs(&mut self) -> String {
        bs_for(self.rng, self.locale.code())
    }

    /// Industry name, e.g. `"Technology"` or `"Teknologi Informasi"`.
    pub fn industry(&mut self) -> String {
        localized_pick(self.rng, self.locale.code(), EN_INDUSTRIES, ID_INDUSTRIES)
    }

    /// Job title, e.g. `"Senior Software Engineer"`, `"Head of Sales"`,
    /// or for `id_ID` `"Manajer Proyek"` / `"Kepala Keuangan"`.
    pub fn job_title(&mut self) -> String {
        job_title_for(self.rng, self.locale.code())
    }

    /// Job department, e.g. `"Engineering"` or `"Pemasaran"`.
    pub fn job_department(&mut self) -> String {
        localized_pick(self.rng, self.locale.code(), EN_DEPARTMENTS, ID_DEPARTMENTS)
    }

    /// Seniority level, e.g. `"Junior"`, `"Senior"`, `"Lead"`, or for
    /// `id_ID` `"Magang"` / `"Pemimpin Tim"`.
    pub fn job_level(&mut self) -> String {
        localized_pick(self.rng, self.locale.code(), EN_LEVELS, ID_LEVELS)
    }

    /// Job area, e.g. `"Data Science"` or `"Ilmu Data"`.
    pub fn job_area(&mut self) -> String {
        localized_pick(self.rng, self.locale.code(), EN_AREAS, ID_AREAS)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        bs_for, catch_phrase_for, company_name_for, job_title_for, localized_pick, suffixes_for,
        Company, EN_AREAS, EN_DEPARTMENTS, EN_INDUSTRIES, EN_LEVELS, EN_SUFFIXES, ID_AREAS,
        ID_DEPARTMENTS, ID_INDUSTRIES, ID_LEVELS, ID_SUFFIXES,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn all_methods_non_empty() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut company = Company::new(&mut rng, Locale::default());
        for _ in 0..100 {
            assert_ne!(company.company_name(), "");
            assert_ne!(company.company_suffix(), "");
            assert_ne!(company.catch_phrase(), "");
            assert_ne!(company.bs(), "");
            assert_ne!(company.industry(), "");
            assert_ne!(company.job_title(), "");
            assert_ne!(company.job_department(), "");
            assert_ne!(company.job_level(), "");
            assert_ne!(company.job_area(), "");
        }
    }

    #[test]
    fn suffixes_match_locale_sets() {
        let mut rng = DeterministicRng::from_seed(7);
        for _ in 0..200 {
            let en = super::pick(&mut rng, suffixes_for("en_US"));
            assert!(EN_SUFFIXES.contains(&en), "unexpected en suffix {en}");
            let id = super::pick(&mut rng, suffixes_for("id_ID"));
            assert!(ID_SUFFIXES.contains(&id), "unexpected id suffix {id}");
        }
        assert_eq!(suffixes_for("id_ID"), ["PT", "CV", "Tbk"].as_slice());
    }

    #[test]
    fn indonesian_company_names_use_legal_forms() {
        let mut rng = DeterministicRng::from_seed(11);
        for _ in 0..200 {
            let name = company_name_for(&mut rng, "id_ID");
            assert!(
                name.starts_with("PT ") || name.starts_with("CV "),
                "unexpected id company name {name}"
            );
            if name.ends_with(" Tbk") {
                assert!(name.starts_with("PT "), "Tbk without PT: {name}");
            }
            // Legal form plus at least two name words.
            assert!(name.split_whitespace().count() >= 3, "{name}");
        }
    }

    #[test]
    fn english_company_names_end_with_suffix() {
        let mut rng = DeterministicRng::from_seed(13);
        for _ in 0..200 {
            let name = company_name_for(&mut rng, "en_US");
            assert!(
                EN_SUFFIXES.iter().any(|suffix| name.ends_with(suffix)),
                "name without known suffix: {name}"
            );
        }
    }

    #[test]
    fn localized_phrases_and_lists() {
        let mut rng = DeterministicRng::from_seed(17);
        for code in ["en_US", "id_ID"] {
            for _ in 0..100 {
                assert!(catch_phrase_for(&mut rng, code).split_whitespace().count() >= 3);
                assert!(bs_for(&mut rng, code).split_whitespace().count() >= 3);
                assert_ne!(job_title_for(&mut rng, code), "");
            }
        }
        for _ in 0..100 {
            assert!(ID_INDUSTRIES.contains(
                &localized_pick(&mut rng, "id_ID", EN_INDUSTRIES, ID_INDUSTRIES).as_str()
            ));
            assert!(ID_DEPARTMENTS.contains(
                &localized_pick(&mut rng, "id_ID", EN_DEPARTMENTS, ID_DEPARTMENTS).as_str()
            ));
            assert!(ID_LEVELS
                .contains(&localized_pick(&mut rng, "id_ID", EN_LEVELS, ID_LEVELS).as_str()));
            assert!(
                ID_AREAS.contains(&localized_pick(&mut rng, "id_ID", EN_AREAS, ID_AREAS).as_str())
            );
        }
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(99);
        let mut rng_b = DeterministicRng::from_seed(99);
        let mut a = Company::new(&mut rng_a, Locale::default());
        let mut b = Company::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.company_name(), b.company_name());
            assert_eq!(a.catch_phrase(), b.catch_phrase());
            assert_eq!(a.job_title(), b.job_title());
        }
    }
}
