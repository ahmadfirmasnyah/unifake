//! Core random primitives: distributions, weighted choice, sampling.
//!
//! Everything derives from the frozen integer RNG (see
//! `docs/DETERMINISM.md`). Floats are produced from integer bits with
//! plain arithmetic only (no libm), so results are identical on every
//! platform and binding.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util;
use alloc::string::String;
use alloc::vec::Vec;

/// Random primitives generator. Obtain via [`crate::Faker::random`].
#[derive(Debug)]
pub struct Random<'a> {
    rng: &'a mut DeterministicRng,
    #[allow(dead_code)]
    locale: Locale,
}

impl<'a> Random<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// Uniform integer in `min..=max` (inclusive). Swaps if reversed.
    pub fn int_range(&mut self, min: i64, max: i64) -> i64 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        #[allow(clippy::cast_possible_wrap)]
        #[allow(clippy::cast_sign_loss)]
        let span = (i128::from(hi) - i128::from(lo) + 1) as u128;
        if span >= u128::from(u64::MAX) {
            #[allow(clippy::cast_possible_wrap)]
            return self.rng.next_u64() as i64;
        }
        #[allow(clippy::cast_possible_truncation)]
        let offset = i128::from(self.rng.next_below(span as u64));
        #[allow(clippy::cast_possible_truncation)]
        {
            (i128::from(lo) + offset) as i64
        }
    }

    /// Uniform unsigned integer in `min..=max` (inclusive).
    pub fn uint_range(&mut self, min: u64, max: u64) -> u64 {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        if lo == 0 && hi == u64::MAX {
            return self.rng.next_u64();
        }
        lo + self.rng.next_below(hi - lo + 1)
    }

    /// Uniform float in `0.0..1.0` from the top 53 RNG bits.
    pub fn float(&mut self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        {
            (self.rng.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
        }
    }

    /// Uniform float in `min..max`.
    pub fn float_range(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.float()
    }

    /// `true` with the given probability (clamped to `0.0..=1.0`).
    pub fn bool(&mut self, probability: f64) -> bool {
        let p = probability.clamp(0.0, 1.0);
        // Integer comparison: threshold in ten-thousandths.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let threshold = (p * 10_000.0) as u64;
        self.rng.next_below(10_000) < threshold
    }

    /// Approximately normal value (Irwin–Hall: sum of 12 uniforms,
    /// integer-safe and platform-identical), scaled to mean/stddev.
    pub fn normal(&mut self, mean: f64, stddev: f64) -> f64 {
        let mut sum = 0.0_f64;
        for _ in 0..12 {
            sum += self.float();
        }
        mean + (sum - 6.0) * stddev
    }

    /// Exponentially distributed value with rate `lambda`
    /// (mean `1/lambda`), via a pure-arithmetic natural log.
    pub fn exponential(&mut self, lambda: f64) -> f64 {
        let u = 1.0 - self.float(); // in (0, 1]
        -ln(u) / lambda
    }

    /// Pick an index with probability proportional to its weight.
    /// Zero weights are never picked; all-zero weights pick index 0.
    pub fn weighted_index(&mut self, weights: &[u64]) -> usize {
        let total: u64 = weights.iter().sum();
        if total == 0 || weights.is_empty() {
            return 0;
        }
        let mut roll = self.rng.next_below(total);
        for (i, w) in weights.iter().enumerate() {
            if roll < *w {
                return i;
            }
            roll -= w;
        }
        weights.len() - 1
    }

    /// Pick one of `items` (uniform).
    ///
    /// # Panics
    /// Panics if `items` is empty.
    pub fn choice<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.rng.next_index(items.len())]
    }

    /// Pick one `(value, weight)` pair, probability ∝ weight.
    ///
    /// # Panics
    /// Panics if `items` is empty.
    pub fn weighted_choice<T: Copy>(&mut self, items: &[(T, u64)]) -> T {
        let weights: Vec<u64> = items.iter().map(|(_, w)| *w).collect();
        items[self.weighted_index(&weights)].0
    }

    /// Sample `count` distinct items without replacement
    /// (`count` is clamped to the list length).
    pub fn sample<T: Copy>(&mut self, items: &[T], count: usize) -> Vec<T> {
        let count = count.min(items.len());
        self.rng
            .sample_indices(items.len(), count)
            .into_iter()
            .map(|i| items[i])
            .collect()
    }

    /// Shuffle a copy of `items` (Fisher–Yates).
    pub fn shuffle<T: Copy>(&mut self, items: &[T]) -> Vec<T> {
        let mut out: Vec<T> = items.to_vec();
        for i in (1..out.len()).rev() {
            let j = self.rng.next_index(i + 1);
            out.swap(i, j);
        }
        out
    }

    /// `count` random ASCII letters (mixed case).
    pub fn alpha(&mut self, count: usize) -> String {
        let mut s = String::with_capacity(count);
        for _ in 0..count {
            let base = if self.rng.next_below(2) == 0 {
                b'a'
            } else {
                b'A'
            };
            s.push(char::from(
                base + u8::try_from(self.rng.next_below(26)).unwrap_or(0),
            ));
        }
        s
    }

    /// `count` random alphanumeric characters.
    pub fn alphanumeric(&mut self, count: usize) -> String {
        const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let mut s = String::with_capacity(count);
        for _ in 0..count {
            s.push(char::from(CHARS[self.rng.next_index(CHARS.len())]));
        }
        s
    }

    /// `count` random decimal digits (leading zeros kept).
    pub fn numeric(&mut self, count: usize) -> String {
        util::digits(self.rng, count)
    }

    /// `count` random lowercase hex characters.
    pub fn hex(&mut self, count: usize) -> String {
        const CHARS: &[u8] = b"0123456789abcdef";
        let mut s = String::with_capacity(count);
        for _ in 0..count {
            s.push(char::from(CHARS[self.rng.next_index(16)]));
        }
        s
    }

    /// Fill a pattern: `#` digit, `?` uppercase letter,
    /// `*` alphanumeric, other characters literal.
    /// Example: `"##-??"` → `"42-QZ"`.
    pub fn pattern(&mut self, template: &str) -> String {
        util::pattern(self.rng, template)
    }

    /// With probability `probability`, return `Some(value)` from the
    /// closure, else `None` (Chance-style maybe/optional).
    pub fn maybe<T, F: FnOnce(&mut Self) -> T>(&mut self, probability: f64, f: F) -> Option<T> {
        if self.bool(probability) {
            Some(f(self))
        } else {
            None
        }
    }
}

/// Natural log via bit decomposition + atanh series; plain arithmetic
/// so it is identical everywhere (no libm in `no_std` core).
fn ln(x: f64) -> f64 {
    if x <= 0.0 {
        return f64::NEG_INFINITY;
    }
    // x = m * 2^e with m in [1, 2)
    let bits = x.to_bits();
    #[allow(clippy::cast_possible_wrap)]
    let e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let m = f64::from_bits((bits & !(0x7ff_u64 << 52)) | (1023_u64 << 52));
    // ln(m) = 2 * atanh((m-1)/(m+1))
    let t = (m - 1.0) / (m + 1.0);
    let t2 = t * t;
    let mut term = t;
    let mut sum = 0.0_f64;
    for k in 0..24 {
        #[allow(clippy::cast_precision_loss)]
        {
            sum += term / f64::from(2 * k + 1);
        }
        term *= t2;
    }
    #[allow(clippy::cast_precision_loss)]
    {
        e as f64 * core::f64::consts::LN_2 + 2.0 * sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Faker;

    #[test]
    fn int_range_bounds_and_determinism() {
        let mut a = Faker::new(42);
        let mut b = Faker::new(42);
        for _ in 0..1_000 {
            let v = a.random().int_range(-5, 5);
            assert!((-5..=5).contains(&v));
            assert_eq!(v, b.random().int_range(-5, 5));
        }
    }

    #[test]
    fn float_and_bool() {
        let mut f = Faker::new(1);
        for _ in 0..1_000 {
            let v = f.random().float_range(2.0, 3.0);
            assert!((2.0..3.0).contains(&v));
        }
        assert!(!f.random().bool(0.0));
        assert!(f.random().bool(1.0));
    }

    #[test]
    fn normal_and_exponential_sane() {
        let mut f = Faker::new(3);
        let mut sum = 0.0;
        for _ in 0..4_000 {
            sum += f.random().normal(10.0, 2.0);
        }
        assert!((sum / 4_000.0 - 10.0).abs() < 0.2);
        for _ in 0..100 {
            assert!(f.random().exponential(1.0) >= 0.0);
        }
        assert!((ln(core::f64::consts::E) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn weighted_and_sample_and_shuffle() {
        let mut f = Faker::new(5);
        for _ in 0..100 {
            assert_eq!(f.random().weighted_choice(&[("a", 0), ("b", 1)]), "b");
        }
        let sample = f.random().sample(&[1, 2, 3, 4, 5], 5);
        let mut sorted = sample.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, alloc::vec![1, 2, 3, 4, 5]);
        let shuffled = f.random().shuffle(&[1, 2, 3, 4, 5]);
        let mut s2 = shuffled.clone();
        s2.sort_unstable();
        assert_eq!(s2, alloc::vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn strings_and_pattern() {
        let mut f = Faker::new(9);
        assert_eq!(f.random().alphanumeric(12).len(), 12);
        assert!(f.random().numeric(6).chars().all(|c| c.is_ascii_digit()));
        let p = f.random().pattern("##-??");
        assert_eq!(p.len(), 5);
        assert_eq!(&p[2..3], "-");
    }
}
