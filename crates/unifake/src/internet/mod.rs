//! Internet data: usernames, emails, domains, URLs, IP/MAC addresses.
//!
//! Sensitive defaults are reserved/test values: emails always use the
//! RFC 2606 example domains, IPv4 addresses come from the RFC 5737
//! documentation ranges, and IPv6 addresses use the RFC 3849
//! documentation prefix. Generated data can therefore never collide
//! with a real mailbox or host address.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, lower_letters, pattern, pick, slugify};
use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

/// Adjectives used to build usernames and domain labels.
const ADJECTIVES: &[&str] = &[
    "amber", "bold", "brave", "bright", "calm", "clever", "cosmic", "crimson", "curious", "daring",
    "eager", "electric", "fancy", "gentle", "golden", "happy", "hidden", "honest", "jolly", "kind",
    "lively", "lucky", "mellow", "mighty", "noble", "playful", "proud", "quick", "quiet", "rapid",
    "royal", "rustic", "silent", "silver", "smart", "solar", "steady", "sunny", "swift", "tidy",
    "velvet", "vivid", "witty", "zesty",
];

/// Nouns used to build usernames and domain labels.
const NOUNS: &[&str] = &[
    "anchor", "arrow", "atlas", "badger", "beacon", "birch", "breeze", "cactus", "canyon", "cedar",
    "comet", "compass", "coral", "coyote", "crane", "delta", "desert", "ember", "falcon", "fern",
    "fjord", "flame", "forest", "garnet", "glacier", "harbor", "hazel", "heron", "island",
    "juniper", "lagoon", "lantern", "larch", "lynx", "maple", "meadow", "meteor", "mosaic",
    "oasis", "ocean", "onyx", "otter", "panda", "pebble", "pine", "quartz", "raven", "reef",
    "ridge", "river", "sierra", "sparrow", "summit", "tiger", "tundra", "valley", "willow",
    "zephyr",
];

/// Indonesian-flavoured words for `id_ID` usernames and domains.
const ID_WORDS: &[&str] = &[
    "angin", "api", "bintang", "bulan", "bunga", "cahaya", "danau", "daun", "embun", "gunung",
    "hujan", "indah", "karya", "laut", "matahari", "melati", "ombak", "pagi", "pelangi", "pulau",
    "rimba", "sawah", "senja", "sungai", "surya", "tanah", "tunas", "wangi",
];

/// RFC 2606 reserved example domains; the only email domains generated.
const EXAMPLE_DOMAINS: &[&str] = &["example.com", "example.org", "example.net"];

/// Top-level domains for the default (`en_US`) locale.
const TLDS: &[&str] = &[
    "com", "org", "net", "io", "dev", "co", "app", "info", "me", "site",
];

/// Top-level domains for `id_ID`; Indonesian suffixes appear often.
const ID_TLDS: &[&str] = &[
    "co.id", "id", "co.id", "id", "com", "org", "net", "web.id", "my.id", "io",
];

/// URL path segments.
const PATH_WORDS: &[&str] = &[
    "about",
    "account",
    "archive",
    "article",
    "blog",
    "catalog",
    "community",
    "dashboard",
    "docs",
    "events",
    "explore",
    "features",
    "gallery",
    "guides",
    "home",
    "news",
    "overview",
    "pricing",
    "products",
    "profile",
    "search",
    "settings",
    "stories",
    "support",
    "topics",
    "tutorials",
    "updates",
    "welcome",
];

/// Password symbol charset (no quotes or backslash, shell/JSON friendly).
const PASSWORD_SYMBOLS: &[u8] = b"!@#$%^&*_-+=?";

/// User-agent templates; `#` is filled with a random digit.
const USER_AGENTS: &[&str] = &[
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) \
     Chrome/###.0.####.## Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) \
     Chrome/###.0.####.## Safari/537.36",
    "Mozilla/5.0 (X11; Linux x86_64; rv:###.0) Gecko/20100101 Firefox/###.0",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:###.0) Gecko/20100101 Firefox/###.0",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) \
     Version/##.# Safari/605.1.15",
    "Mozilla/5.0 (iPhone; CPU iPhone OS ##_# like Mac OS X) AppleWebKit/605.1.15 \
     (KHTML, like Gecko) Version/##.# Mobile/15E148 Safari/604.1",
    "Mozilla/5.0 (Linux; Android ##; Pixel #) AppleWebKit/537.36 (KHTML, like Gecko) \
     Chrome/###.0.####.## Mobile Safari/537.36",
    "Mozilla/5.0 (compatible; ExampleBot/#.#; +https://example.com/bot)",
    "curl/#.##.#",
    "PostmanRuntime/#.##.#",
];

/// Common HTTP methods.
const HTTP_METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

/// Common HTTP status codes.
const HTTP_STATUS_CODES: &[u16] = &[
    200, 201, 202, 204, 301, 302, 304, 307, 308, 400, 401, 403, 404, 405, 409, 410, 418, 422, 429,
    500, 501, 502, 503, 504,
];

/// Small curated set of common emoji.
const EMOJI: &[&str] = &[
    "😀", "😁", "😂", "🤣", "😊", "😍", "😎", "🤔", "😴", "🥳", "😇", "🙂", "😉", "😌", "🤩", "😺",
    "👍", "👏", "🙏", "💪", "🔥", "✨", "🎉", "🚀", "🌟", "❤️", "💡", "📚", "☕", "🍕", "🎵", "⚽",
    "🌈", "🐱", "🐶", "🦊", "🌸", "🍀",
];

/// Internet generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
pub struct Internet<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Internet<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A username in word+word style, sometimes with digits, e.g.
    /// `swift.tiger42`, `calm_river`, or `goldenfalcon7`.
    /// `id_ID` mixes in Indonesian words. Lowercase ASCII only.
    #[must_use]
    pub fn username(&mut self) -> String {
        let first = if self.locale.code() == "id_ID" && self.rng.next_below(2) == 0 {
            pick(self.rng, ID_WORDS)
        } else {
            pick(self.rng, ADJECTIVES)
        };
        let second = if self.locale.code() == "id_ID" && self.rng.next_below(2) == 0 {
            pick(self.rng, ID_WORDS)
        } else {
            pick(self.rng, NOUNS)
        };
        let separator = match self.rng.next_below(4) {
            0 => ".",
            1 => "_",
            _ => "",
        };
        let mut name = format!("{first}{separator}{second}");
        // About half of usernames carry a numeric suffix.
        if self.rng.next_below(2) == 0 {
            let count = 1 + usize::try_from(self.rng.next_below(3)).unwrap_or(0);
            name.push_str(&digits(self.rng, count));
        }
        slugify(&name.replace('.', "-")).replace('-', separator)
    }

    /// An email address that is always on a reserved example domain
    /// (`example.com`, `example.org`, or `example.net`), so it can
    /// never reach a real mailbox.
    #[must_use]
    pub fn email(&mut self) -> String {
        let user = self.username();
        let domain = pick(self.rng, EXAMPLE_DOMAINS);
        format!("{user}@{domain}")
    }

    /// A safe email address; identical guarantees to [`Internet::email`]
    /// (reserved example domains only). Provided for faker API parity.
    #[must_use]
    pub fn safe_email(&mut self) -> String {
        self.email()
    }

    /// A domain name such as `swift-tiger.com`. For `id_ID` the suffix
    /// is often `.co.id` or `.id`.
    #[must_use]
    pub fn domain_name(&mut self) -> String {
        let label = if self.rng.next_below(3) == 0 {
            // Single-word label, sometimes with a short letter tail.
            let word = pick(self.rng, NOUNS);
            if self.rng.next_below(2) == 0 {
                format!("{word}{}", lower_letters(self.rng, 2))
            } else {
                String::from(word)
            }
        } else {
            let first = if self.locale.code() == "id_ID" && self.rng.next_below(2) == 0 {
                pick(self.rng, ID_WORDS)
            } else {
                pick(self.rng, ADJECTIVES)
            };
            let second = pick(self.rng, NOUNS);
            if self.rng.next_below(2) == 0 {
                format!("{first}-{second}")
            } else {
                format!("{first}{second}")
            }
        };
        let tld = if self.locale.code() == "id_ID" {
            pick(self.rng, ID_TLDS)
        } else {
            pick(self.rng, TLDS)
        };
        format!("{label}.{tld}")
    }

    /// An `https://` URL with a generated domain and a one- or
    /// two-segment path, e.g. `https://swift-tiger.com/blog/updates`.
    #[must_use]
    pub fn url(&mut self) -> String {
        let domain = self.domain_name();
        let first = pick(self.rng, PATH_WORDS);
        if self.rng.next_below(2) == 0 {
            format!("https://{domain}/{first}")
        } else {
            let second = pick(self.rng, PATH_WORDS);
            format!("https://{domain}/{first}/{second}")
        }
    }

    /// An IPv4 address from an RFC 5737 documentation range
    /// (`192.0.2.x`, `198.51.100.x`, or `203.0.113.x`).
    #[must_use]
    pub fn ipv4(&mut self) -> String {
        let prefix = match self.rng.next_below(3) {
            0 => "192.0.2",
            1 => "198.51.100",
            _ => "203.0.113",
        };
        let host = 1 + self.rng.next_below(254);
        format!("{prefix}.{host}")
    }

    /// An IPv6 address under the RFC 3849 documentation prefix
    /// `2001:db8::/32`, e.g. `2001:db8:1a2b:3c4d:5e6f:7081:92a3:b4c5`.
    #[must_use]
    pub fn ipv6(&mut self) -> String {
        let mut out = String::from("2001:db8");
        for _ in 0..6 {
            let group = u16::try_from(self.rng.next_below(0x1_0000)).unwrap_or(0);
            let _ = write!(out, ":{group:x}");
        }
        out
    }

    /// A MAC address such as `02:1a:2b:3c:4d:5e`. The first octet is
    /// locally administered and unicast, so it cannot clash with a
    /// factory-assigned address.
    #[must_use]
    pub fn mac_address(&mut self) -> String {
        let mut bytes = [0_u8; 6];
        for byte in &mut bytes {
            *byte = u8::try_from(self.rng.next_below(256)).unwrap_or(0);
        }
        bytes[0] = (bytes[0] & 0xfc) | 0x02;
        format!(
            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5]
        )
    }

    /// A non-privileged TCP/UDP port in `1024..=65535`.
    #[must_use]
    pub fn port(&mut self) -> u16 {
        let value = 1024 + self.rng.next_below(65_535 - 1024 + 1);
        u16::try_from(value).unwrap_or(1024)
    }

    /// A password of exactly `length` characters mixing lowercase,
    /// uppercase, digits, and symbols. For `length >= 4` at least one
    /// character of each class is guaranteed. Not cryptographic; for
    /// test fixtures only. `length == 0` returns an empty string.
    #[must_use]
    pub fn password(&mut self, length: usize) -> String {
        if length == 0 {
            return String::new();
        }
        let mut chars: alloc::vec::Vec<char> = alloc::vec::Vec::with_capacity(length);
        if length >= 4 {
            chars.push(self.password_char(0));
            chars.push(self.password_char(1));
            chars.push(self.password_char(2));
            chars.push(self.password_char(3));
        }
        while chars.len() < length {
            let class = usize::try_from(self.rng.next_below(4)).unwrap_or(0);
            chars.push(self.password_char(class));
        }
        // Fisher-Yates shuffle so guaranteed classes are not positional.
        for i in (1..chars.len()).rev() {
            let j = self.rng.next_index(i + 1);
            chars.swap(i, j);
        }
        chars.into_iter().collect()
    }

    /// One password character from class 0=lower, 1=upper, 2=digit,
    /// 3=symbol.
    fn password_char(&mut self, class: usize) -> char {
        match class {
            0 => char::from(b'a' + u8::try_from(self.rng.next_below(26)).unwrap_or(0)),
            1 => char::from(b'A' + u8::try_from(self.rng.next_below(26)).unwrap_or(0)),
            2 => char::from(b'0' + u8::try_from(self.rng.next_below(10)).unwrap_or(0)),
            _ => {
                let index = self.rng.next_index(PASSWORD_SYMBOLS.len());
                char::from(PASSWORD_SYMBOLS[index])
            }
        }
    }

    /// A browser/tool user-agent string from curated templates, with
    /// randomized version numbers.
    #[must_use]
    pub fn user_agent(&mut self) -> String {
        let template = pick(self.rng, USER_AGENTS);
        pattern(self.rng, template)
    }

    /// A common HTTP method: `GET`, `POST`, `PUT`, `PATCH`, `DELETE`,
    /// `HEAD`, or `OPTIONS`.
    #[must_use]
    pub fn http_method(&mut self) -> &'static str {
        pick(self.rng, HTTP_METHODS)
    }

    /// A common HTTP status code (2xx/3xx/4xx/5xx mix).
    #[must_use]
    pub fn http_status_code(&mut self) -> u16 {
        HTTP_STATUS_CODES[self.rng.next_index(HTTP_STATUS_CODES.len())]
    }

    /// A common emoji character from a small curated list.
    #[must_use]
    pub fn emoji(&mut self) -> &'static str {
        pick(self.rng, EMOJI)
    }
}

#[cfg(test)]
mod tests {
    use super::Internet;
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn email_always_uses_example_domain() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut internet = Internet::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let email = internet.email();
            assert!(
                email.ends_with("@example.com")
                    || email.ends_with("@example.org")
                    || email.ends_with("@example.net"),
                "unexpected email domain: {email}"
            );
            let safe = internet.safe_email();
            assert!(safe.contains("@example."), "unexpected safe email: {safe}");
        }
    }

    #[test]
    fn ipv4_uses_documentation_ranges() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut internet = Internet::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let ip = internet.ipv4();
            assert!(
                ip.starts_with("192.0.2.")
                    || ip.starts_with("198.51.100.")
                    || ip.starts_with("203.0.113."),
                "unexpected ipv4: {ip}"
            );
            let host: u32 = ip.rsplit('.').next().unwrap().parse().unwrap();
            assert!((1..=254).contains(&host));
        }
    }

    #[test]
    fn ipv6_uses_documentation_prefix() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut internet = Internet::new(&mut rng, Locale::default());
        for _ in 0..100 {
            let ip = internet.ipv6();
            assert!(ip.starts_with("2001:db8:"), "unexpected ipv6: {ip}");
            assert_eq!(ip.split(':').count(), 8);
        }
    }

    #[test]
    fn mac_address_format() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut internet = Internet::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let mac = internet.mac_address();
            assert_eq!(mac.len(), 17, "bad mac length: {mac}");
            for (i, part) in mac.split(':').enumerate() {
                assert_eq!(part.len(), 2);
                let byte = u8::from_str_radix(part, 16).unwrap();
                if i == 0 {
                    // Locally administered, unicast.
                    assert_eq!(byte & 0x03, 0x02, "bad first octet: {mac}");
                }
            }
        }
    }

    #[test]
    fn username_and_url_shapes() {
        let mut rng = DeterministicRng::from_seed(3);
        let mut internet = Internet::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let name = internet.username();
            assert_ne!(name, "");
            assert!(
                name.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_'),
                "bad username: {name}"
            );
            let url = internet.url();
            assert!(url.starts_with("https://"), "bad url: {url}");
            assert!(url.matches('/').count() >= 3, "bad url path: {url}");
        }
    }

    #[test]
    fn password_length_and_classes() {
        let mut rng = DeterministicRng::from_seed(11);
        let mut internet = Internet::new(&mut rng, Locale::default());
        assert_eq!(internet.password(0), "");
        for _ in 0..100 {
            let pw = internet.password(16);
            assert_eq!(pw.chars().count(), 16);
            assert!(pw.chars().any(|c| c.is_ascii_lowercase()));
            assert!(pw.chars().any(|c| c.is_ascii_uppercase()));
            assert!(pw.chars().any(|c| c.is_ascii_digit()));
            assert!(pw.chars().any(|c| !c.is_ascii_alphanumeric()));
        }
    }

    #[test]
    fn port_method_status_and_emoji() {
        let mut rng = DeterministicRng::from_seed(5);
        let mut internet = Internet::new(&mut rng, Locale::default());
        for _ in 0..200 {
            assert!((1024..=65535).contains(&internet.port()));
            assert_ne!(internet.http_method(), "");
            assert!((100..=599).contains(&internet.http_status_code()));
            assert_ne!(internet.emoji(), "");
            assert_ne!(internet.user_agent(), "");
            assert!(internet.domain_name().contains('.'));
        }
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Internet::new(&mut rng_a, Locale::default());
        let mut b = Internet::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.email(), b.email());
            assert_eq!(a.ipv4(), b.ipv4());
            assert_eq!(a.username(), b.username());
        }
    }
}
