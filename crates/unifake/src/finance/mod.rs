//! Finance generator: currencies, amounts, and payment identifiers.
//!
//! Generated identifiers are for tests and fixtures only:
//!
//! - [`Finance::iban`] returns a German-format `IBAN` whose `MOD-97`
//!   check digits are valid, but whose bank code is an all-zero test
//!   placeholder, so it does not identify a real bank account.
//! - [`Finance::credit_card_number`] is `Luhn`-valid and built only on
//!   well-known payment-gateway test prefixes (e.g. `424242`, `378282`,
//!   `601111`); it is not a real, chargeable card.
//! - [`Finance::bitcoin_address`] is format-only (no valid checksum):
//!   it is not a real wallet address and must never receive funds.
//! - [`Finance::ethereum_address`] is a random 40-hex-digit string with
//!   no known private key.
//!
//! Provenance: currency codes/names are the common `ISO 4217` terms;
//! the remaining lists are curated common terms written for unifake,
//! not copied from incumbent faker libraries' lists.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pattern, pick, upper_letters};
use alloc::format;
use alloc::string::{String, ToString};

/// Currencies as `(code, name)` pairs.
const CURRENCIES: &[(&str, &str)] = &[
    ("USD", "US Dollar"),
    ("IDR", "Indonesian Rupiah"),
    ("EUR", "Euro"),
    ("GBP", "Pound Sterling"),
    ("JPY", "Japanese Yen"),
    ("AUD", "Australian Dollar"),
    ("CAD", "Canadian Dollar"),
    ("CHF", "Swiss Franc"),
    ("CNY", "Chinese Yuan"),
    ("SGD", "Singapore Dollar"),
    ("MYR", "Malaysian Ringgit"),
    ("THB", "Thai Baht"),
    ("INR", "Indian Rupee"),
    ("KRW", "South Korean Won"),
    ("NZD", "New Zealand Dollar"),
    ("HKD", "Hong Kong Dollar"),
    ("SEK", "Swedish Krona"),
    ("NOK", "Norwegian Krone"),
    ("DKK", "Danish Krone"),
    ("PLN", "Polish Zloty"),
    ("BRL", "Brazilian Real"),
    ("MXN", "Mexican Peso"),
    ("ZAR", "South African Rand"),
    ("AED", "United Arab Emirates Dirham"),
    ("PHP", "Philippine Peso"),
    ("VND", "Vietnamese Dong"),
];

/// Card network names returned by [`Finance::card_type`].
const CARD_TYPES: &[&str] = &["Visa", "Mastercard", "American Express", "Discover", "JCB"];

/// Payment-gateway test prefixes as `(prefix, total length)` pairs.
/// These are the publicly documented test ranges (Visa `424242...`,
/// Mastercard `555555...`, American Express `378282...`, Discover
/// `601111...`, JCB `353011...`); numbers built on them are meant for
/// gateway test mode and are not real cards.
const TEST_CARD_PREFIXES: &[(&str, usize)] = &[
    ("424242", 16),
    ("555555", 16),
    ("378282", 15),
    ("601111", 16),
    ("353011", 16),
];

/// Placeholder bank code used in generated `IBAN`s. All zeros, so it
/// cannot be mistaken for a real German bank code (`BLZ`).
const TEST_BANK_CODE: &str = "00000000";

/// Two-digit prefixes in the ranges assigned for `ABA` routing numbers
/// (Federal Reserve districts `01`-`12`, thrift `21`-`32`, electronic
/// `61`-`72`, and `80` for traveler's checks).
const ROUTING_PREFIXES: &[&str] = &["02", "05", "11", "21", "26", "31", "61", "71", "80"];

/// Base58 alphabet (no `0`, `O`, `I`, or `l`).
const BASE58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// Bech32 data-part alphabet.
const BECH32: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";

/// Lowercase hexadecimal digits.
const HEX: &[u8] = b"0123456789abcdef";

/// Whether `code` selects Indonesian defaults.
fn is_indonesian(code: &str) -> bool {
    code == "id_ID"
}

/// Home currency for locale `code`: `IDR` for `id_ID`, else `USD`.
fn home_currency(code: &str) -> (&'static str, &'static str) {
    if is_indonesian(code) {
        ("IDR", "Indonesian Rupiah")
    } else {
        ("USD", "US Dollar")
    }
}

/// Pick a currency for locale `code`: the home currency most of the
/// time (7 in 10), otherwise any currency from [`CURRENCIES`].
fn currency_for(rng: &mut DeterministicRng, code: &str) -> (&'static str, &'static str) {
    if rng.next_below(10) < 7 {
        home_currency(code)
    } else {
        CURRENCIES[rng.next_index(CURRENCIES.len())]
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

/// `Luhn` check digit for `payload` (digits only, check digit not yet
/// appended). The rightmost payload digit is doubled, as it will sit
/// immediately left of the check digit.
fn luhn_check_digit(payload: &str) -> u8 {
    let mut sum: u32 = 0;
    let mut double = true;
    for byte in payload.bytes().rev() {
        let mut digit = u32::from(byte.saturating_sub(b'0'));
        if double {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        sum += digit;
        double = !double;
    }
    u8::try_from((10 - (sum % 10)) % 10).unwrap_or(0)
}

/// Remainder modulo 97 of a string of decimal digits.
fn mod97_numeric(digits_only: &str) -> u32 {
    let mut remainder: u32 = 0;
    for byte in digits_only.bytes() {
        remainder = (remainder * 10 + u32::from(byte.saturating_sub(b'0'))) % 97;
    }
    remainder
}

/// `IBAN` validity remainder: move the first four characters to the
/// end, expand letters (`A` = 10, ..., `Z` = 35), take modulo 97.
/// A valid `IBAN` yields exactly 1.
#[cfg(test)]
fn mod97_iban(iban: &str) -> u32 {
    let mut remainder: u32 = 0;
    let rearranged = iban.chars().skip(4).chain(iban.chars().take(4));
    for ch in rearranged {
        if let Some(digit) = ch.to_digit(10) {
            remainder = (remainder * 10 + digit) % 97;
        } else if ch.is_ascii_uppercase() {
            let value = u32::from(ch) - u32::from('A') + 10;
            remainder = (remainder * 100 + value) % 97;
        }
    }
    remainder
}

/// German-format test `IBAN`: `DE` + 2 check digits + the all-zero
/// test bank code + a 10-digit account number (22 characters, compact
/// form without spaces). Check digits make `MOD-97` equal 1.
fn iban_for(rng: &mut DeterministicRng) -> String {
    let account = digits(rng, 10);
    let bban = format!("{TEST_BANK_CODE}{account}");
    // Check digits: 98 - mod97(BBAN + "DE00"), where D=13 and E=14.
    let check = 98 - mod97_numeric(&format!("{bban}131400"));
    format!("DE{check:02}{bban}")
}

/// `ABA` routing-number check digit for the first eight digits:
/// weights 3, 7, 1 repeating, chosen so the full weighted sum is a
/// multiple of 10.
fn aba_check_digit(first_eight: &str) -> u8 {
    const WEIGHTS: [u32; 3] = [3, 7, 1];
    let mut sum: u32 = 0;
    for (index, byte) in first_eight.bytes().enumerate() {
        sum += WEIGHTS[index % 3] * u32::from(byte.saturating_sub(b'0'));
    }
    u8::try_from((10 - (sum % 10)) % 10).unwrap_or(0)
}

/// Append a single check digit to `payload`.
fn append_check_digit(mut payload: String, check: u8) -> String {
    payload.push(char::from(b'0' + check));
    payload
}

/// `count` characters drawn uniformly from `alphabet`.
fn chars_from(rng: &mut DeterministicRng, alphabet: &[u8], count: usize) -> String {
    let mut out = String::with_capacity(count);
    for _ in 0..count {
        out.push(char::from(alphabet[rng.next_index(alphabet.len())]));
    }
    out
}

/// `SWIFT`/`BIC` for locale `code`: 4-letter bank code, country code
/// (`ID` for `id_ID`, else `US`), 2-character location, and an
/// optional 3-character branch (8 or 11 characters total).
fn swift_bic_for(rng: &mut DeterministicRng, code: &str) -> String {
    let bank = upper_letters(rng, 4);
    let country = if is_indonesian(code) { "ID" } else { "US" };
    let location = pattern(rng, "**");
    let branch = if rng.next_below(2) == 0 {
        pattern(rng, "***")
    } else {
        String::new()
    };
    format!("{bank}{country}{location}{branch}")
}

/// Finance generator. Obtain via [`crate::Faker`].
#[derive(Debug)]
#[allow(clippy::module_name_repetitions)]
pub struct Finance<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Finance<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Currency code, e.g. `"USD"` for `en_US` or `"IDR"` for `id_ID`
    /// (the home currency most of the time, another common currency
    /// otherwise).
    pub fn currency_code(&mut self) -> String {
        currency_for(self.rng, self.locale.code()).0.to_string()
    }

    /// Currency name, e.g. `"US Dollar"` or `"Indonesian Rupiah"`.
    /// Drawn independently of [`Finance::currency_code`], so the two
    /// calls need not agree.
    pub fn currency_name(&mut self) -> String {
        currency_for(self.rng, self.locale.code()).1.to_string()
    }

    /// Amount in cents, uniform in `min_cents..=max_cents` (inclusive;
    /// swapped if reversed).
    pub fn amount_cents(&mut self, min_cents: i64, max_cents: i64) -> i64 {
        cents_in_range(self.rng, min_cents, max_cents)
    }

    /// Amount formatted with two decimals, e.g. `"123.45"`, uniform in
    /// `min_cents..=max_cents` cents (inclusive; swapped if reversed).
    /// No currency symbol or thousands separators.
    pub fn amount(&mut self, min_cents: i64, max_cents: i64) -> String {
        format_cents(self.amount_cents(min_cents, max_cents))
    }

    /// Test `IBAN` in German format (`DE` + 20 digits, compact, no
    /// spaces) with valid `MOD-97` check digits and an all-zero test
    /// bank code. It passes checksum validation but does not identify
    /// a real bank account; never use it for payments.
    pub fn iban(&mut self) -> String {
        iban_for(self.rng)
    }

    /// `Luhn`-valid test card number built on a documented
    /// payment-gateway test prefix (`424242`, `555555`, `378282`,
    /// `601111`, or `353011`; 15 or 16 digits, no spaces). For
    /// gateway test mode and fixtures only, not a real card.
    pub fn credit_card_number(&mut self) -> String {
        let (prefix, length) = TEST_CARD_PREFIXES[self.rng.next_index(TEST_CARD_PREFIXES.len())];
        let fill = digits(self.rng, length - prefix.len() - 1);
        let payload = format!("{prefix}{fill}");
        let check = luhn_check_digit(&payload);
        append_check_digit(payload, check)
    }

    /// Card network name, e.g. `"Visa"` or `"Mastercard"`. Drawn
    /// independently of [`Finance::credit_card_number`].
    pub fn card_type(&mut self) -> String {
        pick(self.rng, CARD_TYPES).to_string()
    }

    /// Three-digit card security code (`"000"`-`"999"`, leading zeros
    /// kept).
    pub fn cvv(&mut self) -> String {
        digits(self.rng, 3)
    }

    /// Card expiry as `"MM/YY"`, month `01`-`12`, year in `2027`-`2032`
    /// (fixed future-ish range, so fixtures stay stable over time).
    pub fn card_expiry(&mut self) -> String {
        let month = 1 + self.rng.next_below(12);
        let year = 27 + self.rng.next_below(6);
        format!("{month:02}/{year:02}")
    }

    /// Bitcoin address in format only: legacy (`1...`), script-hash
    /// (`3...`), or `bech32` (`bc1q...`) shape with random characters.
    /// The checksum is not valid; this is not a real wallet address
    /// and must never receive funds.
    pub fn bitcoin_address(&mut self) -> String {
        match self.rng.next_below(3) {
            0 => format!("1{}", chars_from(self.rng, BASE58, 33)),
            1 => format!("3{}", chars_from(self.rng, BASE58, 33)),
            _ => format!("bc1q{}", chars_from(self.rng, BECH32, 38)),
        }
    }

    /// Ethereum-style address: `0x` followed by 40 lowercase hex
    /// digits. Random; no private key is known for it.
    pub fn ethereum_address(&mut self) -> String {
        format!("0x{}", chars_from(self.rng, HEX, 40))
    }

    /// `SWIFT`/`BIC` code in standard format: 4 letters, country code
    /// (`ID` for `id_ID`, else `US`), 2 alphanumeric location
    /// characters, and sometimes a 3-character branch (8 or 11
    /// characters total). Format only; not a real bank's code.
    pub fn swift_bic(&mut self) -> String {
        swift_bic_for(self.rng, self.locale.code())
    }

    /// US `ABA` routing number: 9 digits with a valid `ABA` checksum
    /// and a prefix from the assigned ranges. Format/checksum only;
    /// not necessarily a real bank's routing number.
    pub fn routing_number(&mut self) -> String {
        let prefix = pick(self.rng, ROUTING_PREFIXES);
        let body = digits(self.rng, 6);
        let first_eight = format!("{prefix}{body}");
        let check = aba_check_digit(&first_eight);
        append_check_digit(first_eight, check)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        currency_for, home_currency, iban_for, mod97_iban, swift_bic_for, Finance, CURRENCIES,
        TEST_CARD_PREFIXES,
    };
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;
    use alloc::string::{String, ToString};

    /// Independent `Luhn` validation: full weighted sum is a multiple
    /// of 10.
    fn luhn_valid(number: &str) -> bool {
        let mut sum: u32 = 0;
        let mut double = false;
        for byte in number.bytes().rev() {
            let mut digit = u32::from(byte - b'0');
            if double {
                digit *= 2;
                if digit > 9 {
                    digit -= 9;
                }
            }
            sum += digit;
            double = !double;
        }
        !number.is_empty() && sum % 10 == 0
    }

    /// Independent `IBAN` check: rearrange, expand letters, `MOD-97`.
    fn iban_mod97(iban: &str) -> u32 {
        let rearranged: String = iban.chars().skip(4).chain(iban.chars().take(4)).collect();
        let mut numeric = String::new();
        for ch in rearranged.chars() {
            if ch.is_ascii_digit() {
                numeric.push(ch);
            } else {
                let value = u32::from(ch) - u32::from('A') + 10;
                numeric.push_str(&value.to_string());
            }
        }
        let mut remainder: u32 = 0;
        for byte in numeric.bytes() {
            remainder = (remainder * 10 + u32::from(byte - b'0')) % 97;
        }
        remainder
    }

    #[test]
    fn credit_card_numbers_are_luhn_valid_test_numbers() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut finance = Finance::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let number = finance.credit_card_number();
            assert!(number.chars().all(|c| c.is_ascii_digit()), "{number}");
            assert!(number.len() == 15 || number.len() == 16, "{number}");
            assert!(
                TEST_CARD_PREFIXES
                    .iter()
                    .any(|(prefix, len)| number.starts_with(prefix) && number.len() == *len),
                "not a test prefix: {number}"
            );
            assert!(luhn_valid(&number), "Luhn failed: {number}");
        }
    }

    #[test]
    fn ibans_pass_mod97() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut finance = Finance::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let iban = finance.iban();
            assert_eq!(iban.len(), 22, "{iban}");
            assert!(iban.starts_with("DE"), "{iban}");
            assert!(iban[2..].chars().all(|c| c.is_ascii_digit()), "{iban}");
            // All-zero test bank code right after the check digits.
            assert_eq!(&iban[4..12], "00000000", "{iban}");
            assert_eq!(iban_mod97(&iban), 1, "MOD-97 failed: {iban}");
            assert_eq!(mod97_iban(&iban), 1, "helper disagrees: {iban}");
        }
        // The locale-independent helper agrees.
        let iban = iban_for(&mut rng);
        assert_eq!(iban_mod97(&iban), 1);
    }

    #[test]
    fn routing_numbers_pass_aba_checksum() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut finance = Finance::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let routing = finance.routing_number();
            assert_eq!(routing.len(), 9, "{routing}");
            assert!(routing.chars().all(|c| c.is_ascii_digit()), "{routing}");
            let weights = [3_u32, 7, 1];
            let sum: u32 = routing
                .bytes()
                .enumerate()
                .map(|(index, byte)| weights[index % 3] * u32::from(byte - b'0'))
                .sum();
            assert_eq!(sum % 10, 0, "ABA checksum failed: {routing}");
        }
    }

    #[test]
    fn amounts_format_and_bounds() {
        let mut rng = DeterministicRng::from_seed(3);
        let mut finance = Finance::new(&mut rng, Locale::default());
        assert_eq!(finance.amount(12_345, 12_345), "123.45");
        assert_eq!(finance.amount(5, 5), "0.05");
        assert_eq!(finance.amount(0, 0), "0.00");
        assert_eq!(finance.amount(-505, -505), "-5.05");
        assert_eq!(finance.amount_cents(100, 100), 100);
        for _ in 0..1_000 {
            let cents = finance.amount_cents(-250, 750);
            assert!((-250..=750).contains(&cents), "{cents}");
            // Reversed bounds are swapped, not an error.
            let swapped = finance.amount_cents(750, -250);
            assert!((-250..=750).contains(&swapped), "{swapped}");
            let text = finance.amount(100, 99_999);
            let (whole, fraction) = text.split_once('.').unwrap();
            assert!(!whole.is_empty() && fraction.len() == 2, "{text}");
        }
    }

    #[test]
    fn currencies_follow_locale() {
        assert_eq!(home_currency("en_US"), ("USD", "US Dollar"));
        assert_eq!(home_currency("id_ID"), ("IDR", "Indonesian Rupiah"));
        let mut rng = DeterministicRng::from_seed(5);
        let mut idr_seen = 0;
        for _ in 0..1_000 {
            let (code, name) = currency_for(&mut rng, "id_ID");
            assert!(CURRENCIES.contains(&(code, name)), "{code} {name}");
            if code == "IDR" {
                idr_seen += 1;
            }
        }
        // Home currency dominates (7 in 10 by construction).
        assert!(idr_seen > 500, "IDR seen only {idr_seen} times");
        let mut finance = Finance::new(&mut rng, Locale::default());
        for _ in 0..100 {
            let code = finance.currency_code();
            assert_eq!(code.len(), 3, "{code}");
            assert!(code.chars().all(|c| c.is_ascii_uppercase()), "{code}");
            assert_ne!(finance.currency_name(), "");
        }
    }

    #[test]
    fn card_and_address_formats() {
        let mut rng = DeterministicRng::from_seed(21);
        let mut finance = Finance::new(&mut rng, Locale::default());
        for _ in 0..200 {
            let cvv = finance.cvv();
            assert_eq!(cvv.len(), 3, "{cvv}");
            assert!(cvv.chars().all(|c| c.is_ascii_digit()), "{cvv}");

            let expiry = finance.card_expiry();
            let (month, year) = expiry.split_once('/').unwrap();
            let month: u32 = month.parse().unwrap();
            let year: u32 = year.parse().unwrap();
            assert!((1..=12).contains(&month), "{expiry}");
            assert!((27..=32).contains(&year), "{expiry}");

            let bitcoin = finance.bitcoin_address();
            assert!(
                bitcoin.starts_with('1') || bitcoin.starts_with('3') || bitcoin.starts_with("bc1q"),
                "{bitcoin}"
            );
            assert!((34..=42).contains(&bitcoin.len()), "{bitcoin}");

            let ethereum = finance.ethereum_address();
            assert_eq!(ethereum.len(), 42, "{ethereum}");
            assert!(ethereum.starts_with("0x"), "{ethereum}");
            assert!(
                ethereum[2..]
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "{ethereum}"
            );

            let bic = finance.swift_bic();
            assert!(bic.len() == 8 || bic.len() == 11, "{bic}");
            assert!(bic[..4].chars().all(|c| c.is_ascii_uppercase()), "{bic}");
            assert_ne!(finance.card_type(), "");
        }
        // Indonesian BICs carry the ID country code.
        for _ in 0..100 {
            let bic = swift_bic_for(&mut rng, "id_ID");
            assert_eq!(&bic[4..6], "ID", "{bic}");
        }
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut rng_a = DeterministicRng::from_seed(99);
        let mut rng_b = DeterministicRng::from_seed(99);
        let mut a = Finance::new(&mut rng_a, Locale::default());
        let mut b = Finance::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.credit_card_number(), b.credit_card_number());
            assert_eq!(a.iban(), b.iban());
            assert_eq!(a.routing_number(), b.routing_number());
            assert_eq!(a.amount(0, 100_000), b.amount(0, 100_000));
        }
    }
}
