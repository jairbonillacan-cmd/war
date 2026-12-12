//! Lazy dirty-flagged modifier cache recomputation via Split Borrow Views (Victoria 3 DD #76).
//!
//! Uses `rayon` Gather-Compute-Scatter when dirty state count reaches `PAR_THRESHOLD`.

use crate::tables::{NationModifiers, StateModifiers, MAX_BP};
use crate::PAR_THRESHOLD;
use kuro_types::{Fx64, NationId};
use rayon::prelude::*;

/// Disjoint zero-cost split-borrow view for lazy modifier cache updates (ADR-013).
/// The compiler physically prevents mutating location ownership, treasuries, or logistics here.
pub struct ModifierCacheView<'a> {
    pub nation_stability_bp: &'a [u16],
    pub nation_tax_rate_bp: &'a [u16],
    pub nation_conscription_bp: &'a [u16],
    pub state_owner: &'a [NationId],
    pub state_population: &'a [i64],
    pub state_control_bp: &'a [u16],
    pub state_civ_factories: &'a [u16],
    pub state_infra_level: &'a [u8],
    pub nation_mods: &'a mut NationModifiers,
    pub state_mods: &'a mut StateModifiers,
}

/// Pure single-source nation efficiency formulas derived from stability (`[0, 10_000]` bp).
#[inline]
pub fn compute_nation_efficiencies(stability_bp: u16) -> (u16, u16, u16) {
    let stab = Fx64::from_bp(i64::from(stability_bp));
    let tax_eff = Fx64::from_bp(7_500)
        .lerp(Fx64::from_bp(12_500), stab)
        .clamp_range(Fx64::from_bp(5_000), Fx64::from_bp(15_000));
    let ind_eff = Fx64::from_bp(8_000)
        .lerp(Fx64::from_bp(12_000), stab)
        .clamp_range(Fx64::from_bp(5_000), Fx64::from_bp(15_000));
    let mp_eff = Fx64::from_bp(8_500)
        .lerp(Fx64::from_bp(11_500), stab)
        .clamp_range(Fx64::from_bp(5_000), Fx64::from_bp(15_000));
    (
        tax_eff.to_bp() as u16,
        ind_eff.to_bp() as u16,
        mp_eff.to_bp() as u16,
    )
}

/// Pure single-source monthly state outputs shared by `flush_dirty_modifiers` and live UI previews.
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn compute_state_monthly_outputs(
    population: i64,
    control_bp: u16,
    civ_factories: u16,
    infra_level: u8,
    tax_rate_bp: u16,
    conscription_bp: u16,
    tax_eff_bp: u16,
    ind_eff_bp: u16,
    mp_eff_bp: u16,
) -> (u16, i64, i64, i64) {
    let control = Fx64::from_bp(i64::from(control_bp.min(MAX_BP)));
    let infra_mult = Fx64::from_bp(10_000 + i64::from(infra_level) * 500);
    let eff_output = control
        .saturating_mul(Fx64::from_bp(i64::from(ind_eff_bp)))
        .saturating_mul(infra_mult)
        .clamp_range(Fx64::ZERO, Fx64::from_bp(20_000));

    let pop_units = Fx64::from_int((population.max(0)) / 5_000);
    let monthly_tax = pop_units
        .apply_bp(i64::from(tax_rate_bp))
        .saturating_mul(control)
        .apply_bp(i64::from(tax_eff_bp))
        .to_int_trunc()
        .max(0);

    let civ = Fx64::from_int(i64::from(civ_factories).saturating_mul(8));
    let monthly_material = civ.saturating_mul(eff_output).to_int_trunc().max(0);

    let monthly_manpower = Fx64::from_int((population.max(0)) / 10_000)
        .apply_bp(i64::from(conscription_bp))
        .saturating_mul(control)
        .apply_bp(i64::from(mp_eff_bp))
        .to_int_trunc()
        .max(0);

    (
        eff_output.to_bp().clamp(0, i64::from(u16::MAX)) as u16,
        monthly_tax,
        monthly_material,
        monthly_manpower,
    )
}

/// Recomputes only dirty `NationModifiers` and `StateModifiers`.
/// Returns total entries recomputed (`0` on clean ticks).
pub fn flush_dirty_modifiers(view: &mut ModifierCacheView<'_>) -> usize {
    let mut dirty_states = Vec::new();
    let mut results = Vec::new();
    flush_dirty_modifiers_with_scratch(view, &mut dirty_states, &mut results)
}

/// Scratch-backed lazy modifier cache flush (zero per-tick heap allocations once warmed).
pub(crate) fn flush_dirty_modifiers_with_scratch(
    view: &mut ModifierCacheView<'_>,
    dirty_states: &mut Vec<usize>,
    results: &mut Vec<(usize, u16, i64, i64, i64)>,
) -> usize {
    let mut recomputed: usize = 0;
    let nation_count = view.nation_mods.dirty.len();
    let any_nation_dirty = view.nation_mods.dirty.iter().any(|&d| d);

    if any_nation_dirty {
        for n in 0..nation_count {
            if !view.nation_mods.dirty[n] {
                continue;
            }
            recomputed += 1;

            let (tax_bp, ind_bp, mp_bp) = compute_nation_efficiencies(view.nation_stability_bp[n]);
            view.nation_mods.tax_efficiency_bp[n] = tax_bp;
            view.nation_mods.industry_efficiency_bp[n] = ind_bp;
            view.nation_mods.manpower_recovery_bp[n] = mp_bp;
        }

        // Propagate dirty nation modifiers down to owned states before clearing nation dirty bits.
        for (s, owner) in view.state_owner.iter().enumerate() {
            let n = owner.0 as usize;
            if n < nation_count && view.nation_mods.dirty[n] {
                view.state_mods.dirty[s] = true;
            }
        }
        view.nation_mods.dirty.fill(false);
    }

    let dirty_count = view.state_mods.dirty.iter().filter(|&&d| d).count();
    if dirty_count == 0 {
        return recomputed;
    }
    recomputed += dirty_count;

    let state_owner = view.state_owner;
    let state_population = view.state_population;
    let state_control_bp = view.state_control_bp;
    let state_civ_factories = view.state_civ_factories;
    let state_infra_level = view.state_infra_level;
    let nation_tax_rate_bp = view.nation_tax_rate_bp;
    let nation_conscription_bp = view.nation_conscription_bp;
    let tax_eff_bp = &view.nation_mods.tax_efficiency_bp;
    let ind_eff_bp = &view.nation_mods.industry_efficiency_bp;
    let mp_eff_bp = &view.nation_mods.manpower_recovery_bp;

    let compute_state = |s: usize| -> (usize, u16, i64, i64, i64) {
        let owner_idx = (state_owner[s].0 as usize).min(nation_tax_rate_bp.len().saturating_sub(1));
        let (eff_bp, tax, material, manpower) = compute_state_monthly_outputs(
            state_population[s],
            state_control_bp[s],
            state_civ_factories[s],
            state_infra_level[s],
            nation_tax_rate_bp[owner_idx],
            nation_conscription_bp[owner_idx],
            tax_eff_bp[owner_idx],
            ind_eff_bp[owner_idx],
            mp_eff_bp[owner_idx],
        );
        (s, eff_bp, tax, material, manpower)
    };

    // Fast zero-allocation sequential path below PAR_THRESHOLD.
    if dirty_count < PAR_THRESHOLD {
        for s in 0..view.state_mods.dirty.len() {
            if !view.state_mods.dirty[s] {
                continue;
            }
            let (_, eff_bp, tax, material, manpower) = compute_state(s);
            view.state_mods.effective_output_bp[s] = eff_bp;
            view.state_mods.monthly_tax_income[s] = tax;
            view.state_mods.monthly_material_output[s] = material;
            view.state_mods.monthly_manpower_gain[s] = manpower;
            view.state_mods.dirty[s] = false;
        }
        return recomputed;
    }

    // Gather-Compute-Scatter above PAR_THRESHOLD reusing caller scratch buffers.
    dirty_states.clear();
    dirty_states.extend(
        view.state_mods
            .dirty
            .iter()
            .enumerate()
            .filter_map(|(idx, &is_dirty)| is_dirty.then_some(idx)),
    );

    dirty_states
        .par_iter()
        .map(|&s| compute_state(s))
        .collect_into_vec(results);

    for &(s, eff_bp, tax, material, manpower) in results.iter() {
        view.state_mods.effective_output_bp[s] = eff_bp;
        view.state_mods.monthly_tax_income[s] = tax;
        view.state_mods.monthly_material_output[s] = material;
        view.state_mods.monthly_manpower_gain[s] = manpower;
        view.state_mods.dirty[s] = false;
    }

    recomputed
}
