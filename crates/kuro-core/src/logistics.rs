//! Active-list sleep-state logistics and supply convergence via Split Borrow Views (`T-07`).
//!
//! Factorio sleep-state pattern: peaceful locations at steady-state supply are absent from
//! `active_locations` and consume ZERO daily CPU cycles.

use crate::tables::{
    LogisticsUpdate, ACTIVE_OCCUPATION, ACTIVE_SUPPLY, MAX_BP, UPD_CONVERGED, UPD_IMPASSABLE,
    UPD_OCCUPIED,
};
use crate::PAR_THRESHOLD;
use kuro_types::{LocationId, NationId, StateId};
use rayon::prelude::*;

const DAILY_SUPPLY_STEP_BP: u16 = 250;
const DIJKSTRA_SUPPLY_STEP_BP: u16 = 500;
const STARVATION_DROP_STEP_BP: u16 = 1_200;

/// Disjoint zero-cost split-borrow view for daily logistics supply convergence (ADR-013).
/// The borrow checker physically forbids touching economy treasuries, population, or modifiers here.
pub struct LogisticsView<'a> {
    pub loc_owner: &'a [NationId],
    pub loc_controller: &'a [NationId],
    pub loc_state: &'a [StateId],
    pub loc_infra: &'a [u8],
    pub loc_impassable: &'a [bool],
    pub loc_supply_bp: &'a mut [u16],
    pub loc_supply_target_bp: &'a [u16],
    pub loc_active_flags: &'a mut [u8],
    pub active_locations: &'a mut Vec<LocationId>,
    pub state_control_bp: &'a [u16],
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn compute_loc_update(
    loc: LocationId,
    loc_owner: &[NationId],
    loc_controller: &[NationId],
    loc_state: &[StateId],
    loc_infra: &[u8],
    loc_impassable: &[bool],
    loc_supply_bp: &[u16],
    loc_supply_target_bp: &[u16],
    state_control_bp: &[u16],
    state_cap: usize,
) -> LogisticsUpdate {
    let idx = loc.0 as usize;
    if loc_impassable[idx] {
        return LogisticsUpdate {
            idx: loc.0,
            next_supply: 0,
            flags: UPD_IMPASSABLE | UPD_CONVERGED,
        };
    }
    let occupied = loc_owner[idx] != loc_controller[idx];
    let graph_target = loc_supply_target_bp
        .get(idx)
        .copied()
        .unwrap_or(crate::supply::SUPPLY_TARGET_UNSET);
    let (target_bp, step_bp) = if graph_target <= MAX_BP {
        let cur = loc_supply_bp[idx];
        let step = if cur > graph_target && graph_target < 3_000 {
            STARVATION_DROP_STEP_BP
        } else {
            DIJKSTRA_SUPPLY_STEP_BP
        };
        (graph_target, step)
    } else {
        let s = (loc_state[idx].0 as usize).min(state_cap);
        let control_bonus = state_control_bp[s] / 10; // up to +1_000 bp
        let infra_bonus = u16::from(loc_infra[idx]).saturating_mul(400);
        let fallback = if occupied {
            4_500u16.saturating_add(infra_bonus).min(8_000)
        } else {
            7_000u16
                .saturating_add(infra_bonus)
                .saturating_add(control_bonus)
                .min(MAX_BP)
        };
        (fallback, DAILY_SUPPLY_STEP_BP)
    };

    let cur = loc_supply_bp[idx];
    let next = if cur < target_bp {
        cur.saturating_add(step_bp).min(target_bp)
    } else if cur > target_bp {
        cur.saturating_sub(step_bp).max(target_bp)
    } else {
        cur
    };

    let mut flags = 0u8;
    if next == target_bp {
        flags |= UPD_CONVERGED;
    }
    if occupied {
        flags |= UPD_OCCUPIED;
    }
    LogisticsUpdate {
        idx: loc.0,
        next_supply: next,
        flags,
    }
}

#[inline]
fn apply_loc_update(
    loc_supply_bp: &mut [u16],
    loc_active_flags: &mut [u8],
    upd: LogisticsUpdate,
) -> bool {
    let idx = upd.idx as usize;
    loc_supply_bp[idx] = upd.next_supply;
    let new_flags = if (upd.flags & UPD_IMPASSABLE) != 0 {
        0
    } else {
        let mut f = loc_active_flags[idx];
        if (upd.flags & UPD_CONVERGED) != 0 {
            f &= !ACTIVE_SUPPLY;
        }
        if (upd.flags & UPD_OCCUPIED) != 0 {
            f |= ACTIVE_OCCUPATION;
        } else {
            f &= !ACTIVE_OCCUPATION;
        }
        f
    };
    loc_active_flags[idx] = new_flags;
    new_flags != 0
}

/// Steps supply convergence strictly for awake locations in `active_locations`.
/// Uses `rayon` Gather-Compute-Scatter when `active_locations.len() >= PAR_THRESHOLD`.
/// Returns the number of awake locations processed (`0` in peaceful steady state).
pub fn step_logistics(view: &mut LogisticsView<'_>) -> usize {
    let mut updates = Vec::new();
    step_logistics_with_scratch(view, &mut updates)
}

pub(crate) fn step_logistics_with_scratch(
    view: &mut LogisticsView<'_>,
    updates: &mut Vec<LogisticsUpdate>,
) -> usize {
    let active_len = view.active_locations.len();
    if active_len == 0 {
        return 0;
    }

    let state_cap = view.state_control_bp.len().saturating_sub(1);

    // Zero-allocation single-pass sequential path below PAR_THRESHOLD.
    if active_len < PAR_THRESHOLD {
        let loc_owner = view.loc_owner;
        let loc_controller = view.loc_controller;
        let loc_state = view.loc_state;
        let loc_infra = view.loc_infra;
        let loc_impassable = view.loc_impassable;
        let loc_supply_bp = &mut *view.loc_supply_bp;
        let loc_supply_target_bp = view.loc_supply_target_bp;
        let loc_active_flags = &mut *view.loc_active_flags;
        let state_control_bp = view.state_control_bp;

        view.active_locations.retain(|&loc| {
            let upd = compute_loc_update(
                loc,
                loc_owner,
                loc_controller,
                loc_state,
                loc_infra,
                loc_impassable,
                loc_supply_bp,
                loc_supply_target_bp,
                state_control_bp,
                state_cap,
            );
            apply_loc_update(loc_supply_bp, loc_active_flags, upd)
        });
        return active_len;
    }

    let loc_owner = view.loc_owner;
    let loc_controller = view.loc_controller;
    let loc_state = view.loc_state;
    let loc_infra = view.loc_infra;
    let loc_impassable = view.loc_impassable;
    let loc_supply_bp = &*view.loc_supply_bp;
    let loc_supply_target_bp = view.loc_supply_target_bp;
    let state_control_bp = view.state_control_bp;

    // Gather-Compute phase: parallel above PAR_THRESHOLD, preserving exact deterministic order.
    view.active_locations
        .par_iter()
        .map(|&loc| {
            compute_loc_update(
                loc,
                loc_owner,
                loc_controller,
                loc_state,
                loc_infra,
                loc_impassable,
                loc_supply_bp,
                loc_supply_target_bp,
                state_control_bp,
                state_cap,
            )
        })
        .collect_into_vec(updates);

    // Single-pass ordered Scatter + compaction: zero extra pass over `active_locations`.
    let mut write_idx = 0usize;
    for upd in updates.iter().copied() {
        if apply_loc_update(view.loc_supply_bp, view.loc_active_flags, upd) {
            view.active_locations[write_idx] = LocationId(upd.idx);
            write_idx += 1;
        }
    }
    view.active_locations.truncate(write_idx);

    active_len
}
