//! The uniqueness contract for the `id_ID` locale, tested at full
//! capacity for both genders: every name entry across all columns
//! and genders must be distinct (case-insensitive).

#![cfg(feature = "locale-id-id")]

use std::collections::HashSet;
use unifake::{Faker, Gender, Locale};

#[test]
fn id_id_unique_names_full_capacity_disjoint() {
    let mut faker = Faker::with_locale(42, Locale::IdId);
    let male_capacity = faker.person().unique_capacity(Gender::Male);
    let female_capacity = faker.person().unique_capacity(Gender::Female);
    assert!(male_capacity > 0);
    assert!(female_capacity > 0);

    let male = faker
        .person()
        .unique_names(Gender::Male, male_capacity)
        .unwrap();
    let female = faker
        .person()
        .unique_names(Gender::Female, female_capacity)
        .unwrap();
    assert_eq!(male.len(), male_capacity);
    assert_eq!(female.len(), female_capacity);

    let mut entries: HashSet<String> = HashSet::new();
    let mut full_names: HashSet<String> = HashSet::new();
    for name in male.iter().chain(female.iter()) {
        for part in [&name.first_name, &name.middle_name, &name.last_name] {
            assert_ne!(part, "");
            assert!(
                entries.insert(part.to_lowercase()),
                "duplicate name entry across pools: {part}"
            );
        }
        assert!(full_names.insert(name.full_name().to_lowercase()));
    }
    assert_eq!(entries.len(), 3 * (male_capacity + female_capacity));
    assert_eq!(full_names.len(), male_capacity + female_capacity);
}

#[test]
fn id_id_beyond_capacity_errors() {
    let mut faker = Faker::with_locale(7, Locale::IdId);
    let capacity = faker.person().unique_capacity(Gender::Female);
    assert!(faker
        .person()
        .unique_names(Gender::Female, capacity + 1)
        .is_err());
}

#[test]
fn id_id_same_seed_same_names() {
    let mut a = Faker::with_locale(123, Locale::IdId);
    let mut b = Faker::with_locale(123, Locale::IdId);
    assert_eq!(
        a.person().unique_names(Gender::Male, 50).unwrap(),
        b.person().unique_names(Gender::Male, 50).unwrap()
    );
}
