//! Deterministic RNG — the frozen determinism surface of unifake.
//!
//! Algorithm (spec version 1, see `docs/DETERMINISM.md`):
//! - Seeding: `SplitMix64` expands the `u64` seed into the 256-bit state.
//! - Generator: xoshiro256** over `u64` arithmetic only.
//! - Bounded sampling: Lemire's integer method (no floating point).
//!
//! Every binding uses this exact code through the Rust core, so a seed
//! yields identical output across languages. Changing anything in this
//! file is a breaking change for seeded output and requires a major
//! version bump plus new conformance vectors.

/// Deterministic pseudo-random generator. Not cryptographic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeterministicRng {
    state: [u64; 4],
}

impl DeterministicRng {
    /// Create a generator from `seed` (`SplitMix64` expansion).
    #[must_use]
    pub fn from_seed(seed: u64) -> Self {
        let mut z = seed;
        let mut next = move || {
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            x ^ (x >> 31)
        };
        Self {
            state: [next(), next(), next(), next()],
        }
    }

    /// Next raw `u64` (xoshiro256**).
    pub fn next_u64(&mut self) -> u64 {
        let result = (self.state[1].wrapping_mul(5))
            .rotate_left(7)
            .wrapping_mul(9);
        let t = self.state[1] << 17;
        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];
        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);
        result
    }

    /// Uniform integer in `0..bound` (Lemire's method, integer-only).
    ///
    /// # Panics
    /// Panics if `bound == 0`.
    // Low 64 bits of the 128-bit product are exactly what Lemire's
    // method needs; truncation here is intentional and specified.
    #[allow(clippy::cast_possible_truncation)]
    pub fn next_below(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "bound must be non-zero");
        let mut x = self.next_u64();
        let mut m = u128::from(x) * u128::from(bound);
        let mut l = m as u64;
        if l < bound {
            let threshold = bound.wrapping_neg() % bound;
            while l < threshold {
                x = self.next_u64();
                m = u128::from(x) * u128::from(bound);
                l = m as u64;
            }
        }
        (m >> 64) as u64
    }

    /// Uniform index in `0..len`.
    ///
    /// # Panics
    /// Panics if `len == 0`.
    pub fn next_index(&mut self, len: usize) -> usize {
        // len fits in u64 on every supported target; the cast is exact
        // for any pool this crate ships.
        #[allow(clippy::cast_possible_truncation)]
        let bound = len as u64;
        #[allow(clippy::cast_possible_truncation)]
        let index = self.next_below(bound) as usize;
        index
    }

    /// Sample `count` distinct indices from `0..len` without replacement
    /// (partial Fisher–Yates). Caller guarantees `count <= len`.
    pub fn sample_indices(&mut self, len: usize, count: usize) -> alloc::vec::Vec<usize> {
        debug_assert!(count <= len);
        let mut indices: alloc::vec::Vec<usize> = (0..len).collect();
        for i in 0..count {
            let j = i + self.next_index(len - i);
            indices.swap(i, j);
        }
        indices.truncate(count);
        indices
    }
}

#[cfg(test)]
mod tests {
    use super::DeterministicRng;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = DeterministicRng::from_seed(42);
        let mut b = DeterministicRng::from_seed(42);
        for _ in 0..1_000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seed_different_sequence() {
        let mut a = DeterministicRng::from_seed(1);
        let mut b = DeterministicRng::from_seed(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn next_below_stays_in_bounds() {
        let mut rng = DeterministicRng::from_seed(7);
        for bound in [1_u64, 2, 3, 10, 3_000, u64::MAX] {
            for _ in 0..1_000 {
                assert!(rng.next_below(bound) < bound);
            }
        }
    }

    #[test]
    fn sample_indices_are_distinct() {
        let mut rng = DeterministicRng::from_seed(9);
        let sample = rng.sample_indices(3_000, 3_000);
        let mut sorted = sample.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 3_000);
    }
}
