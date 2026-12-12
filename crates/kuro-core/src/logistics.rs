//! Active-list sleep-state logistics and supply convergence via Split Borrow Views (`T-07`).
//!
//! Factorio sleep-state pattern: peaceful locations at steady-state supply are absent from
//! `active_locations` and consume ZERO daily CPU cycles.

use crate::tables::{ACTIVE_OCCUPATION, ACTIVE_SUPPLY, MAX_BP};
use crate::PAR_THRESHOLD;
use kuro_types::{LocationId, NationId, StateId};
use rayon::prelude::*;

const DAILY_SUPPLY_STEP_BP: u16 = 250;

/// Disjoint zero-cost split-borrow view for daily logistics supply convergence (ADR-013).
/// The borrow checker physically forbids touching economy treasuries, population, or modifiers here.
pub struct LogisticsView<'a> {
    pub loc_owner: &'a [NationId],
    pub loc_controller: &'a [NationId],
    pub loc_state: &'a [StateId],
    pub loc_infra: &'a [u8],
    pub loc_impassable: &'a [bool],
    pub loc_supply_bp: &'a mut [u16],
    pub loc_active_flags: &'a mut [u8],
    pub active_locations: &'a mut Vec<LocationId>,
    pub state_control_bp: &'a [u16],
}

/// Steps supply convergence strictly for awake locations in `active_locations`.
/// Uses `rayon` Gather-Compute-Scatter when `active_locations.len() >= PAR_THRESHOLD`.
/// Returns the number of awake locations processed (`0` in peaceful steady state).
pub fn step_logistics(view: &mut LogisticsView<'_>) -> usize {
    let active_len = view.active_locations.len();
    if active_len == 0 {
        return 0;
    }

    let loc_owner = view.loc_owner;
    let loc_controller = view.loc_controller;
    let loc_state = view.loc_state;
    let loc_infra = view.loc_infra;
    let loc_impassable = view.loc_impassable;
    let loc_supply_bp = &*view.loc_supply_bp;
    let state_control_bp = view.state_control_bp;
    let state_cap = state_control_bp.len().saturating_sub(1);

    let compute_loc = |loc: LocationId| -> (usize, u16, bool, bool, bool) {
        let idx = loc.0 as usize;
        if loc_impassable[idx] {
            return (idx, 0, true, false, true);
        }
        let occupied = loc_owner[idx] != loc_controller[idx];
        let s = (loc_state[idx].0 as usize).min(state_cap);
        let control_bonus = state_control_bp[s] / 10; // up to +1_000 bp
        let infra_bonus = u16::from(loc_infra[idx]).saturating_mul(400);

        let target_bp = if occupied {
            4_500u16.saturating_add(infra_bonus).min(8_000)
        } else {
            7_000u16
                .saturating_add(infra_bonus)
                .saturating_add(control_bonus)
                .min(MAX_BP)
        };

        let cur = loc_supply_bp[idx];
        let next = if cur < target_bp {
            cur.saturating_add(DAILY_SUPPLY_STEP_BP).min(target_bp)
        } else if cur > target_bp {
            cur.saturating_sub(DAILY_SUPPLY_STEP_BP).max(target_bp)
        } else {
            cur
        };

        let supply_converged = next == target_bp;
        (idx, next, supply_converged, occupied, false)
    };

    // Gather-Compute phase: parallel above PAR_THRESHOLD, preserving exact deterministic order.
    let updates: Vec<(usize, u16, bool, bool, bool)> = if active_len >= PAR_THRESHOLD {
        view.active_locations
            .par_iter()
            .map(|&loc| compute_loc(loc))
            .collect()
    } else {
        view.active_locations
            .iter()
            .map(|&loc| compute_loc(loc))
            .collect()
    };

    // Ordered Scatter phase: update supply and put converged peaceful locations back to sleep.
    for (idx, next_supply, supply_converged, occupied, impassable) in updates {
        view.loc_supply_bp[idx] = next_supply;
        if impassable {
            view.loc_active_flags[idx] = 0;
            continue;
        }
        if supply_converged {
            view.loc_active_flags[idx] &= !ACTIVE_SUPPLY;
        }
        if occupied {
            view.loc_active_flags[idx] |= ACTIVE_OCCUPATION;
        } else {
            view.loc_active_flags[idx] &= !ACTIVE_OCCUPATION;
        }
    }

    let flags = &view.loc_active_flags;
    view.active_locations
        .retain(|loc| flags[loc.0 as usize] != 0);

    active_len
}
