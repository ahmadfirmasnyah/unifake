//! Indonesian (`id_ID`) names: seeded samples and unique capacity.

use unifake::{Faker, Gender, Locale};

fn main() {
    let mut faker = Faker::with_locale(42, Locale::IdId);
    for _ in 0..5 {
        println!("male:   {}", faker.person().name(Gender::Male).full_name());
        println!(
            "female: {}",
            faker.person().name(Gender::Female).full_name()
        );
    }
    println!(
        "unique capacity: male {}, female {}",
        faker.person().unique_capacity(Gender::Male),
        faker.person().unique_capacity(Gender::Female)
    );
}
