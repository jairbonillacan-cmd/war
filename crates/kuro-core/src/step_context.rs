//! Context-aware daily step (`WorldState::step_day_with_context`) coordinating Supply Dijkstra,
//! Assisted Frontline, Combat/Auto-Capture, Military Production, and Corps Reinforcement.

use crate::combat::{initiate_hostile_engagements, step_combat_and_capture, CombatView};
use crate::country::{step_construction, ConstructionView};
use crate::events::step_events_with_context;
use crate::frontline::{step_assisted_frontline, FrontlineView};
use crate::supply::{
    check_low_supply_corps_alerts, recompute_dirty_supply_networks, SupplyDijkstraView,
};
use crate::tech::{step_tech_research, TechView};
use crate::weapons::{
    step_corps_reinforcement, step_military_production, ProductionView, ReinforcementView,
};
use crate::{StepMetrics, WorldState};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::FrontlineOrder;

impl WorldState {
    /// Full deterministic daily step including Supply Dijkstra, Assisted Frontline, Combat,
    /// Encirclements, EU5 Auto-Capture, Military Production, and Corps Reinforcement (`T-14..T-16`).
    pub fn step_day_with_context(
        &mut self,
        map: &MapStaticData,
        catalog: &DataCatalog,
    ) -> StepMetrics {
        let mut supply_lut_dirty = false;
        if self.supply_dirty_nations.iter().any(|&d| d) {
            let mut sv = SupplyDijkstraView {
                loc_owner: &self.locations.owner,
                loc_controller: &self.locations.controller,
                loc_infra: &self.locations.infra_level,
                loc_impassable: &self.locations.impassable,
                loc_supply_bp: &self.locations.supply_bp,
                loc_supply_target_bp: &mut self.locations.supply_target_bp,
                loc_active_flags: &mut self.locations.active_flags,
                active_locations: &mut self.locations.active_locations,
                nation_capital: &self.nations.capital_location,
                nation_supply_range_bp: &self.nations.supply_range_bp,
                supply_dirty_nations: &mut self.supply_dirty_nations,
            };
            supply_lut_dirty |= recompute_dirty_supply_networks(&mut sv, map);
        }

        let has_warfare = !self.wars.is_empty()
            || !self.combat.battles.is_empty()
            || !self.combat.capital_timers.is_empty()
            || !self.combat.alerts.is_empty();
        let mut init_dirty = false;
        let mut frontline_dispatched = 0usize;
        if !self.wars.is_empty()
            && self
                .corps
                .frontline_order
                .iter()
                .any(|&o| o != FrontlineOrder::Manual)
        {
            let mut flv = FrontlineView {
                wars: &self.wars,
                loc_controller: &self.locations.controller,
                loc_supply_bp: &self.locations.supply_bp,
                loc_fort_level: &self.locations.fort_level,
                loc_impassable: &self.locations.impassable,
                state_capital: &self.states.capital,
                corps: &mut self.corps,
            };
            frontline_dispatched = step_assisted_frontline(&mut flv, map, catalog);
        }
        if has_warfare {
            let mut cv = CombatView {
                wars: &self.wars,
                loc_owner: &self.locations.owner,
                loc_controller: &mut self.locations.controller,
                loc_state: &self.locations.state_id,
                loc_supply_bp: &self.locations.supply_bp,
                loc_fort_level: &self.locations.fort_level,
                loc_impassable: &self.locations.impassable,
                loc_active_flags: &mut self.locations.active_flags,
                active_locations: &mut self.locations.active_locations,
                state_owner: &self.states.owner,
                state_capital: &self.states.capital,
                corps: &mut self.corps,
                combat: &mut self.combat,
                weapon_stockpile: &mut self.weapon_stockpile,
                supply_dirty_nations: &mut self.supply_dirty_nations,
            };
            init_dirty = initiate_hostile_engagements(&mut cv);
        }

        let player_mods_dirty = self.nation_mods.dirty.first().copied().unwrap_or(false)
            || self
                .states
                .owner
                .iter()
                .enumerate()
                .any(|(s, &o)| o.0 == 0 && self.state_mods.dirty[s]);
        let mut m = self.step_day();
        m.supply_lut_dirty |= supply_lut_dirty;

        let mut pv = ProductionView {
            nation_material: &mut self.nations.material,
            nation_mil_output_bp: &self.nations.mil_output_bp,
            weapons: &mut self.weapons,
            weapon_stockpile: &mut self.weapon_stockpile,
        };
        m.production_dirty |= step_military_production(&mut pv, catalog);

        let mut tv = TechView {
            tech: &mut self.tech,
            weapons: &mut self.weapons,
            nation_mil_output_bp: &mut self.nations.mil_output_bp,
            nation_supply_range_bp: &mut self.nations.supply_range_bp,
            supply_dirty_nations: &mut self.supply_dirty_nations,
        };
        let (tech_d, tech_prod_d) = step_tech_research(&mut tv, catalog);
        m.tech_dirty |= tech_d;
        m.production_dirty |= tech_prod_d;

        let mut conv = ConstructionView {
            country: &mut self.country,
            state_owner: &self.states.owner,
            state_capital: &self.states.capital,
            state_civ_factories: &mut self.states.civ_factories,
            state_mil_factories: &mut self.states.mil_factories,
            state_infra_level: &mut self.states.infra_level,
            state_mods_dirty: &mut self.state_mods.dirty,
            loc_state: &self.locations.state_id,
            loc_infra_level: &mut self.locations.infra_level,
            loc_fort_level: &mut self.locations.fort_level,
            supply_dirty_nations: &mut self.supply_dirty_nations,
        };
        let (con_d, con_prod_d) = step_construction(&mut conv);
        m.country_dirty |= con_d || player_mods_dirty || m.active_states_processed > 0;
        m.production_dirty |= con_prod_d;

        let mut rv = ReinforcementView {
            loc_supply_bp: &self.locations.supply_bp,
            nation_manpower: &mut self.nations.manpower,
            weapon_stockpile: &mut self.weapon_stockpile,
            corps: &mut self.corps,
        };
        let (reinf_corps, reinf_prod) = step_corps_reinforcement(&mut rv);
        m.corps_dirty |= reinf_corps;
        m.production_dirty |= reinf_prod;

        if has_warfare {
            let mut cv = CombatView {
                wars: &self.wars,
                loc_owner: &self.locations.owner,
                loc_controller: &mut self.locations.controller,
                loc_state: &self.locations.state_id,
                loc_supply_bp: &self.locations.supply_bp,
                loc_fort_level: &self.locations.fort_level,
                loc_impassable: &self.locations.impassable,
                loc_active_flags: &mut self.locations.active_flags,
                active_locations: &mut self.locations.active_locations,
                state_owner: &self.states.owner,
                state_capital: &self.states.capital,
                corps: &mut self.corps,
                combat: &mut self.combat,
                weapon_stockpile: &mut self.weapon_stockpile,
                supply_dirty_nations: &mut self.supply_dirty_nations,
            };
            let (battles, lut_d, corps_d, battles_d) =
                step_combat_and_capture(&mut cv, map, catalog);
            m.active_battles_processed = battles;
            m.lut_dirty |= lut_d;
            m.corps_dirty |= corps_d || init_dirty || frontline_dispatched > 0;
            m.battles_dirty |= battles_d || init_dirty;

            if self.supply_dirty_nations.iter().any(|&d| d) {
                let mut sv = SupplyDijkstraView {
                    loc_owner: &self.locations.owner,
                    loc_controller: &self.locations.controller,
                    loc_infra: &self.locations.infra_level,
                    loc_impassable: &self.locations.impassable,
                    loc_supply_bp: &self.locations.supply_bp,
                    loc_supply_target_bp: &mut self.locations.supply_target_bp,
                    loc_active_flags: &mut self.locations.active_flags,
                    active_locations: &mut self.locations.active_locations,
                    nation_capital: &self.nations.capital_location,
                    nation_supply_range_bp: &self.nations.supply_range_bp,
                    supply_dirty_nations: &mut self.supply_dirty_nations,
                };
                m.supply_lut_dirty |= recompute_dirty_supply_networks(&mut sv, map);
            }
            if check_low_supply_corps_alerts(
                &self.corps,
                &self.wars,
                &self.locations.supply_bp,
                &mut self.combat,
                map,
            ) {
                m.battles_dirty = true;
            }
        }
        if step_events_with_context(self, map, catalog) {
            m.events_dirty = true;
        }
        m
    }
}
