//! Deterministic integer PRNG (`SplitMix64`) keyed by `(world_seed, tick, entity_id)`.
//!
//! Eliminates thread-scheduling non-determinism during `rayon` parallel ticks because every
//! entity derives its own independent deterministic stream from its stable ID and tick index.

use crate::Fx64;
use serde::{Deserialize, Serialize};

/// Pure-integer deterministic PRNG (`SplitMix64`) with zero floating-point arithmetic.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    /// Initializes a deterministic stream from a 64-bit seed.
    #[inline]
    pub const fn from_seed(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Derives an order-independent stream keyed strictly by `(world_seed, tick, entity_id)`.
    #[inline]
    pub const fn from_tick_entity(world_seed: u64, tick: u64, entity_id: u64) -> Self {
        let mut mixed = world_seed ^ tick.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        mixed = mix64(mixed ^ entity_id.wrapping_mul(0xBF58_476D_1CE4_E5B9));
        Self { state: mixed }
    }

    /// Advances the generator and returns the next deterministic `u64`.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix64(self.state)
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Returns a deterministic integer uniformly in `[0, upper_exclusive)`.
    /// Returns `0` when `upper_exclusive == 0`.
    #[inline]
    pub fn next_bounded(&mut self, upper_exclusive: u64) -> u64 {
        if upper_exclusive <= 1 {
            return 0;
        }
        // Lemire-style unbiased rejection sampling using integer arithmetic only.
        let threshold = upper_exclusive.wrapping_neg() % upper_exclusive;
        loop {
            let v = self.next_u64();
            if v >= threshold {
                return v % upper_exclusive;
            }
        }
    }

    /// Returns a deterministic integer in `[min_inclusive, max_inclusive]`.
    #[inline]
    pub fn range_i64(&mut self, min_inclusive: i64, max_inclusive: i64) -> i64 {
        let (lo, hi) = if min_inclusive <= max_inclusive {
            (min_inclusive, max_inclusive)
        } else {
            (max_inclusive, min_inclusive)
        };
        let span = (hi as i128) - (lo as i128);
        if span >= u64::MAX as i128 {
            return self.next_u64() as i64;
        }
        let offset = self.next_bounded((span as u64).saturating_add(1));
        lo.wrapping_add(offset as i64)
    }

    /// Returns `true` with probability `prob_bp / 10_000` (`0` = never, `>= 10_000` = always).
    #[inline]
    pub fn chance_bp(&mut self, prob_bp: u16) -> bool {
        if prob_bp == 0 {
            return false;
        }
        if prob_bp >= 10_000 {
            return true;
        }
        self.next_bounded(10_000) < u64::from(prob_bp)
    }

    /// Returns a uniform `Fx64` value in `[0.0000, 1.0000)`.
    #[inline]
    pub fn next_fx64_unit(&mut self) -> Fx64 {
        Fx64::from_bp(self.next_bounded(Fx64::SCALE as u64) as i64)
    }
}

#[inline]
const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_entity_streams_are_reproducible_and_distinct() {
        let mut a1 = DeterministicRng::from_tick_entity(1900, 42, 7);
        let mut a2 = DeterministicRng::from_tick_entity(1900, 42, 7);
        let mut b = DeterministicRng::from_tick_entity(1900, 42, 8);
        let mut c = DeterministicRng::from_tick_entity(1900, 43, 7);

        let va = a1.next_u64();
        assert_eq!(va, a2.next_u64());
        assert_ne!(va, b.next_u64());
        assert_ne!(va, c.next_u64());
    }

    #[test]
    fn bounded_range_chance_and_fx64_unit_respect_bounds() {
        let mut rng = DeterministicRng::from_seed(0xC0FFEE);
        assert_eq!(rng.next_bounded(0), 0);
        assert_eq!(rng.next_bounded(1), 0);
        assert!(!rng.chance_bp(0));
        assert!(rng.chance_bp(10_000));
        assert!(rng.chance_bp(15_000));

        let mut hits = 0u32;
        for _ in 0..1_000 {
            let v = rng.range_i64(-10, 10);
            assert!((-10..=10).contains(&v));
            let u = rng.next_fx64_unit();
            assert!(u >= Fx64::ZERO && u < Fx64::ONE);
            if rng.chance_bp(5_000) {
                hits += 1;
            }
        }
        assert!(
            (400..=600).contains(&hits),
            "Unexpected 50% hit distribution: {hits}"
        );
    }
}
