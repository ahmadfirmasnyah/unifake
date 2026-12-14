//! Shared helpers for generator modules (foundations layer).
//! Modules must not import each other; shared needs live here.

use crate::rng::DeterministicRng;
use alloc::string::String;

/// Pick one element of a non-empty static list.
pub(crate) fn pick<'a>(rng: &mut DeterministicRng, items: &[&'a str]) -> &'a str {
    items[rng.next_index(items.len())]
}

/// `count` random decimal digits as a string (leading zeros kept).
pub(crate) fn digits(rng: &mut DeterministicRng, count: usize) -> String {
    let mut s = String::with_capacity(count);
    for _ in 0..count {
        s.push(char::from(
            b'0' + u8::try_from(rng.next_below(10)).unwrap_or(0),
        ));
    }
    s
}

/// `count` random lowercase ASCII letters.
pub(crate) fn lower_letters(rng: &mut DeterministicRng, count: usize) -> String {
    let mut s = String::with_capacity(count);
    for _ in 0..count {
        s.push(char::from(
            b'a' + u8::try_from(rng.next_below(26)).unwrap_or(0),
        ));
    }
    s
}

/// `count` random uppercase ASCII letters.
pub(crate) fn upper_letters(rng: &mut DeterministicRng, count: usize) -> String {
    let mut s = String::with_capacity(count);
    for _ in 0..count {
        s.push(char::from(
            b'A' + u8::try_from(rng.next_below(26)).unwrap_or(0),
        ));
    }
    s
}

/// Fill a pattern: `#` digit, `?` uppercase letter, `*` alphanumeric,
/// any other character is copied literally.
pub(crate) fn pattern(rng: &mut DeterministicRng, template: &str) -> String {
    let mut s = String::with_capacity(template.len());
    for c in template.chars() {
        match c {
            '#' => s.push_str(&digits(rng, 1)),
            '?' => s.push_str(&upper_letters(rng, 1)),
            '*' => {
                if rng.next_below(2) == 0 {
                    s.push_str(&digits(rng, 1));
                } else {
                    s.push_str(&upper_letters(rng, 1));
                }
            }
            other => s.push(other),
        }
    }
    s
}

/// Lowercase ASCII slug: alphanumerics kept, runs of anything else
/// become one `-`, no leading/trailing `-`.
pub(crate) fn slugify(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    let mut last_dash = true;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            s.push('-');
            last_dash = true;
        }
    }
    while s.ends_with('-') {
        s.pop();
    }
    s
}
