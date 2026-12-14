//! Person module: names per locale and gender.
//!
//! This is the template every future module follows (address, internet,
//! phone, ...): a generator struct borrowing the RNG + locale, plain
//! data structs as return values, typed errors, and a `unique_*` batch
//! form next to every single-value form. See `docs/ADDING_A_MODULE.md`.

use crate::data::{name_pools, NamePart};
use crate::error::{Error, Result};
use crate::locale::Locale;
use crate::rng::DeterministicRng;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

pub use crate::gender::Gender;

/// One generated person name, split into parts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersonName {
    /// First (given) name.
    pub first_name: String,
    /// Middle name.
    pub middle_name: String,
    /// Last (family) name.
    pub last_name: String,
}

impl PersonName {
    /// `"First Middle Last"`.
    #[must_use]
    pub fn full_name(&self) -> String {
        format!(
            "{} {} {}",
            self.first_name, self.middle_name, self.last_name
        )
    }
}

/// Name generator. Obtain via [`crate::Faker::person`].
#[derive(Debug)]
pub struct Person<'a> {
    rng: &'a mut DeterministicRng,
    locale: Locale,
}

impl<'a> Person<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    fn pool(&self, part: NamePart, gender: Gender) -> Vec<&'static str> {
        name_pools(self.locale).pool(part, gender).lines().collect()
    }

    fn pick(&mut self, part: NamePart, gender: Gender) -> String {
        let names = self.pool(part, gender);
        names[self.rng.next_index(names.len())].into()
    }

    /// Random first name for `gender` (may repeat across calls).
    pub fn first_name(&mut self, gender: Gender) -> String {
        self.pick(NamePart::First, gender)
    }

    /// Random middle name for `gender` (may repeat across calls).
    pub fn middle_name(&mut self, gender: Gender) -> String {
        self.pick(NamePart::Middle, gender)
    }

    /// Random last name for `gender` (may repeat across calls).
    pub fn last_name(&mut self, gender: Gender) -> String {
        self.pick(NamePart::Last, gender)
    }

    /// One random full person name (parts may repeat across calls).
    pub fn name(&mut self, gender: Gender) -> PersonName {
        PersonName {
            first_name: self.first_name(gender),
            middle_name: self.middle_name(gender),
            last_name: self.last_name(gender),
        }
    }

    /// `count` random person names (parts may repeat).
    pub fn names(&mut self, gender: Gender, count: usize) -> Vec<PersonName> {
        (0..count).map(|_| self.name(gender)).collect()
    }

    /// `count` person names with a hard uniqueness guarantee:
    /// first names are all distinct, middle names are all distinct,
    /// last names are all distinct, and no name appears in two
    /// different columns. Male and female pools are disjoint too, so
    /// batches for both genders can be combined safely.
    ///
    /// # Errors
    /// Returns [`Error::PoolExhausted`] if `count` exceeds the smallest
    /// pool (3,000 for `en_US`). Values are never repeated to fill a
    /// unique batch.
    pub fn unique_names(&mut self, gender: Gender, count: usize) -> Result<Vec<PersonName>> {
        let first = self.pool(NamePart::First, gender);
        let middle = self.pool(NamePart::Middle, gender);
        let last = self.pool(NamePart::Last, gender);

        for (part, pool) in [
            (NamePart::First, &first),
            (NamePart::Middle, &middle),
            (NamePart::Last, &last),
        ] {
            if count > pool.len() {
                return Err(Error::PoolExhausted {
                    pool: format!(
                        "{} {} ({})",
                        self.locale.code(),
                        part.label(),
                        gender.label()
                    ),
                    requested: count,
                    available: pool.len(),
                });
            }
        }

        let first_idx = self.rng.sample_indices(first.len(), count);
        let middle_idx = self.rng.sample_indices(middle.len(), count);
        let last_idx = self.rng.sample_indices(last.len(), count);

        Ok((0..count)
            .map(|i| PersonName {
                first_name: first[first_idx[i]].into(),
                middle_name: middle[middle_idx[i]].into(),
                last_name: last[last_idx[i]].into(),
            })
            .collect())
    }

    /// One disjoint shard of the full unique batch.
    ///
    /// The full-capacity unique batch for `(seed, locale, gender)` is
    /// partitioned by index into `shard_count` contiguous shards;
    /// this returns shard `shard_index`. Shards for the same seed are
    /// pairwise disjoint in every column, and their union is the
    /// full-capacity batch. This is the parallel-generation API:
    /// worker `i` of `N` calls `unique_names_shard(seed, i, N)` and
    /// no two workers ever emit the same name entry.
    ///
    /// The result depends only on `seed` (not on this generator's
    /// current RNG state), so shards can be computed independently
    /// in any order, in any language binding.
    ///
    /// # Errors
    /// Returns [`Error::InvalidArgument`] if `shard_count == 0` or
    /// `shard_index >= shard_count`.
    pub fn unique_names_shard(
        &self,
        seed: u64,
        gender: Gender,
        shard_index: usize,
        shard_count: usize,
    ) -> Result<Vec<PersonName>> {
        if shard_count == 0 || shard_index >= shard_count {
            return Err(Error::InvalidArgument {
                message: format!("shard {shard_index} of {shard_count} is out of range"),
            });
        }
        // Derive an independent RNG from (seed, locale, gender) so
        // every shard computation sees the same permutations.
        let locale_mix = match self.locale.code() {
            "id_ID" => 0x6964_5f49_4400_0001_u64,
            "de_DE" => 0x6465_5f44_4500_0001_u64,
            "es_ES" => 0x6573_5f45_5300_0001_u64,
            _ => 0x656e_5f55_5300_0001_u64,
        };
        let gender_mix = match gender {
            Gender::Male => 0x6d61_6c65_0000_0001_u64,
            Gender::Female => 0x6665_6d61_6c65_0001_u64,
        };
        let mut rng = DeterministicRng::from_seed(seed ^ locale_mix ^ gender_mix);
        let capacity = self.unique_capacity(gender);
        let first = self.pool(NamePart::First, gender);
        let middle = self.pool(NamePart::Middle, gender);
        let last = self.pool(NamePart::Last, gender);
        // Full permutations, truncated to capacity: the canonical
        // full batch that shards partition.
        let first_idx = rng.sample_indices(first.len(), capacity);
        let middle_idx = rng.sample_indices(middle.len(), capacity);
        let last_idx = rng.sample_indices(last.len(), capacity);
        let start = capacity * shard_index / shard_count;
        let end = capacity * (shard_index + 1) / shard_count;
        Ok((start..end)
            .map(|i| PersonName {
                first_name: first[first_idx[i]].into(),
                middle_name: middle[middle_idx[i]].into(),
                last_name: last[last_idx[i]].into(),
            })
            .collect())
    }

    /// How many unique names per column `gender` can supply in this
    /// locale (the smallest pool size; 3,000 for `en_US`).
    #[must_use]
    pub fn unique_capacity(&self, gender: Gender) -> usize {
        [NamePart::First, NamePart::Middle, NamePart::Last]
            .iter()
            .map(|&part| self.pool(part, gender).len())
            .min()
            .unwrap_or(0)
    }
}
