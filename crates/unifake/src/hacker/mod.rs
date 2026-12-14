//! Hacker-flavoured tech buzzwords, in the classic faker tradition.
//!
//! Phrases are composed from benign computing vocabulary (compiling,
//! caching, synchronizing, ...) and generic acronyms with their
//! expansions. Nothing here describes real exploits or attacks.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;
use core::fmt;

/// Tech acronyms with their expansions.
const ABBREVIATIONS: &[(&str, &str)] = &[
    ("API", "Application Programming Interface"),
    ("CPU", "Central Processing Unit"),
    ("GPU", "Graphics Processing Unit"),
    ("RAM", "Random Access Memory"),
    ("ROM", "Read-Only Memory"),
    ("SSD", "Solid State Drive"),
    ("HDD", "Hard Disk Drive"),
    ("USB", "Universal Serial Bus"),
    ("HTTP", "HyperText Transfer Protocol"),
    ("HTTPS", "HyperText Transfer Protocol Secure"),
    ("TCP", "Transmission Control Protocol"),
    ("IP", "Internet Protocol"),
    ("DNS", "Domain Name System"),
    ("URL", "Uniform Resource Locator"),
    ("SQL", "Structured Query Language"),
    ("JSON", "JavaScript Object Notation"),
    ("XML", "Extensible Markup Language"),
    ("HTML", "HyperText Markup Language"),
    ("CSS", "Cascading Style Sheets"),
    ("SDK", "Software Development Kit"),
    ("CLI", "Command Line Interface"),
    ("GUI", "Graphical User Interface"),
    ("OS", "Operating System"),
    ("VM", "Virtual Machine"),
    ("LAN", "Local Area Network"),
    ("WAN", "Wide Area Network"),
    ("VPN", "Virtual Private Network"),
    ("SSH", "Secure Shell"),
    ("FTP", "File Transfer Protocol"),
    ("SMTP", "Simple Mail Transfer Protocol"),
    ("TLS", "Transport Layer Security"),
    ("AI", "Artificial Intelligence"),
    ("ML", "Machine Learning"),
    ("BIOS", "Basic Input/Output System"),
    ("UEFI", "Unified Extensible Firmware Interface"),
    ("RAID", "Redundant Array of Independent Disks"),
    ("NAT", "Network Address Translation"),
    ("DHCP", "Dynamic Host Configuration Protocol"),
    ("MAC", "Media Access Control"),
    ("HDMI", "High-Definition Multimedia Interface"),
];

/// Tech nouns.
const NOUNS: &[&str] = &[
    "algorithm",
    "bandwidth",
    "cache",
    "circuit",
    "cluster",
    "compiler",
    "container",
    "database",
    "driver",
    "firewall",
    "firmware",
    "gateway",
    "interface",
    "kernel",
    "latency",
    "mainframe",
    "matrix",
    "microchip",
    "network",
    "node",
    "packet",
    "pipeline",
    "pixel",
    "processor",
    "protocol",
    "router",
    "sensor",
    "server",
    "socket",
    "storage",
    "switch",
    "terminal",
    "thread",
    "transistor",
    "vector",
    "voltage",
    "waveguide",
    "workstation",
    "motherboard",
    "capacitor",
];

/// Tech verbs in base form.
const VERBS: &[&str] = &[
    "automate",
    "benchmark",
    "bootstrap",
    "cache",
    "calibrate",
    "compile",
    "compress",
    "configure",
    "containerize",
    "debug",
    "decrypt",
    "deploy",
    "encrypt",
    "index",
    "integrate",
    "migrate",
    "monitor",
    "optimize",
    "orchestrate",
    "parse",
    "patch",
    "profile",
    "provision",
    "query",
    "refactor",
    "render",
    "replicate",
    "route",
    "scale",
    "serialize",
    "shard",
    "stream",
    "synchronize",
    "throttle",
    "tokenize",
    "upgrade",
    "validate",
    "virtualize",
];

/// Tech adjectives.
const ADJECTIVES: &[&str] = &[
    "adaptive",
    "asynchronous",
    "autonomous",
    "biometric",
    "cross-platform",
    "declarative",
    "digital",
    "distributed",
    "encrypted",
    "ephemeral",
    "fault-tolerant",
    "generative",
    "high-speed",
    "holographic",
    "immutable",
    "low-latency",
    "magnetic",
    "modular",
    "neural",
    "open-source",
    "optical",
    "parallel",
    "photonic",
    "polymorphic",
    "predictive",
    "quantum",
    "reactive",
    "real-time",
    "recursive",
    "redundant",
    "scalable",
    "semantic",
    "stateless",
    "synchronous",
    "ultrasonic",
    "virtual",
    "wireless",
];

/// Tech verbs in `-ing` form.
const ING_VERBS: &[&str] = &[
    "automating",
    "benchmarking",
    "bootstrapping",
    "caching",
    "calibrating",
    "compiling",
    "compressing",
    "configuring",
    "containerizing",
    "debugging",
    "decrypting",
    "deploying",
    "encrypting",
    "indexing",
    "integrating",
    "migrating",
    "monitoring",
    "optimizing",
    "orchestrating",
    "parsing",
    "patching",
    "profiling",
    "provisioning",
    "querying",
    "refactoring",
    "rendering",
    "replicating",
    "routing",
    "scaling",
    "serializing",
    "sharding",
    "streaming",
    "synchronizing",
    "throttling",
    "tokenizing",
    "upgrading",
    "validating",
    "virtualizing",
];

/// A tech acronym together with its expansion, such as
/// `API` / `Application Programming Interface`. The pair is always
/// coherent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Abbreviation {
    /// The acronym, such as `"API"`.
    pub acronym: &'static str,
    /// What the acronym stands for.
    pub expansion: &'static str,
}

impl fmt::Display for Abbreviation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.acronym, self.expansion)
    }
}

/// Hacker generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
pub struct Hacker<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Hacker<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A composed buzzword phrase such as `We need to compile the
    /// virtual API interface!`. For `id_ID`, Indonesian phrasing
    /// appears often.
    #[must_use]
    pub fn phrase(&mut self) -> String {
        if self.locale.code() == "id_ID" && self.rng.next_below(2) == 0 {
            let verb = self.verb();
            let noun = self.noun();
            let adjective = self.adjective();
            return format!("Kita perlu {verb} {noun} {adjective} itu!");
        }
        match self.rng.next_below(4) {
            0 => {
                let verb = self.verb();
                let adjective = self.adjective();
                let acronym = self.abbreviation().acronym;
                let noun = self.noun();
                format!("We need to {verb} the {adjective} {acronym} {noun}!")
            }
            1 => {
                let action = self.verb();
                let target = self.noun();
                let follow_up = self.verb();
                let adjective = self.adjective();
                let destination = self.noun();
                format!(
                    "Try to {action} the {target}, maybe it will \
                     {follow_up} the {adjective} {destination}!"
                )
            }
            2 => {
                let action = self.verb();
                let target = self.noun();
                let acronym = self.abbreviation().acronym;
                let destination = self.noun();
                let adjective = self.adjective();
                let gateway = self.noun();
                format!(
                    "If we {action} the {target}, we can get to the \
                     {acronym} {destination} through the {adjective} \
                     {gateway}!"
                )
            }
            _ => {
                let action = self.verb();
                let target = self.noun();
                let ingverb = self.ingverb();
                let adjective = self.adjective();
                let acronym = self.abbreviation().acronym;
                let destination = self.noun();
                format!(
                    "You can't {action} the {target} without {ingverb} \
                     the {adjective} {acronym} {destination}!"
                )
            }
        }
    }

    /// A tech acronym with its expansion, such as `API` /
    /// `Application Programming Interface`.
    #[must_use]
    pub fn abbreviation(&mut self) -> Abbreviation {
        let (acronym, expansion) = ABBREVIATIONS[self.rng.next_index(ABBREVIATIONS.len())];
        Abbreviation { acronym, expansion }
    }

    /// A tech noun such as `interface` or `mainframe`.
    #[must_use]
    pub fn noun(&mut self) -> &'static str {
        pick(self.rng, NOUNS)
    }

    /// A tech verb in base form, such as `compile` or `deploy`.
    #[must_use]
    pub fn verb(&mut self) -> &'static str {
        pick(self.rng, VERBS)
    }

    /// A tech adjective such as `virtual` or `open-source`.
    #[must_use]
    pub fn adjective(&mut self) -> &'static str {
        pick(self.rng, ADJECTIVES)
    }

    /// A tech verb in `-ing` form, such as `compiling`.
    #[must_use]
    pub fn ingverb(&mut self) -> &'static str {
        pick(self.rng, ING_VERBS)
    }
}

#[cfg(test)]
mod tests {
    use super::{Hacker, ABBREVIATIONS, ADJECTIVES, ING_VERBS, NOUNS, VERBS};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;
    use alloc::format;

    #[test]
    fn picks_come_from_curated_lists() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut hacker = Hacker::new(&mut rng, Locale::default());
        for _ in 0..500 {
            assert!(NOUNS.contains(&hacker.noun()));
            assert!(VERBS.contains(&hacker.verb()));
            assert!(ADJECTIVES.contains(&hacker.adjective()));
            let ingverb = hacker.ingverb();
            assert!(ING_VERBS.contains(&ingverb));
            assert!(ingverb.ends_with("ing"), "bad ingverb: {ingverb}");
        }
        assert_eq!(NOUNS.len(), 40);
        assert_eq!(VERBS.len(), 38);
        assert_eq!(ADJECTIVES.len(), 37);
        assert_eq!(ING_VERBS.len(), 38);
    }

    #[test]
    fn abbreviations_are_coherent() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut hacker = Hacker::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let abbreviation = hacker.abbreviation();
            assert!(
                ABBREVIATIONS.contains(&(abbreviation.acronym, abbreviation.expansion)),
                "incoherent pair: {abbreviation}"
            );
            assert!(
                abbreviation.acronym.chars().all(|c| c.is_ascii_uppercase()),
                "bad acronym: {}",
                abbreviation.acronym
            );
            assert_eq!(
                format!("{abbreviation}"),
                format!("{} ({})", abbreviation.acronym, abbreviation.expansion)
            );
        }
        assert_eq!(ABBREVIATIONS.len(), 40);
    }

    #[test]
    fn phrase_shape() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut hacker = Hacker::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let phrase = hacker.phrase();
            assert!(phrase.ends_with('!'), "bad phrase: {phrase}");
            assert!(phrase.contains(' '), "bad phrase: {phrase}");
            assert!(
                phrase.chars().next().is_some_and(char::is_uppercase),
                "phrase not capitalized: {phrase}"
            );
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Hacker::new(&mut rng_a, Locale::default());
        let mut b = Hacker::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.phrase(), b.phrase());
            assert_eq!(a.abbreviation(), b.abbreviation());
            assert_eq!(a.noun(), b.noun());
            assert_eq!(a.verb(), b.verb());
            assert_eq!(a.adjective(), b.adjective());
            assert_eq!(a.ingverb(), b.ingverb());
        }
    }
}
