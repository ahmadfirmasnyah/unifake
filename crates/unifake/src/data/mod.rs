//! Embedded locale data.
//!
//! Source of truth is `data/locales/<code>/` at the repository root
//! (human-editable, one name per line, with a `PROVENANCE.md` per
//! locale). `cargo xtask sync-data` copies those files into
//! `crates/unifake/data/` so the published crate is self-contained;
//! `cargo xtask validate-data` proves counts and uniqueness.
//! Do not edit the copies under `crates/unifake/data/` by hand.

use crate::gender::Gender;
use crate::locale::Locale;

/// The six name pools of a locale. Pools are disjoint by construction
/// and validation: no name appears in two pools of the same locale,
/// which is what makes unique batches disjoint across columns.
pub(crate) struct NamePools {
    pub first_male: &'static str,
    pub middle_male: &'static str,
    pub last_male: &'static str,
    pub first_female: &'static str,
    pub middle_female: &'static str,
    pub last_female: &'static str,
}

impl NamePools {
    /// Raw newline-separated pool text for one name part.
    pub fn pool(&self, part: NamePart, gender: Gender) -> &'static str {
        match (part, gender) {
            (NamePart::First, Gender::Male) => self.first_male,
            (NamePart::Middle, Gender::Male) => self.middle_male,
            (NamePart::Last, Gender::Male) => self.last_male,
            (NamePart::First, Gender::Female) => self.first_female,
            (NamePart::Middle, Gender::Female) => self.middle_female,
            (NamePart::Last, Gender::Female) => self.last_female,
        }
    }
}

/// Which part of a person's name a pool holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NamePart {
    First,
    Middle,
    Last,
}

impl NamePart {
    pub fn label(self) -> &'static str {
        match self {
            Self::First => "first names",
            Self::Middle => "middle names",
            Self::Last => "last names",
        }
    }
}

/// Name pools for `locale`. Infallible: a `Locale` variant only
/// exists when its data feature is compiled in.
pub(crate) fn name_pools(locale: Locale) -> NamePools {
    match locale {
        #[cfg(feature = "locale-en-us")]
        Locale::EnUs => NamePools {
            first_male: include_str!("../../data/en_US/first_male.txt"),
            middle_male: include_str!("../../data/en_US/middle_male.txt"),
            last_male: include_str!("../../data/en_US/last_male.txt"),
            first_female: include_str!("../../data/en_US/first_female.txt"),
            middle_female: include_str!("../../data/en_US/middle_female.txt"),
            last_female: include_str!("../../data/en_US/last_female.txt"),
        },
        #[cfg(feature = "locale-id-id")]
        Locale::IdId => NamePools {
            first_male: include_str!("../../data/id_ID/first_male.txt"),
            middle_male: include_str!("../../data/id_ID/middle_male.txt"),
            last_male: include_str!("../../data/id_ID/last_male.txt"),
            first_female: include_str!("../../data/id_ID/first_female.txt"),
            middle_female: include_str!("../../data/id_ID/middle_female.txt"),
            last_female: include_str!("../../data/id_ID/last_female.txt"),
        },
        #[cfg(feature = "locale-de-de")]
        Locale::DeDe => NamePools {
            first_male: include_str!("../../data/de_DE/first_male.txt"),
            middle_male: include_str!("../../data/de_DE/middle_male.txt"),
            last_male: include_str!("../../data/de_DE/last_male.txt"),
            first_female: include_str!("../../data/de_DE/first_female.txt"),
            middle_female: include_str!("../../data/de_DE/middle_female.txt"),
            last_female: include_str!("../../data/de_DE/last_female.txt"),
        },
        #[cfg(feature = "locale-es-es")]
        Locale::EsEs => NamePools {
            first_male: include_str!("../../data/es_ES/first_male.txt"),
            middle_male: include_str!("../../data/es_ES/middle_male.txt"),
            last_male: include_str!("../../data/es_ES/last_male.txt"),
            first_female: include_str!("../../data/es_ES/first_female.txt"),
            middle_female: include_str!("../../data/es_ES/middle_female.txt"),
            last_female: include_str!("../../data/es_ES/last_female.txt"),
        },
    }
}
