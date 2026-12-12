//! Property-based tests for `Fx64`, `SimDate`, and `DeterministicRng` (R-19 + high-assurance suite).

use crate::{DeterministicRng, Fx64, SimDate};
use proptest::prelude::*;

#[test]
fn fx64_checked_div_exact_i64_bounds_succeed() {
    assert_eq!(Fx64::MIN.checked_div(Fx64::ONE), Some(Fx64::MIN));
    assert_eq!(Fx64::MAX.checked_div(Fx64::ONE), Some(Fx64::MAX));
    assert_eq!(Fx64::MIN.checked_div(Fx64::from_int(-1)), None);
    assert_eq!(
        Fx64::from_raw(i64::MIN + 1).checked_div(Fx64::from_int(-1)),
        Some(Fx64::MAX)
    );
}

fn fx64_edge_strategy() -> impl Strategy<Value = i64> {
    prop_oneof![
        1 => Just(i64::MIN),
        1 => Just(i64::MIN + 1),
        1 => Just(-Fx64::SCALE),
        1 => Just(-1),
        1 => Just(0),
        1 => Just(1),
        1 => Just(Fx64::SCALE),
        1 => Just(i64::MAX - 1),
        1 => Just(i64::MAX),
        10 => any::<i64>(),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn fx64_arithmetic_never_panics_and_matches_i128_reference(
        a_raw in fx64_edge_strategy(),
        b_raw in fx64_edge_strategy(),
    ) {
        let a = Fx64::from_raw(a_raw);
        let b = Fx64::from_raw(b_raw);

        // Commutativity and identity laws.
        prop_assert_eq!(a.saturating_add(b), b.saturating_add(a));
        prop_assert_eq!(a.saturating_mul(b), b.saturating_mul(a));
        prop_assert_eq!(a.saturating_add(Fx64::ZERO), a);
        prop_assert_eq!(a.saturating_sub(Fx64::ZERO), a);
        prop_assert_eq!(a.saturating_mul(Fx64::ONE), a);
        prop_assert_eq!(a.saturating_mul(Fx64::ZERO), Fx64::ZERO);
        prop_assert_eq!(a.saturating_abs().raw() >= 0, true);
        prop_assert_eq!(a.saturating_neg().saturating_abs(), a.saturating_abs());

        // Exact i128 reference for saturating_mul.
        let wide_mul = ((a_raw as i128) * (b_raw as i128)) / (Fx64::SCALE as i128);
        let expected_mul = wide_mul.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
        prop_assert_eq!(a.saturating_mul(b).raw(), expected_mul);

        // Division invariants: zero guard + agreement between checked_div and saturating_div.
        if b_raw == 0 {
            prop_assert_eq!(a.checked_div(b), None);
            let expected = if a_raw > 0 {
                Fx64::MAX
            } else if a_raw < 0 {
                Fx64::MIN
            } else {
                Fx64::ZERO
            };
            prop_assert_eq!(a.saturating_div(b), expected);
        } else {
            let wide_div = ((a_raw as i128) * (Fx64::SCALE as i128)) / (b_raw as i128);
            let expected_sat = wide_div.clamp(i64::MIN as i128, i64::MAX as i128) as i64;
            prop_assert_eq!(a.saturating_div(b).raw(), expected_sat);
            if wide_div >= i64::MIN as i128 && wide_div <= i64::MAX as i128 {
                prop_assert_eq!(a.checked_div(b), Some(Fx64::from_raw(wide_div as i64)));
            } else {
                prop_assert_eq!(a.checked_div(b), None);
            }
        }

        // Display never panics and matches sign.
        let text = a.to_string();
        prop_assert_eq!(text.starts_with('-'), a_raw < 0);
        prop_assert!(text.contains('.'));
    }

    #[test]
    fn fx64_clamp_and_lerp_stay_within_bounds(
        x_raw in fx64_edge_strategy(),
        lo_raw in fx64_edge_strategy(),
        hi_raw in fx64_edge_strategy(),
        t_raw in fx64_edge_strategy(),
    ) {
        let x = Fx64::from_raw(x_raw);
        let lo = Fx64::from_raw(lo_raw);
        let hi = Fx64::from_raw(hi_raw);
        let t = Fx64::from_raw(t_raw);

        let c1 = x.clamp_range(lo, hi);
        let c2 = x.clamp_range(hi, lo);
        prop_assert_eq!(c1, c2);
        let mn = lo.min(hi);
        let mx = lo.max(hi);
        prop_assert!(c1 >= mn && c1 <= mx);

        prop_assert_eq!(lo.lerp(hi, Fx64::ZERO), lo);
        prop_assert_eq!(lo.lerp(hi, Fx64::ONE), hi);
        prop_assert_eq!(lo.lerp(hi, Fx64::from_int(-5)), lo);
        prop_assert_eq!(lo.lerp(hi, Fx64::from_int(5)), hi);
        let mid = lo.lerp(hi, t);
        prop_assert!(mid >= mn && mid <= mx);
    }

    #[test]
    fn fx64_int_and_percent_conversions(n in -900_000_000_000_000i64..=900_000_000_000_000i64) {
        let fx = Fx64::from_int(n);
        prop_assert_eq!(fx.to_int_trunc(), n);
        prop_assert_eq!(fx.to_bp(), fx.raw());
    }

    #[test]
    fn sim_date_valid_and_monotone_across_full_i64_range(day in fx64_edge_strategy()) {
        let d = SimDate::new(day);
        let (y, m, dom) = d.to_ymd();
        prop_assert!((1..=12).contains(&m));
        prop_assert!((1..=31).contains(&dom));
        if d.is_first_of_year() {
            prop_assert!(d.is_first_of_month());
        }
        let s = d.to_string();
        prop_assert!(s.contains('-'));
        if day < i64::MAX - 1_000_000 && day > i64::MIN + 1_000_000 {
            let next = d.next_day();
            prop_assert!(next.to_ymd() > (y, m, dom));
        }
    }

    #[test]
    fn deterministic_rng_bounds_and_extremes(
        seed in any::<u64>(),
        tick in any::<u64>(),
        entity in any::<u64>(),
        a in fx64_edge_strategy(),
        b in fx64_edge_strategy(),
        upper in any::<u64>(),
    ) {
        let mut r1 = DeterministicRng::from_tick_entity(seed, tick, entity);
        let mut r2 = DeterministicRng::from_tick_entity(seed, tick, entity);

        let v1 = r1.range_i64(a, b);
        let v2 = r2.range_i64(a, b);
        prop_assert_eq!(v1, v2);
        let lo = a.min(b);
        let hi = a.max(b);
        prop_assert!(v1 >= lo && v1 <= hi);

        let bounded = r1.next_bounded(upper);
        if upper <= 1 {
            prop_assert_eq!(bounded, 0);
        } else {
            prop_assert!(bounded < upper);
        }

        let unit = r1.next_fx64_unit();
        prop_assert!(unit >= Fx64::ZERO && unit < Fx64::ONE);
    }
}
