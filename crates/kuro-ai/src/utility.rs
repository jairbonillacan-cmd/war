//! Dave Mark IAUS Utility AI Math in pure deterministic `Fx64` (`T-21`, ADR-008).
//!
//! Features:
//! - Normalized `[0, 1]` (`Fx64::ZERO..=Fx64::ONE`) considerations with instant Veto (`0 => 0`).
//! - 4 Response Curves (`Linear`, `Quadratic`, `SquareRoot`, `Step`) configured via `.ron`.
//! - Dave Mark Compensation Factor so multi-consideration actions compete fairly with single-factor ones.
//! - Momentum / Hysteresis bonus (`+12%` default, or `DoctrineArchetype::hysteresis_bonus_bp`) eliminating strobing.

use kuro_data::ResponseCurve;
use kuro_types::Fx64;

/// Default Momentum / Hysteresis bonus (`+12%` = `1_200` bp, ADR-008).
pub const DEFAULT_HYSTERESIS_BP: u16 = 1_200;

/// Normalizes an integer `value` inside `[min_v, max_v]` cleanly into `Fx64` `[0, 1]`.
#[inline]
pub fn normalize_i64(value: i64, min_v: i64, max_v: i64) -> Fx64 {
    if max_v <= min_v {
        return if value >= max_v {
            Fx64::ONE
        } else {
            Fx64::ZERO
        };
    }
    if value <= min_v {
        return Fx64::ZERO;
    }
    if value >= max_v {
        return Fx64::ONE;
    }
    let num = (value - min_v) as i128;
    let den = (max_v - min_v) as i128;
    let raw = ((num * i128::from(Fx64::SCALE)) / den).clamp(0, i128::from(Fx64::SCALE)) as i64;
    Fx64::from_raw(raw)
}

/// Pure integer Newton-Raphson square root on unit `Fx64` `[0, 1]` (zero floating-point ops).
#[inline]
pub fn fx64_sqrt_unit(x: Fx64) -> Fx64 {
    let clamped = x.clamp_range(Fx64::ZERO, Fx64::ONE);
    let raw = clamped.raw();
    if raw <= 0 {
        return Fx64::ZERO;
    }
    if raw >= Fx64::SCALE {
        return Fx64::ONE;
    }
    // Solve y = floor(sqrt(raw * 10_000)), starting from upper bound 10_000 for guaranteed convergence.
    let target: u64 = (raw as u64) * (Fx64::SCALE as u64);
    let mut est: u64 = Fx64::SCALE as u64;
    for _ in 0..16 {
        let next = (est + target / est) >> 1;
        if next >= est {
            break;
        }
        est = next;
    }
    Fx64::from_raw((est as i64).min(Fx64::SCALE))
}

/// Evaluates one of the 4 Dave Mark response curves on normalized input `x` in `[0, 1]`.
#[inline]
pub fn eval_curve(x: Fx64, curve: ResponseCurve) -> Fx64 {
    let u = x.clamp_range(Fx64::ZERO, Fx64::ONE);
    match curve {
        ResponseCurve::Linear => u,
        ResponseCurve::Quadratic => u.saturating_mul(u),
        ResponseCurve::SquareRoot => fx64_sqrt_unit(u),
        ResponseCurve::Step => {
            if u >= Fx64::from_bp(5_000) {
                Fx64::ONE
            } else {
                Fx64::ZERO
            }
        }
    }
}

/// Combines normalized `[0, 1]` considerations using Dave Mark's IAUS formula:
/// 1. Veto rule: any consideration `<= 0` immediately vetoes the action (`Fx64::ZERO`).
/// 2. Product of all considerations.
/// 3. Compensation factor: `final = prod + (1 - prod) * (1 - 1/N) * prod`.
/// 4. Momentum / Hysteresis bonus when continuing the active objective (`+hysteresis_bp`).
pub fn score_considerations(
    considerations: &[Fx64],
    is_active_objective: bool,
    hysteresis_bp: u16,
) -> Fx64 {
    if considerations.is_empty() {
        return Fx64::ZERO;
    }
    let mut prod = Fx64::ONE;
    for &c in considerations {
        let clamped = c.clamp_range(Fx64::ZERO, Fx64::ONE);
        if clamped <= Fx64::ZERO {
            return Fx64::ZERO;
        }
        prod = prod.saturating_mul(clamped);
    }

    let n = considerations.len() as i64;
    let final_score = if n > 1 {
        // mod_factor = 1 - 1/N = (N - 1) / N in Fx64 scale (`10_000`).
        let mod_factor = Fx64::from_raw(((n - 1) * Fx64::SCALE) / n);
        let make_up = Fx64::ONE.saturating_sub(prod).saturating_mul(mod_factor);
        prod.saturating_add(make_up.saturating_mul(prod))
            .clamp_range(Fx64::ZERO, Fx64::ONE)
    } else {
        prod
    };

    if is_active_objective {
        let mult_bp = 10_000i64.saturating_add(i64::from(hysteresis_bp.min(5_000)));
        final_score.apply_bp(mult_bp)
    } else {
        final_score
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veto_rule_compensation_factor_curves_and_hysteresis_behave_exactly() {
        // 1. Veto rule: any 0 immediately vetoes entire action.
        assert_eq!(
            score_considerations(&[Fx64::ONE, Fx64::ZERO, Fx64::ONE], true, 1_200),
            Fx64::ZERO
        );

        // 2. Compensation factor lifts multi-factor scores above raw product.
        let half = Fx64::from_bp(5_000);
        let raw_prod = half.saturating_mul(half); // 0.25
        let comp = score_considerations(&[half, half], false, 1_200);
        assert!(comp > raw_prod && comp < half, "comp={comp} raw={raw_prod}");

        // 3. Momentum / Hysteresis boosts active objective by +12%.
        let base = score_considerations(&[Fx64::from_bp(7_000)], false, 1_200);
        let kept = score_considerations(&[Fx64::from_bp(7_000)], true, 1_200);
        assert!(kept > base);

        // 4. All 4 response curves map cleanly inside [0, 1].
        let q = Fx64::from_bp(2_500); // 0.25
        assert_eq!(eval_curve(q, ResponseCurve::Linear), q);
        assert!(eval_curve(q, ResponseCurve::Quadratic) < q);
        let sq = eval_curve(q, ResponseCurve::SquareRoot);
        assert!(
            (sq.to_bp() - 5_000).abs() <= 20,
            "sqrt(0.25) should be ~0.50, got {} bp",
            sq.to_bp()
        );
        assert_eq!(eval_curve(q, ResponseCurve::Step), Fx64::ZERO);
        assert_eq!(
            eval_curve(Fx64::from_bp(5_000), ResponseCurve::Step),
            Fx64::ONE
        );
    }
}
