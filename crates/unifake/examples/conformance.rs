//! Prints the conformance vectors as JSON.
//! `cargo run -p unifake --example conformance > conformance/vectors.json`
//! Every binding's test suite must reproduce these exactly.
use unifake::{Faker, Gender};

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn main() {
    let mut faker = Faker::new(42);
    let male_first_5 = faker.person().names(Gender::Male, 5);
    let mut faker = Faker::new(42);
    let female_unique_first_5 = faker.person().unique_names(Gender::Female, 5).unwrap();

    // Module samples: fresh Faker(42), calls in exactly this order.
    let mut f = Faker::new(42);
    let address = f.address().full_address();
    let email = f.internet().email();
    let username = f.internet().username();
    let phone = f.phone().phone_number();
    let company = f.company().company_name();
    let job = f.company().job_title();
    let iban = f.finance().iban();
    let card = f.finance().credit_card_number();
    let product = f.commerce().product_name();
    let date = f.datetime().date().to_string_iso();
    let sentence = f.text().sentence(5);
    let uuid = f.string_id().uuid();
    let color = f.color().hex_color();
    let animal = f.animal().animal().to_string();
    let dish = f.food().dish().to_string();

    println!("{{");
    println!("  \"version\": \"{}\",", env!("CARGO_PKG_VERSION"));
    println!("  \"locale\": \"en_US\",");
    println!("  \"seed\": 42,");
    for (label, names) in [
        ("male_names_first_5", &male_first_5),
        ("female_unique_names_first_5", &female_unique_first_5),
    ] {
        println!("  \"{label}\": [");
        for (i, n) in names.iter().enumerate() {
            let comma = if i + 1 < names.len() { "," } else { "" };
            println!(
                "    {{\"first_name\": \"{}\", \"middle_name\": \"{}\", \"last_name\": \"{}\"}}{}",
                n.first_name, n.middle_name, n.last_name, comma
            );
        }
        println!("  ],");
    }
    println!("  \"module_samples_seed_42\": {{");
    for (i, (k, v)) in [
        ("address", &address),
        ("email", &email),
        ("username", &username),
        ("phone", &phone),
        ("company", &company),
        ("job_title", &job),
        ("iban", &iban),
        ("credit_card", &card),
        ("product", &product),
        ("date", &date),
        ("sentence", &sentence),
        ("uuid", &uuid),
        ("color", &color),
        ("animal", &animal),
        ("dish", &dish),
    ]
    .iter()
    .enumerate()
    {
        let comma = if i + 1 < 15 { "," } else { "" };
        println!("    \"{k}\": \"{}\"{}", esc(v), comma);
    }
    println!("  }}");
    println!("}}");
}
