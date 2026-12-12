//! Deterministic fixed-point numeric primitive (`Fx64`, scale `1 / 10_000` = 1 basis point).
//!
//! Strictly integer-backed with saturating and checked operations so floating-point
//! non-determinism, overflow panics, and divide-by-zero crashes are impossible.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Deterministic fixed-point number (`1.0000` = `10_000` raw units = `10_000` basis points).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub struct Fx64(pub i64);

impl Fx64 {
    pub const SCALE: i64 = 10_000;
    pub const ZERO: Self = Self(0);
    pub const HALF: Self = Self(5_000);
    pub const ONE: Self = Self(Self::SCALE);
    pub const MIN: Self = Self(i64::MIN);
    pub const MAX: Self = Self(i64::MAX);

    #[inline]
    pub const fn from_int(value: i64) -> Self {
        Self(value.saturating_mul(Self::SCALE))
    }

    #[inline]
    pub const fn from_raw(raw: i64) -> Self {
        Self(raw)
    }

    /// Creates an `Fx64` from basis points (`10_000 bp` = `1.0000`, `150 bp` = `0.0150`).
    #[inline]
    pub const fn from_bp(bp: i64) -> Self {
        Self(bp)
    }

    /// Creates an `Fx64` from whole percentages (`100%` = `1.0000`, `15%` = `0.1500`).
    #[inline]
    pub const fn from_percent(percent: i64) -> Self {
        Self(percent.saturating_mul(100))
    }

    #[inline]
    pub const fn raw(self) -> i64 {
        self.0
    }

    #[inline]
    pub const fn to_bp(self) -> i64 {
        self.0
    }

    #[inline]
    pub const fn to_int_trunc(self) -> i64 {
        self.0 / Self::SCALE
    }

    #[inline]
    pub const fn saturating_neg(self) -> Self {
        Self(self.0.saturating_neg())
    }

    #[inline]
    pub const fn saturating_abs(self) -> Self {
        Self(self.0.saturating_abs())
    }

    #[inline]
    pub const fn saturating_add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }

    #[inline]
    pub const fn saturating_sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }

    #[inline]
    pub const fn saturating_mul(self, rhs: Self) -> Self {
        let wide = (self.0 as i128).saturating_mul(rhs.0 as i128) / (Self::SCALE as i128);
        Self::clamp_i128(wide)
    }

    /// Applies a basis-point multiplier (`10_000` = 100%, `1_500` = 15%).
    #[inline]
    pub const fn apply_bp(self, bp: i64) -> Self {
        self.saturating_mul(Self::from_bp(bp))
    }

    /// Checked fixed-point division returning `None` on zero divisor or `i64` overflow.
    #[inline]
    pub const fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.0 == 0 {
            return None;
        }
        let Some(num) = (self.0 as i128).checked_mul(Self::SCALE as i128) else {
            return None;
        };
        let Some(wide) = num.checked_div(rhs.0 as i128) else {
            return None;
        };
        if wide > i64::MAX as i128 || wide < i64::MIN as i128 {
            None
        } else {
            Some(Self(wide as i64))
        }
    }

    /// Saturating fixed-point division protected against divide-by-zero and overflow.
    #[inline]
    pub const fn saturating_div(self, rhs: Self) -> Self {
        if rhs.0 == 0 {
            return if self.0 > 0 {
                Self::MAX
            } else if self.0 < 0 {
                Self::MIN
            } else {
                Self::ZERO
            };
        }
        let num = (self.0 as i128).saturating_mul(Self::SCALE as i128);
        let wide = num / (rhs.0 as i128);
        Self::clamp_i128(wide)
    }

    /// Clamps `self` into `[min, max]` without panicking even if bounds are inverted.
    #[inline]
    pub const fn clamp_range(self, min: Self, max: Self) -> Self {
        let (lo, hi) = if min.0 <= max.0 {
            (min, max)
        } else {
            (max, min)
        };
        if self.0 < lo.0 {
            lo
        } else if self.0 > hi.0 {
            hi
        } else {
            self
        }
    }

    /// Linearly interpolates from `self` to `target` with `t` clamped to `[0.0, 1.0]`.
    #[inline]
    pub const fn lerp(self, target: Self, t: Self) -> Self {
        let tc = t.clamp_range(Self::ZERO, Self::ONE);
        let delta = (target.0 as i128) - (self.0 as i128);
        let scaled = (delta.saturating_mul(tc.0 as i128)) / (Self::SCALE as i128);
        Self::clamp_i128((self.0 as i128).saturating_add(scaled))
    }

    #[inline]
    const fn clamp_i128(wide: i128) -> Self {
        if wide > i64::MAX as i128 {
            Self(i64::MAX)
        } else if wide < i64::MIN as i128 {
            Self(i64::MIN)
        } else {
            Self(wide as i64)
        }
    }
}

impl fmt::Display for Fx64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let raw = self.0 as i128;
        let sign = if raw < 0 { "-" } else { "" };
        let abs = raw.abs();
        let whole = abs / (Self::SCALE as i128);
        let frac = abs % (Self::SCALE as i128);
        write!(f, "{sign}{whole}.{frac:04}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx64_saturates_on_add_sub_mul_and_neg() {
        assert_eq!(Fx64::MAX.saturating_add(Fx64::ONE), Fx64::MAX);
        assert_eq!(Fx64::MIN.saturating_sub(Fx64::ONE), Fx64::MIN);
        assert_eq!(Fx64::MAX.saturating_mul(Fx64::from_int(2)), Fx64::MAX);
        assert_eq!(Fx64::MIN.saturating_mul(Fx64::from_int(2)), Fx64::MIN);
        assert_eq!(Fx64::MIN.saturating_neg(), Fx64::MAX);
        assert_eq!(Fx64::MIN.saturating_abs(), Fx64::MAX);
        assert_eq!(
            Fx64::from_int(3).saturating_mul(Fx64::from_int(4)),
            Fx64::from_int(12)
        );
    }

    #[test]
    fn fx64_division_protects_divide_by_zero_and_overflow() {
        assert_eq!(Fx64::from_int(10).checked_div(Fx64::ZERO), None);
        assert_eq!(Fx64::ZERO.saturating_div(Fx64::ZERO), Fx64::ZERO);
        assert_eq!(Fx64::ONE.saturating_div(Fx64::ZERO), Fx64::MAX);
        assert_eq!(Fx64::from_int(-1).saturating_div(Fx64::ZERO), Fx64::MIN);

        assert_eq!(
            Fx64::from_int(10).checked_div(Fx64::from_int(4)),
            Some(Fx64::from_bp(25_000))
        );
        assert_eq!(Fx64::MAX.checked_div(Fx64::from_bp(1)), None);
        assert_eq!(Fx64::MAX.saturating_div(Fx64::from_bp(1)), Fx64::MAX);
        assert_eq!(Fx64::MIN.saturating_div(Fx64::from_bp(1)), Fx64::MIN);
    }

    #[test]
    fn fx64_bp_percent_clamp_lerp_and_display() {
        assert_eq!(Fx64::from_percent(15), Fx64::from_bp(1_500));
        assert_eq!(Fx64::from_int(200).apply_bp(1_500), Fx64::from_int(30));
        assert_eq!(Fx64::from_int(25).to_int_trunc(), 25);

        assert_eq!(
            Fx64::from_int(15).clamp_range(Fx64::ZERO, Fx64::from_int(10)),
            Fx64::from_int(10)
        );
        // Inverted bounds do not panic
        assert_eq!(
            Fx64::from_int(-5).clamp_range(Fx64::from_int(10), Fx64::ZERO),
            Fx64::ZERO
        );

        assert_eq!(
            Fx64::from_int(10).lerp(Fx64::from_int(20), Fx64::HALF),
            Fx64::from_int(15)
        );
        assert_eq!(
            Fx64::from_int(10).lerp(Fx64::from_int(20), Fx64::from_int(5)),
            Fx64::from_int(20)
        );
        assert_eq!(
            Fx64::from_int(10).lerp(Fx64::from_int(20), Fx64::from_int(-2)),
            Fx64::from_int(10)
        );

        assert_eq!(Fx64::from_bp(12_345).to_string(), "1.2345");
        assert_eq!(Fx64::from_bp(-500).to_string(), "-0.0500");
        assert!(Fx64::MIN.to_string().starts_with('-'));
    }
}
