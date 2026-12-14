//! MVP tour: one seeded sample from most modules, both locales.

use unifake::{Faker, Gender, Locale};

fn tour(locale: Locale) {
    let mut f = Faker::with_locale(42, locale);
    println!("== {} ==", locale.code());
    println!("person:  {}", f.person().name(Gender::Female).full_name());
    println!("address: {}", f.address().full_address());
    println!("email:   {}", f.internet().email());
    println!("phone:   {}", f.phone().phone_number());
    println!(
        "company: {} ({})",
        f.company().company_name(),
        f.company().job_title()
    );
    println!("iban:    {}", f.finance().iban());
    println!("card:    {}", f.finance().credit_card_number());
    println!(
        "product: {} @ {}",
        f.commerce().product_name(),
        f.commerce().price(100, 99_900)
    );
    println!("date:    {}", f.datetime().date().to_string_iso());
    println!("text:    {}", f.text().sentence(6));
    println!("uuid:    {}", f.string_id().uuid());
    println!(
        "color:   {} {}",
        f.color().color_name(),
        f.color().hex_color()
    );
    println!("animal:  {} / {}", f.animal().animal(), f.food().dish());
    println!("vehicle: {}", f.vehicle().vehicle());
    println!("book:    {}", f.book().title());
    println!(
        "random:  {} {:.3} {}",
        f.random().int_range(1, 100),
        f.random().normal(50.0, 10.0),
        f.random().pattern("##-??")
    );
    let shard = f
        .person()
        .unique_names_shard(42, Gender::Male, 0, 10)
        .unwrap();
    println!("shard 0/10 male unique names: {}", shard.len());
}

fn main() {
    for locale in Locale::all() {
        tour(*locale);
    }
}
