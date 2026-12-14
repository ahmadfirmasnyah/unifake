//! Unique batches: `cargo run -p unifake --example unique_batch`
use std::collections::HashSet;
use unifake::{Faker, Gender};

fn main() {
    let mut faker = Faker::new(2026);
    let male = faker.person().unique_names(Gender::Male, 3_000).unwrap();
    let female = faker.person().unique_names(Gender::Female, 3_000).unwrap();

    let entries: HashSet<String> = male
        .iter()
        .chain(female.iter())
        .flat_map(|n| [&n.first_name, &n.middle_name, &n.last_name])
        .map(|s| s.to_lowercase())
        .collect();

    println!("people: {}", male.len() + female.len());
    println!("name entries: {}", (male.len() + female.len()) * 3);
    println!("unique entries: {}", entries.len());
    assert_eq!(entries.len(), 18_000);
}
