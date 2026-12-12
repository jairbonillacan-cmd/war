//! Daily control sleep-state convergence and monthly Gather-Compute-Scatter economy (`T-07`).

use crate::tables::MAX_BP;
use crate::PAR_THRESHOLD;
use kuro_types::{NationId, SimDate, StateId};
use rayon::prelude::*;

/// Disjoint zero-cost split-borrow view for daily control recovery (ADR-013).
pub struct DailyControlView<'a> {
    pub state_owner: &'a [NationId],
    pub state_control_bp: &'a mut [u16],
    pub state_infra_level: &'a [u8],
    pub state_active_control: &'a mut Vec<StateId>,
    pub state_is_active_control: &'a mut [bool],
    pub state_mods_dirty: &'a mut [bool],
    pub nation_stability_bp: &'a [u16],
}

/// Disjoint zero-cost split-borrow view for daily control recovery and monthly economy ticks (ADR-013).
pub struct EconomyView<'a> {
    pub date: SimDate,
    pub state_owner: &'a [NationId],
    pub state_population: &'a mut [i64],
    pub state_control_bp: &'a mut [u16],
    pub state_infra_level: &'a [u8],
    pub state_active_control: &'a mut Vec<StateId>,
    pub state_is_active_control: &'a mut [bool],
    pub state_mods_dirty: &'a mut [bool],
    pub state_monthly_tax: &'a [i64],
    pub state_monthly_material: &'a [i64],
    pub state_monthly_manpower: &'a [i64],
    pub nation_stability_bp: &'a [u16],
    pub nation_money: &'a mut [i64],
    pub nation_material: &'a mut [i64],
    pub nation_manpower: &'a mut [i64],
    pub nation_political_power: &'a mut [i32],
}

/// Runs daily active-state control convergence (sleeping states at `10_000 bp` do zero work)
/// and monthly deterministic Gather-Compute-Scatter economy aggregation.
/// Returns the number of awake states processed on the daily control pass.
pub fn step_economy(view: &mut EconomyView<'_>) -> usize {
    let mut ctrl = DailyControlView {
        state_owner: view.state_owner,
        state_control_bp: view.state_control_bp,
        state_infra_level: view.state_infra_level,
        state_active_control: view.state_active_control,
        state_is_active_control: view.state_is_active_control,
        state_mods_dirty: view.state_mods_dirty,
        nation_stability_bp: view.nation_stability_bp,
    };
    let (active_processed, _) = step_daily_active_control(&mut ctrl);
    if view.date.is_first_of_month() {
        step_monthly_nation_economy(view);
    }
    active_processed
}

#[inline]
fn next_control_bp(
    s: usize,
    state_owner: &[NationId],
    state_control_bp: &[u16],
    state_infra_level: &[u8],
    nation_stability_bp: &[u16],
    nation_cap: usize,
) -> u16 {
    let owner_idx = (state_owner[s].0 as usize).min(nation_cap);
    let stability_bonus =
        u16::from((nation_stability_bp[owner_idx] / 2_000) as u8).saturating_mul(3);
    let infra_bonus = u16::from(state_infra_level[s]).saturating_mul(4);
    let step_bp = 15u16
        .saturating_add(infra_bonus)
        .saturating_add(stability_bonus);
    state_control_bp[s].saturating_add(step_bp).min(MAX_BP)
}

/// Advances recovering states by one day. Returns `(active_processed, states_whose_control_changed)`.
pub fn step_daily_active_control(view: &mut DailyControlView<'_>) -> (usize, Vec<StateId>) {
    let mut state_changed = Vec::new();
    let mut updates = Vec::new();
    let (processed, any_changed) =
        step_daily_active_control_into(view, &mut state_changed, &mut updates);
    if !any_changed {
        return (processed, Vec::new());
    }
    let changed = state_changed
        .iter()
        .enumerate()
        .filter_map(|(s, &ch)| ch.then_some(StateId(s as u16)))
        .collect();
    (processed, changed)
}

/// Scratch-backed daily active control convergence marking `state_changed[s]` without per-tick allocs.
pub(crate) fn step_daily_active_control_into(
    view: &mut DailyControlView<'_>,
    state_changed: &mut Vec<bool>,
    updates: &mut Vec<(usize, u16)>,
) -> (usize, bool) {
    let active_len = view.state_active_control.len();
    if active_len == 0 {
        return (0, false);
    }

    let state_count = view.state_control_bp.len();
    if state_changed.len() < state_count {
        state_changed.resize(state_count, false);
    }
    state_changed[..state_count].fill(false);

    let nation_cap = view.nation_stability_bp.len().saturating_sub(1);
    let mut any_changed = false;

    if active_len < PAR_THRESHOLD {
        let state_owner = view.state_owner;
        let state_control_bp = &mut *view.state_control_bp;
        let state_infra_level = view.state_infra_level;
        let state_is_active_control = &mut *view.state_is_active_control;
        let state_mods_dirty = &mut *view.state_mods_dirty;
        let nation_stability_bp = view.nation_stability_bp;

        view.state_active_control.retain(|&state| {
            let s = state.0 as usize;
            let next_bp = next_control_bp(
                s,
                state_owner,
                state_control_bp,
                state_infra_level,
                nation_stability_bp,
                nation_cap,
            );
            if state_control_bp[s] != next_bp {
                state_control_bp[s] = next_bp;
                state_mods_dirty[s] = true;
                state_changed[s] = true;
                any_changed = true;
            }
            if next_bp >= MAX_BP {
                state_is_active_control[s] = false;
                false
            } else {
                state_is_active_control[s]
            }
        });
        return (active_len, any_changed);
    }

    let state_owner = view.state_owner;
    let state_control_bp = &*view.state_control_bp;
    let state_infra_level = view.state_infra_level;
    let nation_stability_bp = view.nation_stability_bp;

    // Gather-Compute-Scatter preserving exact order of `active_control_states`.
    view.state_active_control
        .par_iter()
        .map(|&st| {
            let s = st.0 as usize;
            (
                s,
                next_control_bp(
                    s,
                    state_owner,
                    state_control_bp,
                    state_infra_level,
                    nation_stability_bp,
                    nation_cap,
                ),
            )
        })
        .collect_into_vec(updates);

    let mut write_idx = 0usize;
    for &(s, next_bp) in updates.iter() {
        if view.state_control_bp[s] != next_bp {
            view.state_control_bp[s] = next_bp;
            view.state_mods_dirty[s] = true;
            state_changed[s] = true;
            any_changed = true;
        }
        if next_bp >= MAX_BP {
            view.state_is_active_control[s] = false;
        }
        if view.state_is_active_control[s] {
            view.state_active_control[write_idx] = StateId(s as u16);
            write_idx += 1;
        }
    }
    view.state_active_control.truncate(write_idx);

    (active_len, any_changed)
}

pub fn step_monthly_nation_economy(view: &mut EconomyView<'_>) {
    let mut monthly_deltas = Vec::new();
    step_monthly_nation_economy_with_scratch(view, &mut monthly_deltas);
}

pub(crate) fn step_monthly_nation_economy_with_scratch(
    view: &mut EconomyView<'_>,
    monthly_deltas: &mut Vec<(usize, i64, i64, i64, i64)>,
) {
    let state_count = view.state_owner.len();
    let nation_count = view.nation_money.len();
    if state_count == 0 || nation_count == 0 {
        return;
    }

    if state_count < PAR_THRESHOLD {
        for s in 0..state_count {
            let owner_idx = (view.state_owner[s].0 as usize).min(nation_count - 1);
            let pop_growth = (view.state_population[s].max(0) / 2_000).max(0);
            if pop_growth > 0 {
                view.state_population[s] = view.state_population[s].saturating_add(pop_growth);
                view.state_mods_dirty[s] = true;
            }
            view.nation_money[owner_idx] =
                view.nation_money[owner_idx].saturating_add(view.state_monthly_tax[s].max(0));
            view.nation_material[owner_idx] = view.nation_material[owner_idx]
                .saturating_add(view.state_monthly_material[s].max(0));
            view.nation_manpower[owner_idx] = view.nation_manpower[owner_idx]
                .saturating_add(view.state_monthly_manpower[s].max(0));
        }
        for pp in view.nation_political_power.iter_mut() {
            *pp = pp.saturating_add(5);
        }
        return;
    }

    let state_owner = view.state_owner;
    let state_population = &*view.state_population;
    let state_monthly_tax = view.state_monthly_tax;
    let state_monthly_material = view.state_monthly_material;
    let state_monthly_manpower = view.state_monthly_manpower;

    let compute_monthly_state = |s: usize| -> (usize, i64, i64, i64, i64) {
        let owner_idx = (state_owner[s].0 as usize).min(nation_count - 1);
        // Gentle deterministic monthly population growth (+0.05% = 5 / 10_000, strictly non-negative).
        let pop_growth = (state_population[s].max(0) / 2_000).max(0);
        (
            owner_idx,
            state_monthly_tax[s].max(0),
            state_monthly_material[s].max(0),
            state_monthly_manpower[s].max(0),
            pop_growth,
        )
    };

    // Gather-Compute phase: parallel above PAR_THRESHOLD, preserving exact state index order `0..state_count`.
    (0..state_count)
        .into_par_iter()
        .map(compute_monthly_state)
        .collect_into_vec(monthly_deltas);

    // Ordered deterministic Scatter-Reduction phase: bit-identical across 1, 2, 4, 8 threads.
    for (s, &(owner_idx, tax, material, manpower, pop_growth)) in monthly_deltas.iter().enumerate()
    {
        if pop_growth > 0 {
            view.state_population[s] = view.state_population[s].saturating_add(pop_growth);
            view.state_mods_dirty[s] = true;
        }
        view.nation_money[owner_idx] = view.nation_money[owner_idx].saturating_add(tax);
        view.nation_material[owner_idx] = view.nation_material[owner_idx].saturating_add(material);
        view.nation_manpower[owner_idx] = view.nation_manpower[owner_idx].saturating_add(manpower);
    }

    for pp in view.nation_political_power.iter_mut() {
        *pp = pp.saturating_add(5);
    }
}
