//! Date and time generation: calendar dates, times of day, birthdates,
//! timestamps, locale month/weekday names, time zones, and cron
//! expressions.
//!
//! The core is `no_std` and has no clock, so nothing here reads the
//! current time. Age-related methods are relative to the fixed
//! [`REFERENCE_YEAR`] (2026); that keeps seeded output identical on
//! every platform, in every binding, and on every day it is run.
//! Generated dates are always valid calendar dates, including leap
//! years (Gregorian rules: divisible by 4, except centuries not
//! divisible by 400).

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;
use core::fmt;

/// Fixed reference year for [`DateTime::birthdate`] and
/// [`DateTime::age`]. There is no clock in the core, so "now" is
/// defined as this year by specification; changing it is a breaking
/// change for seeded output.
pub const REFERENCE_YEAR: i32 = 2026;

/// Month names for the default (`en_US`) locale, January first.
const EN_MONTHS: &[&str] = &[
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Month abbreviations for the default (`en_US`) locale.
const EN_MONTH_ABBR: &[&str] = &[
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Month names for `id_ID`, January first.
const ID_MONTHS: &[&str] = &[
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

/// Month abbreviations for `id_ID`.
const ID_MONTH_ABBR: &[&str] = &[
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];

/// Weekday names for the default (`en_US`) locale, Monday first.
const EN_WEEKDAYS: &[&str] = &[
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Weekday abbreviations for the default (`en_US`) locale.
const EN_WEEKDAY_ABBR: &[&str] = &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Weekday names for `id_ID`, Monday first.
const ID_WEEKDAYS: &[&str] = &[
    "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
];

/// Weekday abbreviations for `id_ID`.
const ID_WEEKDAY_ABBR: &[&str] = &["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

/// Curated IANA time zone names for the default (`en_US`) locale.
const EN_TIMEZONES: &[&str] = &[
    "America/New_York",
    "America/Chicago",
    "America/Denver",
    "America/Los_Angeles",
    "America/Anchorage",
    "Pacific/Honolulu",
    "Europe/London",
    "Europe/Paris",
    "Asia/Tokyo",
    "Australia/Sydney",
    "UTC",
];

/// Curated IANA time zone names for `id_ID` (all three Indonesian
/// time zones).
const ID_TIMEZONES: &[&str] = &[
    "Asia/Jakarta",
    "Asia/Pontianak",
    "Asia/Makassar",
    "Asia/Jayapura",
];

/// Whether `year` is a leap year under Gregorian rules.
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Number of days in `month` (1..=12) of `year`, leap-year aware.
/// Returns 0 for a month outside 1..=12.
#[must_use]
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Days from 1970-01-01 to `date` (Howard Hinnant's
/// `days_from_civil` algorithm, integer arithmetic only).
fn days_from_epoch(date: Date) -> i64 {
    let year = if date.month <= 2 {
        i64::from(date.year) - 1
    } else {
        i64::from(date.year)
    };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400; // [0, 399]
    let month = i64::from(date.month);
    let shifted_month = if month > 2 { month - 3 } else { month + 9 }; // Mar=0 .. Feb=11
    let day_of_year = (153 * shifted_month + 2) / 5 + i64::from(date.day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// A calendar date. Dates produced by this module are always valid
/// (see [`Date::is_valid`]); the fields are public so callers can also
/// construct their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// Year, e.g. 2026.
    pub year: i32,
    /// Month, 1..=12.
    pub month: u8,
    /// Day of month, 1..=31 depending on month and year.
    pub day: u8,
}

impl Date {
    /// Construct a date from parts. No validation is performed; use
    /// [`Date::is_valid`] to check.
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    /// Whether this is a real calendar date (month in 1..=12 and day
    /// within that month of that year, leap years included).
    #[must_use]
    pub const fn is_valid(self) -> bool {
        self.day >= 1 && self.day <= days_in_month(self.year, self.month)
    }

    /// ISO 8601 date string, `YYYY-MM-DD` (zero-padded).
    #[must_use]
    pub fn to_string_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl fmt::Display for Date {
    /// Same as [`Date::to_string_iso`]: `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A time of day (24-hour clock).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
    /// Hour, 0..=23.
    pub hour: u8,
    /// Minute, 0..=59.
    pub minute: u8,
    /// Second, 0..=59.
    pub second: u8,
}

impl Time {
    /// Construct a time from parts. No validation is performed.
    #[must_use]
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self {
            hour,
            minute,
            second,
        }
    }

    /// ISO 8601 time string, `HH:MM:SS` (zero-padded, 24-hour).
    #[must_use]
    pub fn to_string_iso(self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

impl fmt::Display for Time {
    /// Same as [`Time::to_string_iso`]: `HH:MM:SS`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

/// Date/time generator. Obtain via the `Faker` accessor for this
/// module.
#[derive(Debug)]
pub struct DateTime<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> DateTime<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Number of days in `month` (1..=12) of `year`, leap-year aware.
    /// Same as the free [`days_in_month`] function.
    #[must_use]
    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        days_in_month(year, month)
    }

    /// Random valid calendar date with year in
    /// `start_year..=end_year` (swapped if reversed). Month and day
    /// are uniform within the chosen year/month, so February 29 only
    /// occurs in leap years.
    #[must_use]
    pub fn date_between(&mut self, start_year: i32, end_year: i32) -> Date {
        let (lo, hi) = if start_year <= end_year {
            (start_year, end_year)
        } else {
            (end_year, start_year)
        };
        // Span computed in i64 so the full i32 year range cannot
        // overflow; the offset fits in u64 for any i32 year pair.
        #[allow(clippy::cast_sign_loss)]
        let span = (i64::from(hi) - i64::from(lo) + 1) as u64;
        let offset = i64::try_from(self.rng.next_below(span)).unwrap_or(0);
        let year = i32::try_from(i64::from(lo) + offset).unwrap_or(lo);
        let month = 1 + u8::try_from(self.rng.next_below(12)).unwrap_or(0);
        let days = u64::from(days_in_month(year, month));
        let day = 1 + u8::try_from(self.rng.next_below(days)).unwrap_or(0);
        Date { year, month, day }
    }

    /// Random valid calendar date with year in 1970..=2030.
    #[must_use]
    pub fn date(&mut self) -> Date {
        self.date_between(1970, 2030)
    }

    /// Random birthdate whose age at the fixed [`REFERENCE_YEAR`]
    /// (2026) is in `min_age..=max_age`. Ages are clamped to
    /// 0..=150 and swapped if reversed. There is no clock in the
    /// core, so "age" is a plain year difference
    /// (`REFERENCE_YEAR - birth.year`); see [`DateTime::age`].
    #[must_use]
    pub fn birthdate(&mut self, min_age: i32, max_age: i32) -> Date {
        let min_age = min_age.clamp(0, 150);
        let max_age = max_age.clamp(0, 150);
        let (lo, hi) = if min_age <= max_age {
            (min_age, max_age)
        } else {
            (max_age, min_age)
        };
        let span = u64::from(u32::try_from(hi - lo + 1).unwrap_or(1));
        let age = lo + i32::try_from(self.rng.next_below(span)).unwrap_or(0);
        let year = REFERENCE_YEAR - age;
        self.date_between(year, year)
    }

    /// Age of someone born on `birth`, at the fixed
    /// [`REFERENCE_YEAR`] (2026): a plain year difference,
    /// `REFERENCE_YEAR - birth.year`. Month and day are ignored
    /// because the core has no clock and therefore no reference
    /// month/day; this is exactly the definition
    /// [`DateTime::birthdate`] generates against.
    #[must_use]
    #[allow(clippy::unused_self)] // method for API uniformity with birthdate()
    pub fn age(&mut self, birth: Date) -> i32 {
        REFERENCE_YEAR - birth.year
    }

    /// Random time of day (hour 0..=23, minute/second 0..=59).
    #[must_use]
    pub fn time(&mut self) -> Time {
        Time {
            hour: u8::try_from(self.rng.next_below(24)).unwrap_or(0),
            minute: u8::try_from(self.rng.next_below(60)).unwrap_or(0),
            second: u8::try_from(self.rng.next_below(60)).unwrap_or(0),
        }
    }

    /// Random Unix timestamp in seconds, in
    /// `0..=1_924_991_999` (1970-01-01T00:00:00Z through
    /// 2030-12-31T23:59:59Z, matching [`DateTime::date`]).
    #[must_use]
    pub fn timestamp(&mut self) -> i64 {
        let date = self.date();
        let time = self.time();
        days_from_epoch(date) * 86_400
            + i64::from(time.hour) * 3_600
            + i64::from(time.minute) * 60
            + i64::from(time.second)
    }

    /// Random ISO 8601 UTC datetime string,
    /// `YYYY-MM-DDTHH:MM:SSZ`, with year in 1970..=2030.
    #[must_use]
    pub fn datetime_iso(&mut self) -> String {
        let date = self.date();
        let time = self.time();
        format!("{date}T{time}Z")
    }

    /// Random month name in this locale (`January`..`December`, or
    /// `Januari`..`Desember` for `id_ID`).
    #[must_use]
    pub fn month_name(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_MONTHS),
            _ => pick(self.rng, EN_MONTHS),
        }
    }

    /// Random month abbreviation in this locale (`Jan`..`Dec`, with
    /// `Mei`/`Agu`/`Okt`/`Des` for `id_ID`).
    #[must_use]
    pub fn month_abbr(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_MONTH_ABBR),
            _ => pick(self.rng, EN_MONTH_ABBR),
        }
    }

    /// Random weekday name in this locale (`Monday`..`Sunday`, or
    /// `Senin`..`Minggu` for `id_ID`).
    #[must_use]
    pub fn weekday_name(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_WEEKDAYS),
            _ => pick(self.rng, EN_WEEKDAYS),
        }
    }

    /// Random weekday abbreviation in this locale (`Mon`..`Sun`, or
    /// `Sen`..`Min` for `id_ID`).
    #[must_use]
    pub fn weekday_abbr(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_WEEKDAY_ABBR),
            _ => pick(self.rng, EN_WEEKDAY_ABBR),
        }
    }

    /// Random curated IANA time zone name for this locale, e.g.
    /// `America/New_York` or `Asia/Jakarta`.
    #[must_use]
    pub fn timezone(&mut self) -> &'static str {
        match self.locale.code() {
            "id_ID" => pick(self.rng, ID_TIMEZONES),
            _ => pick(self.rng, EN_TIMEZONES),
        }
    }

    /// Random duration in seconds, in `0..=604_800` (up to one week).
    #[must_use]
    pub fn duration_seconds(&mut self) -> u64 {
        self.rng.next_below(604_801)
    }

    /// Random simple, valid 5-field cron expression
    /// (`minute hour day-of-month month day-of-week`), e.g.
    /// `30 4 * * *`, `0 9 * * 1`, or `*/15 * * * *`. Every field is
    /// either `*`, an in-range number, or an in-range `*/step`.
    #[must_use]
    pub fn cron_expression(&mut self) -> String {
        let minute = self.rng.next_below(60);
        let hour = self.rng.next_below(24);
        match self.rng.next_below(5) {
            0 => format!("{minute} {hour} * * *"),
            1 => {
                let weekday = self.rng.next_below(7);
                format!("{minute} {hour} * * {weekday}")
            }
            2 => {
                let day = 1 + self.rng.next_below(28);
                format!("{minute} {hour} {day} * *")
            }
            3 => {
                let step = 2 + self.rng.next_below(29); // 2..=30
                format!("*/{step} * * * *")
            }
            _ => {
                let step = 2 + self.rng.next_below(11); // 2..=12
                format!("{minute} */{step} * * *")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn leap_year_rules() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2023));
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2026, 1), 31);
        assert_eq!(days_in_month(2026, 13), 0);
        assert_eq!(DateTime::days_in_month(2024, 2), 29);
    }

    #[test]
    fn generated_dates_are_always_valid() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut dt = DateTime::new(&mut rng, Locale::default());
        for _ in 0..10_000 {
            let date = dt.date_between(1899, 2101);
            assert!(date.is_valid(), "invalid date {date}");
            assert!((1899..=2101).contains(&date.year));
            if date.month == 2 {
                assert!(date.day <= days_in_month(date.year, 2));
            }
        }
        // February in a leap year may reach the 29th, never the 30th.
        for _ in 0..5_000 {
            let date = dt.date_between(2024, 2024);
            assert!(date.is_valid(), "invalid date {date}");
            if date.month == 2 {
                assert!(date.day <= 29);
            }
        }
        // February in a non-leap year never reaches the 29th.
        for _ in 0..5_000 {
            let date = dt.date_between(2023, 2023);
            assert!(date.is_valid(), "invalid date {date}");
            if date.month == 2 {
                assert!(date.day <= 28);
            }
        }
        // Reversed range is swapped, not a panic.
        let date = dt.date_between(2030, 1970);
        assert!((1970..=2030).contains(&date.year));
    }

    #[test]
    fn birthdate_age_range() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut dt = DateTime::new(&mut rng, Locale::default());
        for _ in 0..2_000 {
            let birth = dt.birthdate(18, 65);
            assert!(birth.is_valid(), "invalid birthdate {birth}");
            let age = dt.age(birth);
            assert!((18..=65).contains(&age), "age {age} out of range");
        }
        for _ in 0..100 {
            let birth = dt.birthdate(30, 30);
            assert_eq!(dt.age(birth), 30);
            assert_eq!(birth.year, REFERENCE_YEAR - 30);
        }
        assert_eq!(dt.age(Date::new(2000, 6, 15)), REFERENCE_YEAR - 2000);
    }

    #[test]
    fn iso_formats() {
        assert_eq!(Date::new(2026, 1, 5).to_string_iso(), "2026-01-05");
        assert_eq!(Time::new(1, 2, 3).to_string_iso(), "01:02:03");

        let mut rng = DeterministicRng::from_seed(99);
        let mut dt = DateTime::new(&mut rng, Locale::default());
        for _ in 0..1_000 {
            let date = dt.date();
            let iso = date.to_string_iso();
            assert_eq!(iso.len(), 10);
            assert_eq!(&iso[4..5], "-");
            assert_eq!(&iso[7..8], "-");
            assert!(iso.chars().enumerate().all(|(i, c)| {
                if i == 4 || i == 7 {
                    c == '-'
                } else {
                    c.is_ascii_digit()
                }
            }));

            let time = dt.time();
            assert!(time.hour <= 23 && time.minute <= 59 && time.second <= 59);
            let iso = time.to_string_iso();
            assert_eq!(iso.len(), 8);
            assert_eq!(&iso[2..3], ":");
            assert_eq!(&iso[5..6], ":");

            let stamp = dt.timestamp();
            assert!((0..=1_924_991_999).contains(&stamp), "timestamp {stamp}");

            let combined = dt.datetime_iso();
            assert_eq!(combined.len(), 20);
            assert_eq!(&combined[10..11], "T");
            assert!(combined.ends_with('Z'));
        }
    }

    #[test]
    fn names_timezones_and_cron() {
        let mut rng = DeterministicRng::from_seed(3);
        let mut dt = DateTime::new(&mut rng, Locale::default());
        for _ in 0..200 {
            assert_ne!(dt.month_name(), "");
            assert_ne!(dt.month_abbr(), "");
            assert_ne!(dt.weekday_name(), "");
            assert_ne!(dt.weekday_abbr(), "");
            let zone = dt.timezone();
            assert!(zone.contains('/') || zone == "UTC", "timezone {zone}");
            assert!(dt.duration_seconds() <= 604_800);

            let cron = dt.cron_expression();
            assert_eq!(cron.split_whitespace().count(), 5, "cron {cron}");
            assert!(cron.split_whitespace().all(|field| {
                !field.is_empty()
                    && field
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == '*' || c == '/')
            }));
        }
    }
}
