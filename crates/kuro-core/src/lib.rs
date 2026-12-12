#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Pure synchronous deterministic simulation core for Kuro Engine (Total Horizon — Devand).
//!
//! Architectural constraints (ADR-002, ADR-013):
//! - Zero graphics, threading, or presentation dependencies.
//! - Zero floating-point arithmetic (`f32`/`f64`).
//! - `WorldState` contains strictly deterministic simulation state (zero UI/session/catalog fields).
//! - Internal subsystems operate exclusively through zero-cost Split Borrow Table Views.

pub mod economy;
mod invariants;
pub mod logistics;
pub mod lut;
pub mod modifiers;
pub mod session;
pub mod tables;

pub use economy::{step_economy, EconomyView};
pub use logistics::{step_logistics, LogisticsView};
pub use lut::{build_color_lut_rgba8, build_map_labels, build_selected_location_view};
pub use modifiers::{flush_dirty_modifiers, ModifierCacheView};
pub use session::{ConsoleLog, SimSessionState};
pub use tables::{
    LocationHot, NationModifiers, NationTable, StateModifiers, StateTable, ACTIVE_COMBAT,
    ACTIVE_OCCUPATION, ACTIVE_SUPPLY, MAX_BP,
};

use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, MapMode, NationId, SimCommand, SimDate, StateId};
use serde::{Deserialize, Serialize};

/// Threshold above which `rayon` parallelism activates (avoids fork-join overhead on small maps).
pub const PAR_THRESHOLD: usize = 256;

/// Non-persistent telemetry returned by `WorldState::step_day` to verify sleep-state efficiency.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct StepMetrics {
    pub modifiers_recomputed: usize,
    pub active_states_processed: usize,
    pub active_locations_processed: usize,
}

/// Central deterministic world state (pure Hot/Warm SoA tables — no UI, session, or static catalogs).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldState {
    pub date: SimDate,
    pub tick_count: u64,
    pub world_seed: u64,
    pub locations: LocationHot,
    pub states: StateTable,
    pub nations: NationTable,
    pub nation_mods: NationModifiers,
    pub state_mods: StateModifiers,
}

impl WorldState {
    /// Builds the 80-location, 32-state, 8-bloc Mexico MVP starter state (starts peaceful/asleep).
    pub fn new_phase0_demo(map: &MapStaticData) -> Self {
        Self::new_from_map(map, 8, false)
    }

    /// Builds a 15,000-location synthetic World benchmark state with active frontier locations
    /// and recovering states so `rayon` Gather-Compute-Scatter runs across multiple threads.
    pub fn new_world_benchmark(map: &MapStaticData) -> Self {
        Self::new_from_map(map, 32, true)
    }

    /// Initializes the *Fragmented Mexico* 8-Bloc scenario from `MapStaticData` and `DataCatalog` (`T-12`).
    pub fn new_from_scenario(map: &MapStaticData, catalog: &DataCatalog) -> Self {
        let Some(scenario) = catalog.scenarios.first() else {
            return Self::new_phase0_demo(map);
        };
        let n_count = scenario.factions.len().max(1) as u16;
        let mut world = Self::new_from_map(map, n_count, false);
        world.date = SimDate::new(scenario.start_day_index);

        for f in &scenario.factions {
            let n = f.nation_id.0 as usize;
            if n < world.nations.len() {
                world.nations.money[n] = f.starting_money;
                world.nations.material[n] = f.starting_material;
                world.nations.manpower[n] = f.starting_manpower;
                world.nations.stability_bp[n] = f.stability_bp.min(MAX_BP);
            }
            for st_key in &f.state_keys {
                if let Some(sid) = map.find_state_by_key(st_key) {
                    let s = sid.0 as usize;
                    if s < world.states.len() {
                        world.states.owner[s] = f.nation_id;
                    }
                }
            }
        }

        // Propagate scenario state ownership and realistic baseline supply to all locations.
        for i in 0..world.locations.len() {
            let s_idx = world.locations.state_id[i].0 as usize;
            let owner = world.states.owner[s_idx];
            world.locations.owner[i] = owner;
            world.locations.controller[i] = owner;

            let loc_id = LocationId(i as u32);
            if map.graph.is_node_impassable(loc_id) {
                world.locations.supply_bp[i] = 0;
            } else {
                let is_cap = map.loc_is_capital.get(i).copied().unwrap_or(false);
                let terrain = map.loc_terrain.get(i).copied().map_or(0, |t| t.0);
                let base_supply: u16 = if is_cap {
                    9_800
                } else {
                    match terrain {
                        4 => 9_400, // Urban hub
                        0 => 8_600, // Plains
                        1 => 8_000, // Hills
                        2 => 7_600, // Forest
                        3 => 6_800, // Jungle
                        5 => 6_200, // Mountain
                        _ => 7_500,
                    }
                };
                world.locations.supply_bp[i] = base_supply;
            }
        }
        world.mark_all_modifiers_dirty();
        world
    }

    /// Initializes deterministic SoA tables from immutable `MapStaticData`.
    pub fn new_from_map(map: &MapStaticData, nation_count: u16, seed_active_front: bool) -> Self {
        let loc_count = map.location_count as usize;
        let state_count = map.state_count.max(1) as usize;
        let n_count = nation_count.max(1) as usize;

        let mut state_owner = Vec::with_capacity(state_count);
        let mut state_population = Vec::with_capacity(state_count);
        let mut state_control_bp = Vec::with_capacity(state_count);
        let mut state_civ = Vec::with_capacity(state_count);
        let mut state_mil = Vec::with_capacity(state_count);
        let mut state_infra = Vec::with_capacity(state_count);
        let mut active_control_states = Vec::new();
        let mut is_active_control = Vec::with_capacity(state_count);

        for s in 0..state_count {
            let macro_id = map
                .state_macro_region
                .get(s)
                .map_or(s % n_count, |m| (m.0 as usize) % n_count);
            state_owner.push(NationId(macro_id as u16));
            state_population.push(350_000 + ((s as i64 % 7) * 80_000));
            let infra = 2 + (s % 4) as u8;
            state_infra.push(infra);
            state_civ.push(2 + (s % 3) as u16);
            state_mil.push(1 + (s % 2) as u16);

            if seed_active_front && s.is_multiple_of(2) {
                // Newly integrated frontier states start at 60% control and converge via sleep lists.
                state_control_bp.push(6_000);
                is_active_control.push(true);
                active_control_states.push(StateId(s as u16));
            } else {
                state_control_bp.push(MAX_BP);
                is_active_control.push(false);
            }
        }

        let mut loc_owner = Vec::with_capacity(loc_count);
        let mut loc_controller = Vec::with_capacity(loc_count);
        let mut loc_state = Vec::with_capacity(loc_count);
        let mut loc_supply_bp = Vec::with_capacity(loc_count);
        let mut loc_fort = Vec::with_capacity(loc_count);
        let mut loc_infra = Vec::with_capacity(loc_count);
        let mut loc_active_flags = Vec::with_capacity(loc_count);
        let mut active_locations = Vec::new();

        for i in 0..loc_count {
            let sid = map.loc_state.get(i).copied().unwrap_or(StateId(0));
            let s_idx = (sid.0 as usize).min(state_count - 1);
            let owner = state_owner[s_idx];
            loc_owner.push(owner);
            loc_controller.push(owner);
            loc_state.push(StateId(s_idx as u16));
            let infra = state_infra[s_idx];
            loc_infra.push(infra);
            loc_fort.push(0);

            if seed_active_front && i.is_multiple_of(10) {
                // Active supply-converging locations exercising `rayon` logistics (>= PAR_THRESHOLD).
                loc_supply_bp.push(5_000);
                loc_active_flags.push(ACTIVE_SUPPLY);
                active_locations.push(LocationId(i as u32));
            } else {
                let steady = 7_000u16
                    .saturating_add(u16::from(infra).saturating_mul(400))
                    .saturating_add(state_control_bp[s_idx] / 10)
                    .min(MAX_BP);
                loc_supply_bp.push(steady);
                loc_active_flags.push(0);
            }
        }

        let nations = NationTable {
            money: vec![1_200; n_count],
            material: vec![450; n_count],
            manpower: vec![120_000; n_count],
            stability_bp: vec![7_500; n_count],
            political_power: vec![50; n_count],
            tax_rate_bp: vec![1_500; n_count],
            conscription_bp: vec![500; n_count],
        };

        Self {
            date: SimDate::START_1900,
            tick_count: 0,
            world_seed: 1900_2100,
            locations: LocationHot {
                owner: loc_owner,
                controller: loc_controller,
                state_id: loc_state,
                supply_bp: loc_supply_bp,
                fort_level: loc_fort,
                infra_level: loc_infra,
                active_flags: loc_active_flags,
                active_locations,
            },
            states: StateTable {
                owner: state_owner,
                capital: map.state_capital.clone(),
                population: state_population,
                control_bp: state_control_bp,
                civ_factories: state_civ,
                mil_factories: state_mil,
                infra_level: state_infra,
                active_control_states,
                is_active_control,
            },
            nations,
            nation_mods: NationModifiers::new_dirty(n_count),
            state_mods: StateModifiers::new_dirty(state_count),
        }
    }

    #[inline]
    pub fn player_money(&self) -> i64 {
        self.nations.money.first().copied().unwrap_or(0)
    }

    #[inline]
    pub fn player_material(&self) -> i64 {
        self.nations.material.first().copied().unwrap_or(0)
    }

    #[inline]
    pub fn player_manpower(&self) -> i64 {
        self.nations.manpower.first().copied().unwrap_or(0)
    }

    #[inline]
    pub fn player_stability_pct(&self) -> i32 {
        i32::from(self.nations.stability_bp.first().copied().unwrap_or(0) / 100)
    }

    #[inline]
    pub fn player_political_power(&self) -> i32 {
        self.nations.political_power.first().copied().unwrap_or(0)
    }

    pub fn mark_all_modifiers_dirty(&mut self) {
        self.nation_mods.mark_all_dirty();
        self.state_mods.mark_all_dirty();
    }

    /// Advances the simulation by one deterministic day using disjoint Split Borrow Views.
    pub fn step_day(&mut self) -> StepMetrics {
        self.date = self.date.next_day();
        self.tick_count = self.tick_count.saturating_add(1);

        let mut mod_view = ModifierCacheView {
            nation_stability_bp: &self.nations.stability_bp,
            nation_tax_rate_bp: &self.nations.tax_rate_bp,
            nation_conscription_bp: &self.nations.conscription_bp,
            state_owner: &self.states.owner,
            state_population: &self.states.population,
            state_control_bp: &self.states.control_bp,
            state_civ_factories: &self.states.civ_factories,
            state_infra_level: &self.states.infra_level,
            nation_mods: &mut self.nation_mods,
            state_mods: &mut self.state_mods,
        };
        let modifiers_recomputed = flush_dirty_modifiers(&mut mod_view);

        let mut econ_view = EconomyView {
            date: self.date,
            state_owner: &self.states.owner,
            state_population: &mut self.states.population,
            state_control_bp: &mut self.states.control_bp,
            state_infra_level: &self.states.infra_level,
            state_active_control: &mut self.states.active_control_states,
            state_is_active_control: &mut self.states.is_active_control,
            state_mods_dirty: &mut self.state_mods.dirty,
            state_monthly_tax: &self.state_mods.monthly_tax_income,
            state_monthly_material: &self.state_mods.monthly_material_output,
            state_monthly_manpower: &self.state_mods.monthly_manpower_gain,
            nation_stability_bp: &self.nations.stability_bp,
            nation_money: &mut self.nations.money,
            nation_material: &mut self.nations.material,
            nation_manpower: &mut self.nations.manpower,
            nation_political_power: &mut self.nations.political_power,
        };
        let active_states_processed = step_economy(&mut econ_view);

        let mut logi_view = LogisticsView {
            loc_owner: &self.locations.owner,
            loc_controller: &self.locations.controller,
            loc_state: &self.locations.state_id,
            loc_infra: &self.locations.infra_level,
            loc_supply_bp: &mut self.locations.supply_bp,
            loc_active_flags: &mut self.locations.active_flags,
            active_locations: &mut self.locations.active_locations,
            state_control_bp: &self.states.control_bp,
        };
        let active_locations_processed = step_logistics(&mut logi_view);

        StepMetrics {
            modifiers_recomputed,
            active_states_processed,
            active_locations_processed,
        }
    }

    /// Convenience LUT wrapper for headless benchmarks (`kuro-headless --bench-module lut`).
    pub fn build_color_lut_rgba8(&self, map_mode: MapMode) -> Vec<u8> {
        let n = self.locations.len();
        let mut lut = vec![0u8; n * 3 * 4];
        let fallback_catalog = DataCatalog::default();
        for i in 0..n {
            let primary_rgb = match map_mode {
                MapMode::Political => {
                    lut::faction_color_rgb(&fallback_catalog, self.locations.owner[i])
                }
                MapMode::Terrain => [150, 165, 110],
                MapMode::Supply => [72, 168, 96],
            };
            let ctrl_rgb = lut::faction_color_rgb(&fallback_catalog, self.locations.controller[i]);
            let p0 = i * 4;
            lut[p0] = primary_rgb[0];
            lut[p0 + 1] = primary_rgb[1];
            lut[p0 + 2] = primary_rgb[2];
            lut[p0 + 3] = 255;
            let p1 = (n + i) * 4;
            lut[p1] = ctrl_rgb[0];
            lut[p1 + 1] = ctrl_rgb[1];
            lut[p1 + 2] = ctrl_rgb[2];
            lut[p1 + 3] = 255;
            let p2 = (2 * n + i) * 4;
            lut[p2 + 3] = 255;
        }
        lut
    }

    /// Computes the deterministic BLAKE3 checksum strictly over simulation-critical state.
    /// UI/session fields (`map_mode`, `observe_mode`, etc.) are excluded by construction.
    pub fn compute_checksum(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.date.day_index.to_le_bytes());
        hasher.update(&self.tick_count.to_le_bytes());
        hasher.update(&self.world_seed.to_le_bytes());

        for &v in &self.nations.money {
            hasher.update(&v.to_le_bytes());
        }
        for &v in &self.nations.material {
            hasher.update(&v.to_le_bytes());
        }
        for &v in &self.nations.manpower {
            hasher.update(&v.to_le_bytes());
        }
        for &v in &self.nations.stability_bp {
            hasher.update(&v.to_le_bytes());
        }
        for &v in &self.nations.political_power {
            hasher.update(&v.to_le_bytes());
        }
        for &v in &self.states.population {
            hasher.update(&v.to_le_bytes());
        }
        for &v in &self.states.control_bp {
            hasher.update(&v.to_le_bytes());
        }
        for &owner in &self.locations.owner {
            hasher.update(&owner.0.to_le_bytes());
        }
        for &ctrl in &self.locations.controller {
            hasher.update(&ctrl.0.to_le_bytes());
        }
        for &supply in &self.locations.supply_bp {
            hasher.update(&supply.to_le_bytes());
        }
        *hasher.finalize().as_bytes()
    }

    pub fn compute_checksum_short_hex(&self) -> String {
        let bytes = self.compute_checksum();
        let mut out = String::with_capacity(16);
        for b in bytes.iter().take(8) {
            use std::fmt::Write;
            let _ = write!(&mut out, "{b:02x}");
        }
        out
    }
}

/// Side-effect signals emitted by `apply_sim_command` so `kuro-runtime` can bump view versions cleanly.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SimCommandOutcome {
    pub log_message: Option<String>,
    pub lut_dirty: bool,
    pub labels_dirty: bool,
}

/// Validates and applies a deterministic gameplay `SimCommand` from a human player, AI actor, or debug tool.
pub fn apply_sim_command(
    world: &mut WorldState,
    _catalog: &DataCatalog,
    cmd: SimCommand,
) -> SimCommandOutcome {
    match cmd {
        SimCommand::GiveResources { money, material } => {
            if let Some(m) = world.nations.money.first_mut() {
                *m = m.saturating_add(money);
            }
            if let Some(mat) = world.nations.material.first_mut() {
                *mat = mat.saturating_add(material);
            }
            SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] resources updated: money={} material={}",
                    world.player_money(),
                    world.player_material()
                )),
                ..SimCommandOutcome::default()
            }
        }
        SimCommand::FireEvent { event_id } => SimCommandOutcome {
            log_message: Some(format!(
                "[kuro] event queued: '{event_id}' (full bytecode runtime activates in T-20)"
            )),
            ..SimCommandOutcome::default()
        },
    }
}

#[cfg(test)]
mod tests;
