//! Deterministic `WorldState` constructors for MVP, World benchmarks, and *Fragmented Mexico*.

use crate::combat::ActiveCombatTable;
use crate::corps::{seed_scenario_corps, CorpsTable};
use crate::country::CountryTable;
use crate::diplomacy::DiplomacyTable;
use crate::events::EventState;
use crate::supply::{recompute_dirty_supply_networks, SupplyDijkstraView, SUPPLY_TARGET_UNSET};
use crate::tables::{
    LocationHot, NationModifiers, NationTable, StateModifiers, StateTable, TickScratch,
    ACTIVE_SUPPLY, MAX_BP,
};
use crate::tech::TechTable;
use crate::weapons::{WeaponsTable, BASE_LINE_EFFICIENCY_BP};
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, NationId, SimDate, StateId};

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
    /// Falls back to `new_phase0_demo` only when `catalog.scenarios` is invalid or empty.
    pub fn new_from_scenario(map: &MapStaticData, catalog: &DataCatalog) -> Self {
        Self::try_new_from_scenario(map, catalog).unwrap_or_else(|_| Self::new_phase0_demo(map))
    }

    /// Strict scenario initializer returning an error on unknown `state_keys` or out-of-bounds `nation_id`.
    pub fn try_new_from_scenario(
        map: &MapStaticData,
        catalog: &DataCatalog,
    ) -> Result<Self, String> {
        let scenario = catalog
            .scenarios
            .first()
            .ok_or_else(|| "catalog contains no starter scenario".to_string())?;
        let n_count = scenario.factions.len().max(1) as u16;
        let mut world = Self::new_from_map(map, n_count, false);
        world.date = SimDate::new(scenario.start_day_index);

        for f in &scenario.factions {
            let n = f.nation_id.0 as usize;
            if n >= world.nations.len() {
                return Err(format!(
                    "scenario faction '{}' has out-of-bounds nation_id {}",
                    f.key, n
                ));
            }
            world.nations.money[n] = f.starting_money;
            world.nations.material[n] = f.starting_material;
            world.nations.manpower[n] = f.starting_manpower;
            world.nations.stability_bp[n] = f.stability_bp.min(MAX_BP);
            for st_key in &f.state_keys {
                let sid = map.find_state_by_key(st_key).ok_or_else(|| {
                    format!(
                        "scenario faction '{}' references unknown state '{st_key}'",
                        f.key
                    )
                })?;
                let s = sid.0 as usize;
                if s >= world.states.len() {
                    return Err(format!("state '{st_key}' id {s} out of bounds"));
                }
                world.states.owner[s] = f.nation_id;
            }
            let cap_s = f.capital_state.0 as usize;
            if cap_s >= world.states.len() || world.states.owner[cap_s] != f.nation_id {
                return Err(format!(
                    "faction '{}' capital_state {} is not owned by that faction",
                    f.key, cap_s
                ));
            }
            if let Some(&cap_loc) = world.states.capital.get(cap_s) {
                world.nations.capital_location[n] = cap_loc;
            }
            if f.trait_key == "trait_northwest" {
                world.nations.supply_range_bp[n] = 11_000;
                world.diplomacy.market_discount_bp[n] = 8_500;
            } else if f.trait_key == "trait_northeast" {
                world.nations.mil_output_bp[n] = 11_500;
            } else if f.trait_key == "trait_bajio" {
                world.nations.base_prod_eff_bp[n] = 5_500;
            } else if f.trait_key == "trait_central_highlands" {
                world.tech.research_speed_bp[n] = 12_000;
            } else if f.trait_key == "trait_west" {
                world.country.construction_speed_bp[n] = 11_500;
            }
        }
        world.diplomacy.seed_from_lore_edges(catalog);
        world.weapons = WeaponsTable::new_for_nations(
            world.nations.len(),
            &world.nations.base_prod_eff_bp,
            catalog,
        );
        // Seed starter flat stockpile & 1 Infantry production line per bloc so industry is live Day 1.
        for n in 0..world.nations.len() {
            world.weapon_stockpile[n] = [[200, 0, 0], [80, 0, 0], [40, 0, 0]];
            let total_mil = crate::weapons::total_mil_factories_for(
                &world.states.owner,
                &world.states.mil_factories,
                NationId(n as u16),
            );
            if total_mil >= 1 {
                world.weapons.lines[n][0].assigned_factories = 1;
            }
            if total_mil >= 2 {
                world.weapons.lines[n][1].assigned_factories = 1;
            }
        }

        // Propagate scenario state ownership to all locations, then compute real Rail/Hub Dijkstra supply.
        for i in 0..world.locations.len() {
            let s_idx = world.locations.state_id[i].0 as usize;
            let owner = world.states.owner[s_idx];
            world.locations.owner[i] = owner;
            world.locations.controller[i] = owner;
            if world.locations.impassable[i] {
                world.locations.supply_bp[i] = 0;
                world.locations.supply_target_bp[i] = 0;
            }
        }
        world.supply_dirty_nations.fill(true);
        let mut sup_view = SupplyDijkstraView {
            loc_owner: &world.locations.owner,
            loc_controller: &world.locations.controller,
            loc_infra: &world.locations.infra_level,
            loc_impassable: &world.locations.impassable,
            loc_supply_bp: &world.locations.supply_bp,
            loc_supply_target_bp: &mut world.locations.supply_target_bp,
            loc_active_flags: &mut world.locations.active_flags,
            active_locations: &mut world.locations.active_locations,
            nation_capital: &world.nations.capital_location,
            nation_supply_range_bp: &world.nations.supply_range_bp,
            supply_dirty_nations: &mut world.supply_dirty_nations,
        };
        let _ = recompute_dirty_supply_networks(&mut sup_view, map);
        // Scenario begins at steady-state Dijkstra supply with all locations peacefully asleep.
        for i in 0..world.locations.len() {
            if !world.locations.impassable[i] && world.locations.supply_target_bp[i] <= MAX_BP {
                world.locations.supply_bp[i] = world.locations.supply_target_bp[i];
            }
            world.locations.active_flags[i] = 0;
        }
        world.locations.active_locations.clear();

        seed_scenario_corps(
            &mut world.corps,
            &world.states.owner,
            &world.locations.owner,
            &world.locations.impassable,
            map,
            catalog,
        );
        world.mark_all_modifiers_dirty();
        Ok(world)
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
        let mut loc_impassable = Vec::with_capacity(loc_count);
        let mut loc_active_flags = Vec::with_capacity(loc_count);
        let mut active_locations = Vec::new();

        for i in 0..loc_count {
            let sid = map.loc_state.get(i).copied().unwrap_or(StateId(0));
            let s_idx = (sid.0 as usize).min(state_count - 1);
            let owner = state_owner[s_idx];
            let impass = map.graph.is_node_impassable(LocationId(i as u32));
            loc_owner.push(owner);
            loc_controller.push(owner);
            loc_state.push(StateId(s_idx as u16));
            let infra = state_infra[s_idx];
            loc_infra.push(infra);
            loc_fort.push(0);
            loc_impassable.push(impass);

            if impass {
                loc_supply_bp.push(0);
                loc_active_flags.push(0);
            } else if seed_active_front && i.is_multiple_of(10) {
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

        let mut nation_capital = vec![LocationId(0); n_count];
        for (n, cap_slot) in nation_capital.iter_mut().enumerate() {
            if let Some(s) = state_owner.iter().position(|&o| o == NationId(n as u16)) {
                if let Some(&cap) = map.state_capital.get(s) {
                    *cap_slot = cap;
                }
            }
        }

        let base_eff = vec![BASE_LINE_EFFICIENCY_BP; n_count];
        let weapons = WeaponsTable::new_for_nations(n_count, &base_eff, &DataCatalog::default());
        let nations = NationTable {
            money: vec![1_200; n_count],
            material: vec![450; n_count],
            manpower: vec![120_000; n_count],
            stability_bp: vec![7_500; n_count],
            political_power: vec![50; n_count],
            tax_rate_bp: vec![1_500; n_count],
            conscription_bp: vec![500; n_count],
            capital_location: nation_capital,
            supply_range_bp: vec![MAX_BP; n_count],
            mil_output_bp: vec![MAX_BP; n_count],
            base_prod_eff_bp: base_eff,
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
                supply_target_bp: vec![SUPPLY_TARGET_UNSET; loc_count],
                fort_level: loc_fort,
                infra_level: loc_infra,
                impassable: loc_impassable,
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
            corps: CorpsTable::default(),
            wars: Vec::new(),
            combat: ActiveCombatTable::default(),
            weapons,
            tech: TechTable::new_for_nations(n_count),
            country: CountryTable::new_for_nations(n_count),
            diplomacy: DiplomacyTable::new_for_nations(n_count),
            events: EventState::new_for_nations(n_count),
            weapon_stockpile: vec![[[0; 3]; 3]; n_count],
            supply_dirty_nations: vec![false; n_count],
            nation_mods: NationModifiers::new_dirty(n_count),
            state_mods: StateModifiers::new_dirty(state_count),
            scratch: TickScratch::default(),
        }
    }
}
