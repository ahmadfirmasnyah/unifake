//! Shared selector for locale-specific name pools.

/// Gender a name is generated for. Pools are gender-specific where the
/// locale's naming culture distinguishes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gender {
    /// Male names.
    Male,
    /// Female names.
    Female,
}

impl Gender {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Male => "male",
            Self::Female => "female",
        }
    }
}
