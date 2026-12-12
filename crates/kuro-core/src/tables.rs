//! Cache-friendly Hot/Warm SoA tables, Factorio sleep lists, and Victoria 3 lazy modifier caches (`T-07`).

use kuro_types::{LocationId, NationId, StateId};
use serde::{Deserialize, Serialize};

/// Location wake bit: supply is converging toward target or affected by frontlines.
pub const ACTIVE_SUPPLY: u8 = 1 << 0;
/// Location wake bit: military occupation differs from legal owner.
pub const ACTIVE_OCCUPATION: u8 = 1 << 1;
/// Location wake bit: active combat present (Phase 3).
pub const ACTIVE_COMBAT: u8 = 1 << 2;

/// Maximum valid basis-point value (`10_000 bp = 100.00%`).
pub const MAX_BP: u16 = 10_000;

/// Hot daily-tick SoA columns per tactical location.
/// Peaceful, converged locations have `active_flags[i] == 0` and do ZERO daily work.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocationHot {
    pub owner: Vec<NationId>,
    pub controller: Vec<NationId>,
    pub state_id: Vec<StateId>,
    pub supply_bp: Vec<u16>,
    /// Incremental Dijkstra target supply (`<= 10_000` when computed from CSR graph, `u16::MAX` unset).
    pub supply_target_bp: Vec<u16>,
    pub fort_level: Vec<u8>,
    pub infra_level: Vec<u8>,
    pub impassable: Vec<bool>,
    pub active_flags: Vec<u8>,
    /// Compact active list of awake locations (`active_flags[loc] != 0`).
    pub active_locations: Vec<LocationId>,
}

impl LocationHot {
    pub fn len(&self) -> usize {
        self.owner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.owner.is_empty()
    }

    /// Wakes a sleeping playable location deterministically and sets the requested active bit.
    /// Impassable locations are always exempt and remain asleep.
    pub fn wake_location(&mut self, loc: LocationId, bit: u8) {
        let idx = loc.0 as usize;
        if idx >= self.active_flags.len()
            || bit == 0
            || self.impassable.get(idx).copied().unwrap_or(false)
        {
            return;
        }
        let was_sleeping = self.active_flags[idx] == 0;
        self.active_flags[idx] |= bit;
        if was_sleeping {
            self.active_locations.push(loc);
        }
    }
}

/// Warm SoA columns per administrative State (`32` in Mexico MVP, `~600+` in World v1.0).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StateTable {
    pub owner: Vec<NationId>,
    pub capital: Vec<LocationId>,
    pub population: Vec<i64>,
    pub control_bp: Vec<u16>,
    pub civ_factories: Vec<u16>,
    pub mil_factories: Vec<u16>,
    pub infra_level: Vec<u8>,
    /// Compact Factorio sleep list of states actively recovering territorial control (`control_bp < 10_000`).
    pub active_control_states: Vec<StateId>,
    pub is_active_control: Vec<bool>,
}

impl StateTable {
    pub fn len(&self) -> usize {
        self.owner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.owner.is_empty()
    }

    /// Wakes a state for daily control convergence if it is not already awake.
    pub fn wake_control(&mut self, state: StateId) {
        let idx = state.0 as usize;
        if idx >= self.is_active_control.len() {
            return;
        }
        if !self.is_active_control[idx] {
            self.is_active_control[idx] = true;
            self.active_control_states.push(state);
        }
    }
}

/// SoA columns per sovereign Nation / Faction.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NationTable {
    pub money: Vec<i64>,
    pub material: Vec<i64>,
    pub manpower: Vec<i64>,
    pub stability_bp: Vec<u16>,
    pub political_power: Vec<i32>,
    pub tax_rate_bp: Vec<u16>,
    pub conscription_bp: Vec<u16>,
    pub capital_location: Vec<LocationId>,
    /// Supply range efficiency in bp (`10_000 = 1.0x`, Northwest trait = `11_000`).
    pub supply_range_bp: Vec<u16>,
    /// Military factory output modifier in bp (`10_000 = 1.0x`, Northeast trait = `11_500`).
    pub mil_output_bp: Vec<u16>,
    /// Base production line efficiency in bp (`4_000 = 40%`, Bajio trait = `5_500 = 55%`).
    pub base_prod_eff_bp: Vec<u16>,
}

impl NationTable {
    pub fn len(&self) -> usize {
        self.money.len()
    }

    pub fn is_empty(&self) -> bool {
        self.money.is_empty()
    }
}

/// Victoria 3 DD #76 dirty-flagged cached national modifiers (recomputed ONLY when dirty).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NationModifiers {
    pub dirty: Vec<bool>,
    pub tax_efficiency_bp: Vec<u16>,
    pub industry_efficiency_bp: Vec<u16>,
    pub manpower_recovery_bp: Vec<u16>,
}

impl NationModifiers {
    pub fn new_dirty(nation_count: usize) -> Self {
        Self {
            dirty: vec![true; nation_count],
            tax_efficiency_bp: vec![MAX_BP; nation_count],
            industry_efficiency_bp: vec![MAX_BP; nation_count],
            manpower_recovery_bp: vec![MAX_BP; nation_count],
        }
    }

    pub fn mark_all_dirty(&mut self) {
        self.dirty.fill(true);
    }
}

/// Victoria 3 DD #76 dirty-flagged cached state output modifiers (recomputed ONLY when dirty).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StateModifiers {
    pub dirty: Vec<bool>,
    pub effective_output_bp: Vec<u16>,
    pub monthly_tax_income: Vec<i64>,
    pub monthly_material_output: Vec<i64>,
    pub monthly_manpower_gain: Vec<i64>,
}

impl StateModifiers {
    pub fn new_dirty(state_count: usize) -> Self {
        Self {
            dirty: vec![true; state_count],
            effective_output_bp: vec![MAX_BP; state_count],
            monthly_tax_income: vec![0; state_count],
            monthly_material_output: vec![0; state_count],
            monthly_manpower_gain: vec![0; state_count],
        }
    }

    pub fn mark_all_dirty(&mut self) {
        self.dirty.fill(true);
    }
}

/// Bitmask flags packed into `LogisticsUpdate::flags`.
pub(crate) const UPD_CONVERGED: u8 = 1 << 0;
pub(crate) const UPD_OCCUPIED: u8 = 1 << 1;
pub(crate) const UPD_IMPASSABLE: u8 = 1 << 2;

/// Compact 8-byte gather-compute output for parallel daily logistics updates.
#[derive(Copy, Clone, Debug, Default)]
pub(crate) struct LogisticsUpdate {
    pub(crate) idx: u32,
    pub(crate) next_supply: u16,
    pub(crate) flags: u8,
}

/// Non-persistent reusable scratch buffers eliminating per-tick heap allocations in `WorldState::step_day`.
#[derive(Debug, Default)]
pub(crate) struct TickScratch {
    pub(crate) state_changed: Vec<bool>,
    pub(crate) control_updates: Vec<(usize, u16)>,
    pub(crate) dirty_states: Vec<usize>,
    pub(crate) mod_results: Vec<(usize, u16, i64, i64, i64)>,
    pub(crate) monthly_deltas: Vec<(usize, i64, i64, i64, i64)>,
    pub(crate) logistics_updates: Vec<LogisticsUpdate>,
}

impl Clone for TickScratch {
    fn clone(&self) -> Self {
        Self::default()
    }
}
