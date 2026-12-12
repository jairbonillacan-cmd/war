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

/// Advances recovering states by one day. Returns `(active_processed, states_whose_control_changed)`.
pub fn step_daily_active_control(view: &mut DailyControlView<'_>) -> (usize, Vec<StateId>) {
    let active_len = view.state_active_control.len();
    if active_len == 0 {
        return (0, Vec::new());
    }

    let state_owner = view.state_owner;
    let state_control_bp = &*view.state_control_bp;
    let state_infra_level = view.state_infra_level;
    let nation_stability_bp = view.nation_stability_bp;
    let nation_cap = nation_stability_bp.len().saturating_sub(1);

    let compute_control = |state: StateId| -> (usize, u16) {
        let s = state.0 as usize;
        let owner_idx = (state_owner[s].0 as usize).min(nation_cap);
        let stability_bonus =
            u16::from((nation_stability_bp[owner_idx] / 2_000) as u8).saturating_mul(3);
        let infra_bonus = u16::from(state_infra_level[s]).saturating_mul(4);
        let step_bp = 15u16
            .saturating_add(infra_bonus)
            .saturating_add(stability_bonus);
        let next_bp = state_control_bp[s].saturating_add(step_bp).min(MAX_BP);
        (s, next_bp)
    };

    // Gather-Compute-Scatter preserving exact order of `active_control_states`.
    let updates: Vec<(usize, u16)> = if active_len >= PAR_THRESHOLD {
        view.state_active_control
            .par_iter()
            .map(|&st| compute_control(st))
            .collect()
    } else {
        view.state_active_control
            .iter()
            .map(|&st| compute_control(st))
            .collect()
    };

    let mut changed_states = Vec::new();
    for (s, next_bp) in updates {
        if view.state_control_bp[s] != next_bp {
            view.state_control_bp[s] = next_bp;
            view.state_mods_dirty[s] = true;
            changed_states.push(StateId(s as u16));
        }
        if next_bp >= MAX_BP {
            view.state_is_active_control[s] = false;
        }
    }

    // Put converged states back to sleep while keeping remaining awake list order deterministic.
    let is_active = &view.state_is_active_control;
    view.state_active_control
        .retain(|st| is_active[st.0 as usize]);

    (active_len, changed_states)
}

pub fn step_monthly_nation_economy(view: &mut EconomyView<'_>) {
    let state_count = view.state_owner.len();
    let nation_count = view.nation_money.len();
    if state_count == 0 || nation_count == 0 {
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
    let monthly_deltas: Vec<(usize, i64, i64, i64, i64)> = if state_count >= PAR_THRESHOLD {
        (0..state_count)
            .into_par_iter()
            .map(compute_monthly_state)
            .collect()
    } else {
        (0..state_count).map(compute_monthly_state).collect()
    };

    // Ordered deterministic Scatter-Reduction phase: bit-identical across 1, 2, 4, 8 threads.
    for (s, (owner_idx, tax, material, manpower, pop_growth)) in
        monthly_deltas.into_iter().enumerate()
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
