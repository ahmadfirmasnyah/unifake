//! Basic usage: `cargo run -p unifake --example basic`
use unifake::{Faker, Gender, Locale};

fn main() {
    let mut faker = Faker::with_locale(42, Locale::EnUs);

    for gender in [Gender::Male, Gender::Female] {
        let name = faker.person().name(gender);
        println!("{:?}: {}", gender, name.full_name());
    }

    // Same seed, same output, every language binding.
    faker.seed(42);
    println!(
        "seeded again: {}",
        faker.person().name(Gender::Male).full_name()
    );
}
