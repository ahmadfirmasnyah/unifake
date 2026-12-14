//! Public API contract for opt-in full Indonesian fixtures.

#![cfg(feature = "id-address-full")]

use unifake::{Faker, Locale};

#[test]
fn id_address_is_deterministic_and_formats_explicit_fields() {
    let locale = Locale::from_code("id_ID").unwrap();
    let a = Faker::with_locale(42, locale)
        .address()
        .indonesian_address()
        .unwrap();
    let b = Faker::with_locale(42, locale)
        .address()
        .indonesian_address()
        .unwrap();
    assert_eq!(a, b);
    let display = a.full_address();
    assert!(display.contains("RT ") && display.contains("/RW "));
    assert!(display.contains(a.area.village) && display.contains(a.area.district));
    assert!(display.contains(a.area.province) && display.ends_with("INDONESIA"));
    assert!(display.contains(&format!("{:05}", a.area.postal_code)));
    assert_eq!(a.area.administrative_code().len(), 13);
}

#[cfg(feature = "locale-en-us")]
#[test]
fn missing_locale_does_not_consume_randomness() {
    let en = Locale::from_code("en_US").unwrap();
    let mut with_probe = Faker::with_locale(42, en);
    let mut control = Faker::with_locale(42, en);
    assert!(with_probe.address().indonesian_address().is_none());
    assert_eq!(
        with_probe.address().street_address(),
        control.address().street_address()
    );
}
