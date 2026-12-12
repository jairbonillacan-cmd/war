#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Pure synchronous deterministic simulation core for Kuro Engine (Total Horizon — Devand).
//!
//! Architectural constraints (ADR-002, ADR-013):
//! - Zero graphics, threading, or presentation dependencies.
//! - Zero floating-point arithmetic (`f32`/`f64`).
//! - `WorldState` contains strictly deterministic simulation state (zero UI/session/catalog fields).
//! - Internal subsystems operate exclusively through zero-cost Split Borrow Table Views.

mod checksum;
pub mod combat;
pub mod combat_eval;
mod combat_step;
mod commands;
mod commands_diplo;
pub mod corps;
pub mod country;
mod country_view;
pub mod diplomacy;
mod diplomacy_view;
pub mod economy;
pub mod events;
mod events_effects;
mod events_view;
pub mod frontline;
mod init;
mod invariants;
pub mod logistics;
pub mod lut;
pub mod map_views;
pub mod modifiers;
pub mod peace;
pub mod production;
pub mod session;
mod step_context;
pub mod supply;
pub mod tables;
pub mod tech;
pub mod weapons;

pub use combat::{
    is_at_war, occupy_location, register_war, step_combat_and_capture, ActiveBattle,
    ActiveCombatTable, CapitalCaptureTimer, CombatView, StoredAlert, CAPITAL_CAPTURE_DAYS,
    ENCIRCLEMENT_CAPTURE_PCT,
};
pub use combat_eval::{
    build_battle_and_alert_views, build_combat_forecast, evaluate_combat_modifiers,
    evaluate_combat_modifiers_with_stats, terrain_defense_bp_for, CombatEvaluation,
};
pub use commands::{apply_sim_command, SimCommandOutcome};
pub use corps::{
    build_corps_views, halt_corps, order_move_corps, step_corps_movement, CorpsMovementView,
    CorpsTable, MAX_BRIGADES, MAX_ENTRENCH_BP, MIN_BRIGADES,
};
pub use country::{
    building_spec, queue_building, set_national_law, step_construction, ConstructionOrder,
    ConstructionView, CountryTable, LAW_CHANGE_PP_COST,
};
pub use country_view::build_nation_country_view;
pub use diplomacy::{
    break_alliance, execute_market_trade, improve_relations, market_quote, propose_alliance,
    DiplomacyTable, ALLIANCE_MIN_RELATIONS, ALLIANCE_PP_COST, ANNEXED_CONTROL_BP,
    CAPITULATION_WARSCORE_BP, IMPROVE_RELATIONS_PP_COST,
};
pub use diplomacy_view::build_nation_diplomacy_view;
pub use economy::{
    step_daily_active_control, step_economy, step_monthly_nation_economy, DailyControlView,
    EconomyView,
};
pub use events::{
    choose_event_option, dismiss_news, fire_event_by_id, step_events_with_context, EventState,
    PendingEvent, ScheduledEvent, StoredNews, StoredTicker,
};
pub use events_view::build_nation_events_view;
pub use frontline::{
    build_frontline_segments, set_frontline_order, step_assisted_frontline, FrontlineView,
};
pub use logistics::{step_logistics, LogisticsView};
pub use lut::{build_color_lut_rgba8, build_map_labels, build_selected_location_view};
pub use modifiers::{flush_dirty_modifiers, ModifierCacheView};
pub use peace::{compute_warscore_bp, execute_peace_treaty, state_annex_cost_bp};
pub use session::{ConsoleLog, SimSessionState};
pub use supply::{
    build_supply_overlay, check_low_supply_corps_alerts, recompute_dirty_supply_networks,
    SupplyDijkstraView, CRITICAL_SUPPLY_ALERT_BP, CUTOFF_SUPPLY_BP, SUPPLY_TARGET_UNSET,
};
pub use tables::{
    LocationHot, NationModifiers, NationTable, StateModifiers, StateTable, ACTIVE_COMBAT,
    ACTIVE_OCCUPATION, ACTIVE_SUPPLY, MAX_BP,
};
pub use tech::{
    build_nation_tech_view, is_tech_unlocked, recruit_corps, start_research, step_tech_research,
    TechTable, TechView, RECRUIT_CORPS_MANPOWER_COST, RECRUIT_CORPS_MONEY_COST,
};
pub use weapons::{
    build_nation_production_view, compute_model_stats, design_weapon_model, nation_brigade_stats,
    set_production_factories, step_corps_reinforcement, step_military_production,
    total_mil_factories_for, ProductionLine, ProductionView, ReinforcementView, WeaponModel,
    WeaponsTable, BASE_LINE_EFFICIENCY_BP, DEFAULT_BRIGADE_STATS,
};

use crate::economy::{step_daily_active_control_into, step_monthly_nation_economy_with_scratch};
use crate::logistics::step_logistics_with_scratch;
use crate::modifiers::flush_dirty_modifiers_with_scratch;
use crate::tables::TickScratch;
use kuro_types::{LocationId, SimDate};
use serde::{Deserialize, Serialize};

/// Threshold above which `rayon` parallelism activates (avoids fork-join overhead on small maps).
pub const PAR_THRESHOLD: usize = 256;

/// Non-persistent telemetry returned by `WorldState::step_day` to verify sleep-state efficiency.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct StepMetrics {
    pub modifiers_recomputed: usize,
    pub active_states_processed: usize,
    pub active_locations_processed: usize,
    pub active_corps_processed: usize,
    pub active_battles_processed: usize,
    pub lut_dirty: bool,
    pub supply_lut_dirty: bool,
    pub corps_dirty: bool,
    pub battles_dirty: bool,
    pub production_dirty: bool,
    pub tech_dirty: bool,
    pub country_dirty: bool,
    pub events_dirty: bool,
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
    pub corps: CorpsTable,
    pub wars: Vec<(kuro_types::NationId, kuro_types::NationId)>,
    pub combat: ActiveCombatTable,
    /// Per-nation 3-axis weapon designs & military production lines (`T-16`, ADR-005).
    pub weapons: WeaponsTable,
    /// Per-nation 10-node Tech Tree state (`T-17`, ADR-006).
    pub tech: TechTable,
    /// Per-nation 3 Laws & 4-Building Construction Queue (`T-18`).
    pub country: CountryTable,
    /// Persistent bilateral relations, alliances & External Market discounts (`T-19`).
    pub diplomacy: DiplomacyTable,
    /// Persistent deterministic bytecode event flags, chains & 3-tier news (`T-20`).
    pub events: EventState,
    /// Consolidated flat stockpile `[nation][family][tier_bucket]` (`ADR-005` zero-bloat).
    pub weapon_stockpile: Vec<[[i32; 3]; 3]>,
    /// Dirty-region supply Dijkstra flags per nation (`T-15` incremental recompute).
    pub supply_dirty_nations: Vec<bool>,
    pub nation_mods: NationModifiers,
    pub state_mods: StateModifiers,
    #[serde(skip)]
    scratch: TickScratch,
}

impl WorldState {
    #[inline]
    pub fn nation_money(&self, nation: kuro_types::NationId) -> i64 {
        self.nations
            .money
            .get(nation.0 as usize)
            .copied()
            .unwrap_or(0)
    }

    #[inline]
    pub fn nation_material(&self, nation: kuro_types::NationId) -> i64 {
        self.nations
            .material
            .get(nation.0 as usize)
            .copied()
            .unwrap_or(0)
    }

    #[inline]
    pub fn nation_manpower(&self, nation: kuro_types::NationId) -> i64 {
        self.nations
            .manpower
            .get(nation.0 as usize)
            .copied()
            .unwrap_or(0)
    }

    #[inline]
    pub fn nation_stability_pct(&self, nation: kuro_types::NationId) -> i32 {
        i32::from(
            self.nations
                .stability_bp
                .get(nation.0 as usize)
                .copied()
                .unwrap_or(0)
                / 100,
        )
    }

    #[inline]
    pub fn nation_political_power(&self, nation: kuro_types::NationId) -> i32 {
        self.nations
            .political_power
            .get(nation.0 as usize)
            .copied()
            .unwrap_or(0)
    }

    #[inline]
    pub fn player_money(&self) -> i64 {
        self.nation_money(kuro_types::NationId(0))
    }

    #[inline]
    pub fn player_material(&self) -> i64 {
        self.nation_material(kuro_types::NationId(0))
    }

    #[inline]
    pub fn player_manpower(&self) -> i64 {
        self.nation_manpower(kuro_types::NationId(0))
    }

    #[inline]
    pub fn player_stability_pct(&self) -> i32 {
        self.nation_stability_pct(kuro_types::NationId(0))
    }

    #[inline]
    pub fn player_political_power(&self) -> i32 {
        self.nation_political_power(kuro_types::NationId(0))
    }

    pub fn mark_all_modifiers_dirty(&mut self) {
        self.nation_mods.mark_all_dirty();
        self.state_mods.mark_all_dirty();
    }

    /// Advances the simulation by one deterministic day using disjoint Split Borrow Views.
    /// Order: daily control recovery -> wake dependent locations -> flush dirty modifiers ->
    /// monthly economy (uses up-to-date modifiers) -> daily logistics -> daily Corps movement.
    pub fn step_day(&mut self) -> StepMetrics {
        self.date = self.date.next_day();
        self.tick_count = self.tick_count.saturating_add(1);

        let mut ctrl_view = DailyControlView {
            state_owner: &self.states.owner,
            state_control_bp: &mut self.states.control_bp,
            state_infra_level: &self.states.infra_level,
            state_active_control: &mut self.states.active_control_states,
            state_is_active_control: &mut self.states.is_active_control,
            state_mods_dirty: &mut self.state_mods.dirty,
            nation_stability_bp: &self.nations.stability_bp,
        };
        let (active_states_processed, any_state_changed) = step_daily_active_control_into(
            &mut ctrl_view,
            &mut self.scratch.state_changed,
            &mut self.scratch.control_updates,
        );

        if any_state_changed {
            let state_changed = &self.scratch.state_changed;
            let locs = &mut self.locations;
            for i in 0..locs.owner.len() {
                if (locs.active_flags[i] & ACTIVE_SUPPLY) != 0 || locs.impassable[i] {
                    continue;
                }
                let s = locs.state_id[i].0 as usize;
                if state_changed.get(s).copied().unwrap_or(false) {
                    let was_sleeping = locs.active_flags[i] == 0;
                    locs.active_flags[i] |= ACTIVE_SUPPLY;
                    if was_sleeping {
                        locs.active_locations.push(LocationId(i as u32));
                    }
                }
            }
        }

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
        let modifiers_recomputed = flush_dirty_modifiers_with_scratch(
            &mut mod_view,
            &mut self.scratch.dirty_states,
            &mut self.scratch.mod_results,
        );

        if self.date.is_first_of_month() {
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
            step_monthly_nation_economy_with_scratch(
                &mut econ_view,
                &mut self.scratch.monthly_deltas,
            );
        }

        let mut logi_view = LogisticsView {
            loc_owner: &self.locations.owner,
            loc_controller: &self.locations.controller,
            loc_state: &self.locations.state_id,
            loc_infra: &self.locations.infra_level,
            loc_impassable: &self.locations.impassable,
            loc_supply_bp: &mut self.locations.supply_bp,
            loc_supply_target_bp: &self.locations.supply_target_bp,
            loc_active_flags: &mut self.locations.active_flags,
            active_locations: &mut self.locations.active_locations,
            state_control_bp: &self.states.control_bp,
        };
        let active_locations_processed =
            step_logistics_with_scratch(&mut logi_view, &mut self.scratch.logistics_updates);

        let mut corps_view = CorpsMovementView {
            loc_supply_bp: &self.locations.supply_bp,
            corps: &mut self.corps,
        };
        let active_corps_processed = step_corps_movement(&mut corps_view);

        StepMetrics {
            modifiers_recomputed,
            active_states_processed,
            active_locations_processed,
            active_corps_processed,
            active_battles_processed: 0,
            lut_dirty: false,
            supply_lut_dirty: false,
            corps_dirty: active_corps_processed > 0,
            battles_dirty: false,
            production_dirty: false,
            tech_dirty: false,
            country_dirty: false,
            events_dirty: false,
        }
    }
}

#[cfg(test)]
use kuro_data::DataCatalog;
#[cfg(test)]
use kuro_map::MapStaticData;
#[cfg(test)]
use kuro_types::NationId;

#[cfg(test)]
mod proptests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_combat;
#[cfg(test)]
mod tests_corps;
#[cfg(test)]
mod tests_country;
#[cfg(test)]
mod tests_diplomacy;
#[cfg(test)]
mod tests_events;
#[cfg(test)]
mod tests_hardening;
#[cfg(test)]
mod tests_lut;
#[cfg(test)]
mod tests_supply;
#[cfg(test)]
mod tests_tech;
#[cfg(test)]
mod tests_weapons;
#[cfg(test)]
mod tests_world_lut;
