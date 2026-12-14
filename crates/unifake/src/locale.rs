//! Supported locales.
//!
//! A locale is a language + country pair (`en_US`, later `id_ID`,
//! `de_DE`, ...). Each locale's data lives in `data/locales/<code>/`
//! in the repository and is compiled in behind a Cargo feature
//! (`locale-en-us`, ...). See `docs/ADDING_A_LOCALE.md`.

use crate::error::{Error, Result};
use alloc::string::ToString;

/// A locale unifake can generate data for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// English (United States). Feature: `locale-en-us` (default).
    #[cfg(feature = "locale-en-us")]
    EnUs,
    /// Indonesian (Indonesia). Feature: `locale-id-id` (default).
    #[cfg(feature = "locale-id-id")]
    IdId,
    /// German (Germany). Feature: `locale-de-de` (default).
    #[cfg(feature = "locale-de-de")]
    DeDe,
    /// Spanish (Spain). Feature: `locale-es-es` (default).
    #[cfg(feature = "locale-es-es")]
    EsEs,
    // Add new locales here, one variant per `data/locales/<code>/`
    // directory, each gated by its own `locale-<code>` Cargo feature.
}

impl Locale {
    /// Canonical locale code, e.g. `"en_US"`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            #[cfg(feature = "locale-en-us")]
            Self::EnUs => "en_US",
            #[cfg(feature = "locale-id-id")]
            Self::IdId => "id_ID",
            #[cfg(feature = "locale-de-de")]
            Self::DeDe => "de_DE",
            #[cfg(feature = "locale-es-es")]
            Self::EsEs => "es_ES",
        }
    }

    /// Parse a locale code. Accepts `en_US`, `en-US`, and `en-us` forms.
    ///
    /// # Errors
    /// Returns [`Error::UnsupportedLocale`] for unknown codes.
    pub fn from_code(code: &str) -> Result<Self> {
        let normalized = code.replace('-', "_");
        // Case-insensitive match on language, exact on region after
        // upper-casing: "en-us" / "EN_US" / "en_US" all parse.
        let mut parts = normalized.splitn(2, '_');
        let lang = parts.next().unwrap_or_default().to_ascii_lowercase();
        let region = parts.next().unwrap_or_default().to_ascii_uppercase();
        match (lang.as_str(), region.as_str()) {
            #[cfg(feature = "locale-en-us")]
            ("en", "US") => Ok(Self::EnUs),
            #[cfg(feature = "locale-id-id")]
            ("id", "ID") => Ok(Self::IdId),
            #[cfg(feature = "locale-de-de")]
            ("de", "DE") => Ok(Self::DeDe),
            #[cfg(feature = "locale-es-es")]
            ("es", "ES") => Ok(Self::EsEs),
            _ => Err(Error::UnsupportedLocale {
                code: code.to_string(),
            }),
        }
    }

    /// Every locale compiled into this build.
    #[must_use]
    pub fn all() -> &'static [Locale] {
        &[
            #[cfg(feature = "locale-en-us")]
            Self::EnUs,
            #[cfg(feature = "locale-id-id")]
            Self::IdId,
            #[cfg(feature = "locale-de-de")]
            Self::DeDe,
            #[cfg(feature = "locale-es-es")]
            Self::EsEs,
        ]
    }
}

impl core::fmt::Display for Locale {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.code())
    }
}

#[allow(clippy::derivable_impls)] // variant is feature-gated
impl Default for Locale {
    fn default() -> Self {
        #[cfg(feature = "locale-en-us")]
        {
            Self::EnUs
        }
        #[cfg(all(not(feature = "locale-en-us"), feature = "locale-id-id"))]
        {
            Self::IdId
        }
        #[cfg(all(
            not(feature = "locale-en-us"),
            not(feature = "locale-id-id"),
            feature = "locale-de-de"
        ))]
        {
            Self::DeDe
        }
        #[cfg(all(
            not(feature = "locale-en-us"),
            not(feature = "locale-id-id"),
            not(feature = "locale-de-de"),
            feature = "locale-es-es"
        ))]
        {
            Self::EsEs
        }
        #[cfg(not(any(
            feature = "locale-en-us",
            feature = "locale-id-id",
            feature = "locale-de-de",
            feature = "locale-es-es"
        )))]
        {
            compile_error!(
                "unifake needs at least one locale feature enabled, \
                 e.g. default features or `locale-en-us`"
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Locale;

    #[cfg(feature = "locale-en-us")]
    #[test]
    fn parses_code_forms() {
        for code in ["en_US", "en-US", "en-us", "EN_US"] {
            assert_eq!(Locale::from_code(code).unwrap(), Locale::EnUs);
        }
    }

    #[cfg(feature = "locale-id-id")]
    #[test]
    fn parses_id_id_code_forms() {
        for code in ["id_ID", "id-ID", "id-id", "ID_ID"] {
            assert_eq!(Locale::from_code(code).unwrap(), Locale::IdId);
        }
    }

    #[test]
    fn rejects_unknown_code() {
        assert!(Locale::from_code("xx_XX").is_err());
    }
}
