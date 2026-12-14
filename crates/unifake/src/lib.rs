//! # unifake
//!
//! Deterministic fake-data generation with guaranteed-unique batches.
//!
//! `unifake` is the Rust core of a multi-language faker library. The same
//! seed produces the same output in every binding (Rust, Python,
//! Node/Bun, Go, ...) for a given unifake version. See
//! `docs/DETERMINISM.md` in the repository for the exact guarantee.
//!
//! ## Quick start
//!
//! ```rust
//! use unifake::{Faker, Gender};
//!
//! let mut faker = Faker::new(42);
//! let name = faker.person().name(Gender::Female);
//! println!("{}", name.full_name());
//!
//! // A full-capacity batch whose first, middle, and last names are
//! // each unique and never overlap across columns (pools are
//! // disjoint; capacity is 3,000 per gender for en_US and id_ID).
//! let capacity = faker.person().unique_capacity(Gender::Male);
//! let batch = faker.person().unique_names(Gender::Male, capacity).unwrap();
//! assert_eq!(batch.len(), capacity);
//! ```
//!
//! ## Modules
//!
//! Person, address, internet, phone, company, finance, commerce,
//! datetime, text, string/ID, color, geo, schema, random, plus
//! phase-2 breadth: animal, food, vehicle, sports, book, music,
//! education, health, hardware, cloud, git, hacker, misc, log.
//! Each is a sibling module behind a `Faker` accessor; see
//! `docs/ADDING_A_MODULE.md` and `docs/ROADMAP.md`.

#![no_std]

extern crate alloc;

pub mod address;
pub mod animal;
pub mod book;
pub mod cloud;
pub mod color;
pub mod commerce;
pub mod company;
pub mod datetime;
pub mod education;
pub mod error;
pub mod finance;
pub mod food;
pub mod geo;
pub mod git;
pub mod hacker;
pub mod hardware;
pub mod health;
pub mod internet;
pub mod locale;
pub mod log;
pub mod misc;
pub mod music;
pub mod person;
pub mod phone;
pub mod random;
pub mod rng;
pub mod schema;
pub mod sports;
pub mod string_id;
pub mod text;
pub mod vehicle;

pub(crate) mod util;

mod data;
mod gender;

pub use address::{Address, AddressRecord};
#[cfg(feature = "id-address-full")]
pub use address::{IndonesianAddress, IndonesianArea, IndonesianVillageKind};
pub use color::{Color, Hsl, Rgb};
pub use datetime::{Date, DateTime, Time};
pub use error::Error;
pub use gender::Gender;
pub use geo::{CountryInfo, Element, Geo, Language};
pub use locale::Locale;
pub use person::{Person, PersonName};
pub use rng::DeterministicRng;
pub use schema::{FieldKind, FieldSpec, Record, Schema, TableSpec, Value};

use person::Person as PersonModule;

/// Entry point for all generators.
///
/// A `Faker` owns a deterministic RNG and a locale. It holds no global
/// state: two instances with the same seed and locale always produce the
/// same sequence, in every language binding.
#[derive(Debug, Clone)]
pub struct Faker {
    rng: DeterministicRng,
    locale: Locale,
}

impl Faker {
    /// Create a faker for the default locale (`en_US`) with `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_locale(seed, Locale::default())
    }

    /// Create a faker for `locale` with `seed`.
    #[must_use]
    pub fn with_locale(seed: u64, locale: Locale) -> Self {
        Self {
            rng: DeterministicRng::from_seed(seed),
            locale,
        }
    }

    /// Reset the RNG to `seed`, restarting the deterministic sequence.
    pub fn seed(&mut self, seed: u64) {
        self.rng = DeterministicRng::from_seed(seed);
    }

    /// The locale this faker generates data for.
    #[must_use]
    pub fn locale(&self) -> Locale {
        self.locale
    }

    /// Switch locale. The RNG sequence continues; call [`Faker::seed`]
    /// afterwards if you need a reproducible sequence for the new locale.
    pub fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }

    /// Person/name generator. See [`person::Person`].
    pub fn person(&mut self) -> PersonModule<'_> {
        PersonModule::new(&mut self.rng, self.locale)
    }

    /// Address generator. See [`address::Address`].
    pub fn address(&mut self) -> address::Address<'_> {
        address::Address::new(&mut self.rng, self.locale)
    }

    /// Animal generator. See [`animal::Animal`].
    pub fn animal(&mut self) -> animal::Animal<'_> {
        animal::Animal::new(&mut self.rng, self.locale)
    }

    /// Book generator. See [`book::Book`].
    pub fn book(&mut self) -> book::Book<'_> {
        book::Book::new(&mut self.rng, self.locale)
    }

    /// Cloud generator. See [`cloud::Cloud`].
    pub fn cloud(&mut self) -> cloud::Cloud<'_> {
        cloud::Cloud::new(&mut self.rng, self.locale)
    }

    /// Color generator. See [`color::Color`].
    pub fn color(&mut self) -> color::Color<'_> {
        color::Color::new(&mut self.rng, self.locale)
    }

    /// Commerce generator. See [`commerce::Commerce`].
    pub fn commerce(&mut self) -> commerce::Commerce<'_> {
        commerce::Commerce::new(&mut self.rng, self.locale)
    }

    /// Company generator. See [`company::Company`].
    pub fn company(&mut self) -> company::Company<'_> {
        company::Company::new(&mut self.rng, self.locale)
    }

    /// `DateTime` generator. See [`datetime::DateTime`].
    pub fn datetime(&mut self) -> datetime::DateTime<'_> {
        datetime::DateTime::new(&mut self.rng, self.locale)
    }

    /// Education generator. See [`education::Education`].
    pub fn education(&mut self) -> education::Education<'_> {
        education::Education::new(&mut self.rng, self.locale)
    }

    /// Finance generator. See [`finance::Finance`].
    pub fn finance(&mut self) -> finance::Finance<'_> {
        finance::Finance::new(&mut self.rng, self.locale)
    }

    /// Food generator. See [`food::Food`].
    pub fn food(&mut self) -> food::Food<'_> {
        food::Food::new(&mut self.rng, self.locale)
    }

    /// Geo generator. See [`geo::Geo`].
    pub fn geo(&mut self) -> geo::Geo<'_> {
        geo::Geo::new(&mut self.rng, self.locale)
    }

    /// Git generator. See [`git::Git`].
    pub fn git(&mut self) -> git::Git<'_> {
        git::Git::new(&mut self.rng, self.locale)
    }

    /// Hacker generator. See [`hacker::Hacker`].
    pub fn hacker(&mut self) -> hacker::Hacker<'_> {
        hacker::Hacker::new(&mut self.rng, self.locale)
    }

    /// Hardware generator. See [`hardware::Hardware`].
    pub fn hardware(&mut self) -> hardware::Hardware<'_> {
        hardware::Hardware::new(&mut self.rng, self.locale)
    }

    /// Health generator. See [`health::Health`].
    pub fn health(&mut self) -> health::Health<'_> {
        health::Health::new(&mut self.rng, self.locale)
    }

    /// Internet generator. See [`internet::Internet`].
    pub fn internet(&mut self) -> internet::Internet<'_> {
        internet::Internet::new(&mut self.rng, self.locale)
    }

    /// Log generator. See [`log::Log`].
    pub fn log(&mut self) -> log::Log<'_> {
        log::Log::new(&mut self.rng, self.locale)
    }

    /// Misc generator. See [`misc::Misc`].
    pub fn misc(&mut self) -> misc::Misc<'_> {
        misc::Misc::new(&mut self.rng, self.locale)
    }

    /// Music generator. See [`music::Music`].
    pub fn music(&mut self) -> music::Music<'_> {
        music::Music::new(&mut self.rng, self.locale)
    }

    /// Phone generator. See [`phone::Phone`].
    pub fn phone(&mut self) -> phone::Phone<'_> {
        phone::Phone::new(&mut self.rng, self.locale)
    }

    /// Schema generator. See [`schema::Schema`].
    pub fn schema(&mut self) -> schema::Schema<'_> {
        schema::Schema::new(&mut self.rng, self.locale)
    }

    /// Sports generator. See [`sports::Sports`].
    pub fn sports(&mut self) -> sports::Sports<'_> {
        sports::Sports::new(&mut self.rng, self.locale)
    }

    /// `StringId` generator. See [`string_id::StringId`].
    pub fn string_id(&mut self) -> string_id::StringId<'_> {
        string_id::StringId::new(&mut self.rng, self.locale)
    }

    /// Text generator. See [`text::Text`].
    pub fn text(&mut self) -> text::Text<'_> {
        text::Text::new(&mut self.rng, self.locale)
    }

    /// Vehicle generator. See [`vehicle::Vehicle`].
    pub fn vehicle(&mut self) -> vehicle::Vehicle<'_> {
        vehicle::Vehicle::new(&mut self.rng, self.locale)
    }

    /// Core random primitives. See [`random::Random`].
    pub fn random(&mut self) -> random::Random<'_> {
        random::Random::new(&mut self.rng, self.locale)
    }
}

impl Default for Faker {
    /// Deterministic default: seed `0`, locale `en_US`.
    /// Prefer [`Faker::new`] with an explicit seed in tests.
    fn default() -> Self {
        Self::new(0)
    }
}
