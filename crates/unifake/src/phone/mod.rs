//! Phone module: phone/mobile/landline numbers, E.164 numbers,
//! extensions, and IMEIs, per locale.
//!
//! `en_US` numbers always use the reserved fictional range
//! `555-0100`..=`555-0199`, so they can never belong to a real
//! subscriber. `id_ID` numbers use plausible Indonesian mobile
//! (`+62 8xx`) and landline area-code shapes; they are randomly
//! generated and are not checked against real allocations.
//!
//! Supported locales: `en_US` and `id_ID`. Any other locale falls
//! back to the `en_US` formats.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::{digits, pick};
use alloc::format;
use alloc::string::String;

/// Phone-number generator. Obtain via the faker's phone accessor.
#[derive(Debug)]
pub struct Phone<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Phone<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    fn is_indonesian(&self) -> bool {
        self.locale.code() == "id_ID"
    }

    /// North American area code: first digit `2..=9`, then any digits.
    fn us_area_code(&mut self) -> String {
        format!("{}{}", 2 + self.rng.next_below(8), digits(self.rng, 2))
    }

    /// Reserved fictional US number: `+1-XXX-555-01XX`.
    fn us_number(&mut self) -> String {
        format!("+1-{}-555-01{}", self.us_area_code(), digits(self.rng, 2))
    }

    /// Indonesian mobile number: `+62 8XX-XXXX-XXXX`.
    fn id_mobile(&mut self) -> String {
        format!(
            "+62 8{}-{}-{}",
            digits(self.rng, 2),
            digits(self.rng, 4),
            digits(self.rng, 4)
        )
    }

    /// Phone number in the locale's usual format: `+1-XXX-555-01XX`
    /// for `en_US`, `+62 8XX-XXXX-XXXX` for `id_ID`.
    pub fn phone_number(&mut self) -> String {
        if self.is_indonesian() {
            self.id_mobile()
        } else {
            self.us_number()
        }
    }

    /// Mobile (cell) number. Same shape as [`Phone::phone_number`] in
    /// both supported locales (the US does not distinguish mobile
    /// numbering ranges).
    pub fn mobile_number(&mut self) -> String {
        self.phone_number()
    }

    /// Landline number: `+1-XXX-555-01XX` for `en_US`;
    /// `+62 <area>-XXXX-XXXX` with a real Indonesian area code
    /// (21 Jakarta, 22 Bandung, 31 Surabaya, ...) for `id_ID`.
    pub fn landline_number(&mut self) -> String {
        if self.is_indonesian() {
            format!(
                "+62 {}-{}-{}",
                pick(self.rng, ID_AREA_CODES),
                digits(self.rng, 4),
                digits(self.rng, 4)
            )
        } else {
            self.us_number()
        }
    }

    /// E.164 number: `+` followed by digits only, no separators,
    /// e.g. `+12125550147` or `+6281234567890`.
    pub fn e164(&mut self) -> String {
        if self.is_indonesian() {
            format!("+628{}", digits(self.rng, 10))
        } else {
            format!("+1{}55501{}", self.us_area_code(), digits(self.rng, 2))
        }
    }

    /// PBX extension: 3 to 5 digits.
    pub fn extension(&mut self) -> String {
        let len = match self.rng.next_below(3) {
            0 => 3,
            1 => 4,
            _ => 5,
        };
        digits(self.rng, len)
    }

    /// IMEI: 15 digits whose last digit is a valid Luhn check digit
    /// over the first 14.
    pub fn imei(&mut self) -> String {
        // "35" is a common reporting-body prefix; the rest is random.
        let payload = format!("35{}", digits(self.rng, 12));
        format!("{}{}", payload, luhn_check_digit(&payload))
    }
}

/// Indonesian landline area codes (without the leading `0`):
/// Jakarta, Bandung, Surabaya, Medan, Semarang, Yogyakarta,
/// Makassar, Bogor.
const ID_AREA_CODES: &[&str] = &["21", "22", "31", "61", "24", "274", "411", "251"];

/// Luhn check digit for a string of decimal digits: the digit that,
/// appended to `payload`, makes the whole string pass the Luhn check.
fn luhn_check_digit(payload: &str) -> u32 {
    let mut sum: u32 = 0;
    // In the finished number the rightmost payload digit sits
    // immediately left of the check digit, so it is the first one
    // doubled.
    for (i, c) in payload.chars().rev().enumerate() {
        let mut digit = c.to_digit(10).unwrap_or(0);
        if i % 2 == 0 {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        sum += digit;
    }
    (10 - (sum % 10)) % 10
}

#[cfg(test)]
mod tests {
    use super::{luhn_check_digit, Phone};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    fn generator(seed: u64) -> (DeterministicRng, Locale) {
        (DeterministicRng::from_seed(seed), Locale::default())
    }

    /// Standard Luhn validation over a full digit string.
    fn luhn_valid(number: &str) -> bool {
        let mut sum: u32 = 0;
        for (i, c) in number.chars().rev().enumerate() {
            let mut digit = c.to_digit(10).unwrap_or(0);
            if i % 2 == 1 {
                digit *= 2;
                if digit > 9 {
                    digit -= 9;
                }
            }
            sum += digit;
        }
        sum % 10 == 0
    }

    #[test]
    fn imei_is_15_digits_with_valid_luhn() {
        let (mut rng, locale) = generator(42);
        let mut phone = Phone::new(&mut rng, locale);
        for _ in 0..100 {
            let imei = phone.imei();
            assert_eq!(imei.len(), 15);
            assert!(imei.chars().all(|c| c.is_ascii_digit()));
            assert!(luhn_valid(&imei), "imei {imei}");
        }
    }

    #[test]
    fn luhn_check_digit_known_value() {
        // Classic example payload: check digit is 3.
        assert_eq!(luhn_check_digit("7992739871"), 3);
        assert!(luhn_valid("79927398713"));
    }

    #[test]
    fn numbers_have_country_prefix() {
        let (mut rng, locale) = generator(7);
        let mut phone = Phone::new(&mut rng, locale);
        for _ in 0..50 {
            assert!(phone.phone_number().starts_with('+'));
            assert!(phone.mobile_number().starts_with('+'));
            assert!(phone.landline_number().starts_with('+'));
        }
    }

    #[test]
    fn e164_is_plus_and_digits_only() {
        let (mut rng, locale) = generator(1);
        let mut phone = Phone::new(&mut rng, locale);
        for _ in 0..50 {
            let number = phone.e164();
            assert!(number.starts_with('+'));
            assert!(number[1..].chars().all(|c| c.is_ascii_digit()));
            assert!((8..=15).contains(&(number.len() - 1)));
        }
    }

    #[test]
    fn extension_is_3_to_5_digits() {
        let (mut rng, locale) = generator(3);
        let mut phone = Phone::new(&mut rng, locale);
        for _ in 0..50 {
            let ext = phone.extension();
            assert!((3..=5).contains(&ext.len()));
            assert!(ext.chars().all(|c| c.is_ascii_digit()));
        }
    }

    #[test]
    fn same_seed_same_number() {
        let (mut rng_a, locale) = generator(99);
        let (mut rng_b, _) = generator(99);
        let a = Phone::new(&mut rng_a, locale).phone_number();
        let b = Phone::new(&mut rng_b, locale).phone_number();
        assert_eq!(a, b);
    }
}
