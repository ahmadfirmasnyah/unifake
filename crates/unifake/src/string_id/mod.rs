//! String identifiers and tokens: UUIDs, ULIDs, nano-ids, tokens,
//! slugs, patterns, and a small regex-like generator.
//!
//! All values derive from the deterministic RNG; none of them are
//! cryptographic or suitable as real secrets.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{pattern as fill_pattern, pick, slugify};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

/// Crockford base32 alphabet used by ULIDs (no `I`, `L`, `O`, `U`).
const CROCKFORD: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// URL-safe alphabet for nano-ids (64 symbols).
const NANOID_ALPHABET: &[u8] = b"_-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Alphanumeric alphabet for generic tokens (62 symbols).
const TOKEN_ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Standard base64 alphabet.
const BASE64_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Words used to build slugs.
const SLUG_WORDS: &[&str] = &[
    "amber", "anchor", "atlas", "beacon", "breeze", "canyon", "cedar", "comet", "coral", "delta",
    "ember", "falcon", "forest", "glacier", "harbor", "island", "juniper", "lagoon", "lantern",
    "maple", "meadow", "meteor", "mosaic", "oasis", "ocean", "onyx", "otter", "pebble", "quartz",
    "raven", "reef", "ridge", "river", "sierra", "sparrow", "summit", "tiger", "valley", "velvet",
    "willow", "zephyr",
];

/// Indonesian words for `id_ID` slugs.
const ID_SLUG_WORDS: &[&str] = &[
    "angin", "bintang", "bulan", "bunga", "cahaya", "danau", "daun", "embun", "gunung", "hujan",
    "indah", "karya", "laut", "melati", "ombak", "pagi", "pelangi", "pulau", "rimba", "sawah",
    "senja", "sungai", "surya", "tanah", "tunas", "wangi",
];

/// String/ID generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
pub struct StringId<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> StringId<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A version-4-format UUID such as
    /// `3f6b2a90-1c4d-4e5f-8a9b-0c1d2e3f4a5b`, built from RNG bits with
    /// the version (`4`) and variant (`8`/`9`/`a`/`b`) bits set.
    #[must_use]
    pub fn uuid(&mut self) -> String {
        let mut bytes = [0_u8; 16];
        bytes[..8].copy_from_slice(&self.rng.next_u64().to_be_bytes());
        bytes[8..].copy_from_slice(&self.rng.next_u64().to_be_bytes());
        bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
        bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC 4122 variant
        format!(
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            bytes[0],
            bytes[1],
            bytes[2],
            bytes[3],
            bytes[4],
            bytes[5],
            bytes[6],
            bytes[7],
            bytes[8],
            bytes[9],
            bytes[10],
            bytes[11],
            bytes[12],
            bytes[13],
            bytes[14],
            bytes[15]
        )
    }

    /// A 26-character ULID in Crockford base32. The leading 10
    /// characters encode a 48-bit value taken from the RNG, **not**
    /// the real current time, so ULIDs are deterministic per seed and
    /// are not time-ordered across calls.
    #[must_use]
    pub fn ulid(&mut self) -> String {
        let timestamp = self.rng.next_u64() >> 16; // 48 bits
        let random: u128 =
            (u128::from(self.rng.next_u64()) << 16) | u128::from(self.rng.next_u64() >> 48);
        let mut out = String::with_capacity(26);
        // 10 chars x 5 bits, most significant first; top 2 bits are
        // zero, so the first char is always in `0..=7` as ULID requires.
        for shift in (0..10).rev() {
            #[allow(clippy::cast_possible_truncation)]
            let index = ((timestamp >> (shift * 5)) & 0x1f) as usize;
            out.push(char::from(CROCKFORD[index]));
        }
        for shift in (0..16).rev() {
            #[allow(clippy::cast_possible_truncation)]
            let index = ((random >> (shift * 5)) & 0x1f) as usize;
            out.push(char::from(CROCKFORD[index]));
        }
        out
    }

    /// A nano-id-style identifier of exactly `length` characters from
    /// the URL-safe alphabet `_-0-9a-zA-Z`.
    #[must_use]
    pub fn nanoid(&mut self, length: usize) -> String {
        self.alphabet_string(NANOID_ALPHABET, length)
    }

    /// A lowercase hex token encoding `bytes` random bytes
    /// (output length is `2 * bytes`).
    #[must_use]
    pub fn hex_token(&mut self, bytes: usize) -> String {
        let mut out = String::with_capacity(bytes.saturating_mul(2));
        for _ in 0..bytes {
            let byte = u8::try_from(self.rng.next_below(256)).unwrap_or(0);
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    /// A standard base64 token (with `=` padding) encoding `bytes`
    /// random bytes.
    #[must_use]
    pub fn base64_token(&mut self, bytes: usize) -> String {
        let mut raw: Vec<u8> = Vec::with_capacity(bytes);
        for _ in 0..bytes {
            raw.push(u8::try_from(self.rng.next_below(256)).unwrap_or(0));
        }
        encode_base64(&raw)
    }

    /// An alphanumeric token of exactly `length` characters
    /// (`0-9a-zA-Z`).
    #[must_use]
    pub fn token(&mut self, length: usize) -> String {
        self.alphabet_string(TOKEN_ALPHABET, length)
    }

    /// A slug of `words` curated words joined with `-`, e.g.
    /// `amber-falcon-river`. `words == 0` returns an empty string.
    /// `id_ID` uses Indonesian words.
    #[must_use]
    pub fn slug(&mut self, words: usize) -> String {
        let list = if self.locale.code() == "id_ID" {
            ID_SLUG_WORDS
        } else {
            SLUG_WORDS
        };
        let mut parts: Vec<&str> = Vec::with_capacity(words);
        for _ in 0..words {
            parts.push(pick(self.rng, list));
        }
        slugify(&parts.join(" "))
    }

    /// Fill a pattern template: `#` becomes a digit, `?` an uppercase
    /// letter, `*` a digit or uppercase letter, and every other
    /// character is copied literally. E.g. `pattern("AB-####")`
    /// might return `AB-4071`.
    #[must_use]
    pub fn pattern(&mut self, template: &str) -> String {
        fill_pattern(self.rng, template)
    }

    /// Generate a string matching a small regex-like subset:
    ///
    /// - literals (any character except the metacharacters below),
    /// - `.` for a random alphanumeric character,
    /// - character classes such as `[a-z]`, `[0-9A-F]`, `[^0-9]`,
    ///   including escapes inside the class,
    /// - escapes `\d` (digit), `\w` (word char), `\s` (space),
    ///   `\n`, `\t`, `\r`, and `\<char>` for a literal `<char>`,
    /// - quantifiers `{n}`, `{n,m}`, `{n,}`, `+` (1–5), `*` (0–5),
    ///   and `?` (0–1) after an atom or group,
    /// - groups `(...)` with alternation `|`, e.g. `(cat|dog)s?`.
    ///
    /// Anything outside this subset (anchors, backreferences,
    /// lookaround, lazy quantifiers) is treated as literal text, and
    /// malformed constructs degrade to best-effort literal output
    /// rather than panicking. Repeat counts are capped at 1000.
    #[must_use]
    pub fn regex_like(&mut self, pattern: &str) -> String {
        let mut parser = RegexParser {
            chars: pattern.chars().collect(),
            pos: 0,
        };
        let node = parser.parse_alternation();
        let mut out = String::new();
        generate(self.rng, &node, &mut out);
        out
    }

    /// `length` characters drawn uniformly from `alphabet`.
    fn alphabet_string(&mut self, alphabet: &[u8], length: usize) -> String {
        let mut out = String::with_capacity(length);
        for _ in 0..length {
            let index = self.rng.next_index(alphabet.len());
            out.push(char::from(alphabet[index]));
        }
        out
    }
}

/// Encode bytes as standard base64 with `=` padding.
fn encode_base64(raw: &[u8]) -> String {
    let mut out = String::with_capacity(raw.len().div_ceil(3) * 4);
    for chunk in raw.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
        let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        #[allow(clippy::cast_possible_truncation)]
        let indices = [
            (triple >> 18) & 0x3f,
            (triple >> 12) & 0x3f,
            (triple >> 6) & 0x3f,
            triple & 0x3f,
        ];
        for (i, index) in indices.iter().enumerate() {
            if i <= chunk.len() {
                #[allow(clippy::cast_possible_truncation)]
                out.push(char::from(BASE64_ALPHABET[*index as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Parsed node of the regex-like subset (see [`StringId::regex_like`]).
#[derive(Debug)]
enum Node {
    /// One literal character.
    Literal(char),
    /// One character drawn from this set.
    Class(Vec<char>),
    /// Concatenation.
    Seq(Vec<Node>),
    /// One of several alternatives.
    Alt(Vec<Node>),
    /// Repeat the inner node between min and max times (inclusive).
    Repeat(Box<Node>, u32, u32),
}

/// Recursive-descent parser for the regex-like subset. Never panics:
/// malformed input degrades to literals.
#[derive(Debug)]
struct RegexParser {
    chars: Vec<char>,
    pos: usize,
}

impl RegexParser {
    /// Current character, if any.
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    /// Character after the current one, if any.
    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    /// Consume and return the current character, if any.
    fn bump(&mut self) -> Option<char> {
        let current = self.peek();
        if current.is_some() {
            self.pos += 1;
        }
        current
    }

    /// `sequence ('|' sequence)*` until `)` or end of input.
    fn parse_alternation(&mut self) -> Node {
        let mut alternatives = alloc::vec![self.parse_sequence()];
        while self.peek() == Some('|') {
            self.bump();
            alternatives.push(self.parse_sequence());
        }
        if alternatives.len() == 1 {
            alternatives.pop().unwrap_or(Node::Seq(Vec::new()))
        } else {
            Node::Alt(alternatives)
        }
    }

    /// Zero or more quantified atoms until `|`, `)`, or end of input.
    fn parse_sequence(&mut self) -> Node {
        let mut nodes = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let atom = self.parse_atom();
            nodes.push(self.apply_quantifier(atom));
        }
        Node::Seq(nodes)
    }

    /// One atom: group, class, escape, dot, or literal.
    fn parse_atom(&mut self) -> Node {
        match self.bump() {
            Some('(') => {
                let inner = self.parse_alternation();
                if self.peek() == Some(')') {
                    self.bump();
                }
                inner
            }
            Some('[') => self.parse_class(),
            Some('\\') => match self.bump() {
                Some('d') => Node::Class(digit_chars()),
                Some('w') => Node::Class(word_chars()),
                Some('s') => Node::Literal(' '),
                Some('n') => Node::Literal('\n'),
                Some('t') => Node::Literal('\t'),
                Some('r') => Node::Literal('\r'),
                Some(other) => Node::Literal(other),
                None => Node::Literal('\\'),
            },
            Some('.') => Node::Class(word_chars()),
            Some(other) => Node::Literal(other),
            None => Node::Seq(Vec::new()),
        }
    }

    /// Character class body after `[`: ranges (`a-z`), literals,
    /// escapes, and optional leading `^` negation.
    fn parse_class(&mut self) -> Node {
        let negated = if self.peek() == Some('^') {
            self.bump();
            true
        } else {
            false
        };
        let mut set: Vec<char> = Vec::new();
        let mut first = true;
        while let Some(c) = self.peek() {
            if c == ']' && !first {
                self.bump();
                break;
            }
            first = false;
            self.parse_class_item(&mut set);
        }
        if set.is_empty() {
            set.push('a');
        }
        if negated {
            let pool: Vec<char> = word_chars()
                .into_iter()
                .chain("!@#$%^&*_-+=?".chars())
                .filter(|c| !set.contains(c))
                .collect();
            if pool.is_empty() {
                Node::Class(alloc::vec!['a'])
            } else {
                Node::Class(pool)
            }
        } else {
            Node::Class(set)
        }
    }

    /// One class item: escape set, range, or single literal.
    fn parse_class_item(&mut self, set: &mut Vec<char>) {
        let start = match self.bump() {
            Some('\\') => match self.bump() {
                Some('d') => {
                    set.extend(digit_chars());
                    return;
                }
                Some('w') => {
                    set.extend(word_chars());
                    return;
                }
                Some('s') => ' ',
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some(other) => other,
                None => '\\',
            },
            Some(other) => other,
            None => return,
        };
        // Range `a-z`, but a trailing `-` before `]` is a literal.
        if self.peek() == Some('-') && self.peek_next().is_some() && self.peek_next() != Some(']') {
            self.bump(); // '-'
            if let Some(end) = self.bump() {
                let (lo, hi) = if start <= end {
                    (start, end)
                } else {
                    (end, start)
                };
                // Cap expansion so `[!-~]`-style abuse stays small.
                let mut code = u32::from(lo);
                while code <= u32::from(hi) && set.len() < 512 {
                    if let Some(c) = char::from_u32(code) {
                        set.push(c);
                    }
                    code += 1;
                }
                return;
            }
        }
        set.push(start);
    }

    /// Wrap `atom` in a repeat node if a quantifier follows.
    fn apply_quantifier(&mut self, atom: Node) -> Node {
        match self.peek() {
            Some('+') => {
                self.bump();
                Node::Repeat(Box::new(atom), 1, 5)
            }
            Some('*') => {
                self.bump();
                Node::Repeat(Box::new(atom), 0, 5)
            }
            Some('?') => {
                self.bump();
                Node::Repeat(Box::new(atom), 0, 1)
            }
            Some('{') => match self.try_parse_brace_quantifier() {
                Some((min, max)) => Node::Repeat(Box::new(atom), min, max),
                None => atom,
            },
            _ => atom,
        }
    }

    /// Parse `{n}`, `{n,m}`, or `{n,}`. On malformed input, rewinds
    /// and returns `None` so `{` is later read as a literal.
    fn try_parse_brace_quantifier(&mut self) -> Option<(u32, u32)> {
        let saved = self.pos;
        self.bump(); // '{'
        let Some(min) = self.parse_number() else {
            self.pos = saved;
            return None;
        };
        let max = match self.peek() {
            Some('}') => {
                self.bump();
                min
            }
            Some(',') => {
                self.bump();
                if self.peek() == Some('}') {
                    self.bump();
                    min.saturating_add(5)
                } else {
                    let Some(parsed) = self.parse_number() else {
                        self.pos = saved;
                        return None;
                    };
                    if self.peek() != Some('}') {
                        self.pos = saved;
                        return None;
                    }
                    self.bump();
                    parsed
                }
            }
            _ => {
                self.pos = saved;
                return None;
            }
        };
        let min = min.min(1000);
        let max = max.min(1000).max(min);
        Some((min, max))
    }

    /// Parse a run of decimal digits as a number, if present.
    fn parse_number(&mut self) -> Option<u32> {
        let mut value: u32 = 0;
        let mut seen = false;
        while let Some(c) = self.peek() {
            let Some(digit) = c.to_digit(10) else {
                break;
            };
            seen = true;
            value = value.saturating_mul(10).saturating_add(digit);
            self.bump();
        }
        if seen {
            Some(value)
        } else {
            // Rewind is the caller's job; here just report failure.
            None
        }
    }
}

/// The ten ASCII digits.
fn digit_chars() -> Vec<char> {
    ('0'..='9').collect()
}

/// ASCII word characters: letters, digits, underscore.
fn word_chars() -> Vec<char> {
    ('a'..='z')
        .chain('A'..='Z')
        .chain('0'..='9')
        .chain(core::iter::once('_'))
        .collect()
}

/// Generate output for a parsed node into `out`.
fn generate(rng: &mut DeterministicRng, node: &Node, out: &mut String) {
    match node {
        Node::Literal(c) => out.push(*c),
        Node::Class(set) => {
            if !set.is_empty() {
                out.push(set[rng.next_index(set.len())]);
            }
        }
        Node::Seq(nodes) => {
            for child in nodes {
                generate(rng, child, out);
            }
        }
        Node::Alt(alternatives) => {
            if !alternatives.is_empty() {
                let index = rng.next_index(alternatives.len());
                generate(rng, &alternatives[index], out);
            }
        }
        Node::Repeat(inner, min, max) => {
            let span = u64::from(max - min) + 1;
            let count = *min + u32::try_from(rng.next_below(span)).unwrap_or(0);
            for _ in 0..count {
                generate(rng, inner, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StringId;
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn uuid_format_and_version() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut ids = StringId::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let uuid = ids.uuid();
            assert_eq!(uuid.len(), 36, "bad uuid: {uuid}");
            let parts: alloc::vec::Vec<&str> = uuid.split('-').collect();
            assert_eq!(
                parts
                    .iter()
                    .map(|p| p.len())
                    .collect::<alloc::vec::Vec<_>>(),
                alloc::vec![8, 4, 4, 4, 12]
            );
            assert!(
                uuid.chars().all(|c| c == '-' || c.is_ascii_hexdigit()),
                "bad uuid charset: {uuid}"
            );
            // Version nibble and variant nibble.
            assert_eq!(&uuid[14..15], "4", "bad version: {uuid}");
            assert!(
                matches!(&uuid[19..20], "8" | "9" | "a" | "b"),
                "bad variant: {uuid}"
            );
        }
    }

    #[test]
    fn ulid_length_and_charset() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut ids = StringId::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let ulid = ids.ulid();
            assert_eq!(ulid.len(), 26, "bad ulid: {ulid}");
            assert!(
                ulid.chars()
                    .all(|c| "0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(c)),
                "bad ulid charset: {ulid}"
            );
            assert!(
                ulid.chars().next().unwrap() <= '7',
                "ulid first char too large: {ulid}"
            );
        }
    }

    #[test]
    fn nanoid_token_and_hex_lengths() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut ids = StringId::new(&mut rng, Locale::default());
        for length in [0_usize, 1, 8, 21, 64] {
            let nano = ids.nanoid(length);
            assert_eq!(nano.len(), length);
            assert!(nano
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'));
            let token = ids.token(length);
            assert_eq!(token.len(), length);
            assert!(token.chars().all(|c| c.is_ascii_alphanumeric()));
        }
        let hex = ids.hex_token(16);
        assert_eq!(hex.len(), 32);
        assert!(hex
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
        assert_eq!(ids.hex_token(0), "");
    }

    #[test]
    fn base64_charset_and_length() {
        let mut rng = DeterministicRng::from_seed(11);
        let mut ids = StringId::new(&mut rng, Locale::default());
        assert_eq!(ids.base64_token(0), "");
        for (bytes, expected_len) in [
            (1_usize, 4_usize),
            (2, 4),
            (3, 4),
            (4, 8),
            (16, 24),
            (32, 44),
        ] {
            let token = ids.base64_token(bytes);
            assert_eq!(token.len(), expected_len, "bad base64 length: {token}");
            assert!(
                token
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '='),
                "bad base64 charset: {token}"
            );
            // Padding only at the end, at most two '='.
            let padding = token.chars().rev().take_while(|c| *c == '=').count();
            assert!(padding <= 2);
            assert!(!token[..token.len() - padding].contains('='));
        }
    }

    #[test]
    fn regex_like_basic_shape() {
        let mut rng = DeterministicRng::from_seed(13);
        let mut ids = StringId::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let value = ids.regex_like(r"[a-z]{3}-\d{2}");
            let chars: alloc::vec::Vec<char> = value.chars().collect();
            assert_eq!(chars.len(), 6, "bad shape: {value}");
            assert!(chars[..3].iter().all(char::is_ascii_lowercase));
            assert_eq!(chars[3], '-');
            assert!(chars[4..].iter().all(char::is_ascii_digit));
        }
    }

    #[test]
    fn regex_like_groups_alternation_and_quantifiers() {
        let mut rng = DeterministicRng::from_seed(17);
        let mut ids = StringId::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let pet = ids.regex_like("(cat|dog)s?");
            assert!(
                ["cat", "cats", "dog", "dogs"].contains(&pet.as_str()),
                "bad alternation: {pet}"
            );
            let code = ids.regex_like(r"[A-Z]{2}\d{2,4}");
            assert!((4..=6).contains(&code.len()), "bad code: {code}");
            assert!(code[..2].chars().all(|c| c.is_ascii_uppercase()));
            assert!(code[2..].chars().all(|c| c.is_ascii_digit()));
            let word = ids.regex_like(r"\w+");
            assert!((1..=5).contains(&word.len()));
            assert!(word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
            let star = ids.regex_like("ab*c");
            assert!(star.starts_with('a') && star.ends_with('c'));
            assert!(star[1..star.len() - 1].chars().all(|c| c == 'b'));
        }
        // Malformed patterns must not panic.
        for bad in ["[a-", "(cat", "a{", "a{x}", "\\", "[^]", ""] {
            let _ = ids.regex_like(bad);
        }
    }

    #[test]
    fn slug_and_pattern_shapes() {
        let mut rng = DeterministicRng::from_seed(19);
        let mut ids = StringId::new(&mut rng, Locale::default());
        assert_eq!(ids.slug(0), "");
        let slug = ids.slug(3);
        assert_eq!(slug.split('-').count(), 3, "bad slug: {slug}");
        assert!(slug.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
        let filled = ids.pattern("AB-####-??");
        assert_eq!(filled.len(), 10);
        assert!(filled.starts_with("AB-"));
        assert!(filled[3..7].chars().all(|c| c.is_ascii_digit()));
        assert!(filled[8..].chars().all(|c| c.is_ascii_uppercase()));
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = StringId::new(&mut rng_a, Locale::default());
        let mut b = StringId::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.uuid(), b.uuid());
            assert_eq!(a.ulid(), b.ulid());
            assert_eq!(
                a.regex_like(r"[a-z]{3}\d{2}"),
                b.regex_like(r"[a-z]{3}\d{2}")
            );
        }
    }
}
