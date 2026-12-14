//! The uniqueness contract, tested at full `en_US` scale.
//! This mirrors the dataset audit: 3,000 FN + 3,000 MN + 3,000 LN per
//! gender, 9,000 per gender, 18,000 total, zero duplicates anywhere.

#![cfg(feature = "locale-en-us")]

use std::collections::HashSet;
use unifake::{Faker, Gender};

#[test]
fn unique_names_full_capacity_both_genders_disjoint() {
    let mut faker = Faker::new(42);
    let male = faker.person().unique_names(Gender::Male, 3_000).unwrap();
    let female = faker.person().unique_names(Gender::Female, 3_000).unwrap();

    for batch in [&male, &female] {
        let picks: [fn(&unifake::PersonName) -> &String; 3] =
            [|n| &n.first_name, |n| &n.middle_name, |n| &n.last_name];
        for pick in picks {
            let column: HashSet<_> = batch.iter().map(|n| pick(n).to_lowercase()).collect();
            assert_eq!(column.len(), 3_000);
        }
    }

    let all: HashSet<String> = male
        .iter()
        .chain(female.iter())
        .flat_map(|n| [&n.first_name, &n.middle_name, &n.last_name])
        .map(|s| s.to_lowercase())
        .collect();
    assert_eq!(all.len(), 18_000, "every name entry must be unique");

    let full: HashSet<String> = male
        .iter()
        .chain(female.iter())
        .map(unifake::PersonName::full_name)
        .collect();
    assert_eq!(full.len(), 6_000);
}

#[test]
fn unique_names_beyond_capacity_errors() {
    let mut faker = Faker::new(1);
    let err = faker
        .person()
        .unique_names(Gender::Male, 3_001)
        .unwrap_err();
    assert!(matches!(err, unifake::Error::PoolExhausted { .. }));
}

#[test]
fn same_seed_same_names() {
    let mut a = Faker::new(123);
    let mut b = Faker::new(123);
    assert_eq!(
        a.person().names(Gender::Female, 100),
        b.person().names(Gender::Female, 100)
    );
    assert_eq!(
        a.person().unique_names(Gender::Male, 500).unwrap(),
        b.person().unique_names(Gender::Male, 500).unwrap()
    );
}

#[test]
fn capacity_is_3000_for_en_us() {
    let mut faker = Faker::new(0);
    assert_eq!(faker.person().unique_capacity(Gender::Male), 3_000);
    assert_eq!(faker.person().unique_capacity(Gender::Female), 3_000);
}
