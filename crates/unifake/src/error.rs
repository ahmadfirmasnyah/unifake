//! Typed errors returned by unifake generators.

use alloc::string::String;
use core::fmt;

/// Errors a generator can return. Bindings map these to idiomatic
/// exceptions/errors in each language; the variant set is part of the
/// cross-language API contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A unique batch asked for more distinct values than the pool holds.
    /// unifake never silently repeats values to fill a unique batch.
    PoolExhausted {
        /// Pool that ran out, e.g. `"en_US first names (male)"`.
        pool: String,
        /// How many distinct values were requested.
        requested: usize,
        /// How many distinct values the pool contains.
        available: usize,
    },
    /// Locale code is unknown or its Cargo feature is not enabled.
    UnsupportedLocale {
        /// The locale code that was requested, e.g. `"id_ID"`.
        code: String,
    },
    /// An argument was invalid (e.g. shard index out of range,
    /// empty schema, unknown field kind).
    InvalidArgument {
        /// Human-readable explanation.
        message: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PoolExhausted {
                pool,
                requested,
                available,
            } => write!(
                f,
                "pool exhausted: requested {requested} unique values from {pool}, \
                 but it only contains {available}"
            ),
            Self::UnsupportedLocale { code } => {
                write!(f, "unsupported locale: {code}")
            }
            Self::InvalidArgument { message } => {
                write!(f, "invalid argument: {message}")
            }
        }
    }
}

impl core::error::Error for Error {}

/// Convenience alias for unifake results.
pub type Result<T> = core::result::Result<T, Error>;
