//! Regression tests for R-07 (complete checksum coverage) and R-16 (kuro-core logic & invariants).

use super::*;
use kuro_map::MapStaticData;
use kuro_types::{NationId, StateId};

#[test]
fn checksum_detects_every_persistent_world_field_mutation() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut base = WorldState::new_from_map(&map, 8, true);
    let _ = base
        .corps
        .spawn(NationId(0), LocationId(0), [3, 1, 1], 1_000);
    let base_chk = base.compute_checksum();

    type WorldMutator = (&'static str, fn(&mut WorldState));
    let mutators: &[WorldMutator] = &[
        ("date", |w| w.date = w.date.next_day()),
        ("tick_count", |w| w.tick_count += 1),
        ("world_seed", |w| w.world_seed ^= 1),
        ("nations.money", |w| w.nations.money[0] += 1),
        ("nations.material", |w| w.nations.material[0] += 1),
        ("nations.manpower", |w| w.nations.manpower[0] += 1),
        ("nations.stability_bp", |w| w.nations.stability_bp[0] -= 1),
        ("nations.political_power", |w| {
            w.nations.political_power[0] += 1
        }),
        ("nations.tax_rate_bp", |w| w.nations.tax_rate_bp[0] += 1),
        ("nations.conscription_bp", |w| {
            w.nations.conscription_bp[0] += 1
        }),
        ("states.owner", |w| w.states.owner[0] = NationId(1)),
        ("states.capital", |w| w.states.capital[0] = LocationId(1)),
        ("states.population", |w| w.states.population[0] += 1),
        ("states.control_bp", |w| w.states.control_bp[0] += 1),
        ("states.civ_factories", |w| w.states.civ_factories[0] += 1),
        ("states.mil_factories", |w| w.states.mil_factories[0] += 1),
        ("states.infra_level", |w| w.states.infra_level[0] += 1),
        ("states.active_control_states", |w| {
            w.states.active_control_states.push(StateId(1));
        }),
        ("states.is_active_control", |w| {
            w.states.is_active_control[1] = !w.states.is_active_control[1];
        }),
        ("locations.owner", |w| w.locations.owner[0] = NationId(1)),
        ("locations.controller", |w| {
            w.locations.controller[0] = NationId(1)
        }),
        ("locations.state_id", |w| {
            w.locations.state_id[0] = StateId(1)
        }),
        ("locations.supply_bp", |w| w.locations.supply_bp[0] += 1),
        ("locations.supply_target_bp", |w| {
            w.locations.supply_target_bp[0] = 5_000;
        }),
        ("nations.capital_location", |w| {
            w.nations.capital_location[0] = LocationId(5);
        }),
        ("nations.supply_range_bp", |w| {
            w.nations.supply_range_bp[0] = 11_000;
        }),
        ("supply_dirty_nations", |w| {
            w.supply_dirty_nations[0] = true;
        }),
        ("nations.mil_output_bp", |w| {
            w.nations.mil_output_bp[0] = 11_500;
        }),
        ("nations.base_prod_eff_bp", |w| {
            w.nations.base_prod_eff_bp[0] = 5_500;
        }),
        ("weapons.models", |w| {
            w.weapons.models[0][0].attack_pts = 4;
        }),
        ("weapons.lines", |w| {
            w.weapons.lines[0][0].assigned_factories = 2;
        }),
        ("tech.completed_mask", |w| {
            w.tech.completed_mask[0] |= 1;
        }),
        ("tech.frontier_level", |w| {
            w.tech.frontier_level[0] += 1;
        }),
        ("country.tax_law", |w| {
            w.country.tax_law[0] = 2;
        }),
        ("country.conscription_law", |w| {
            w.country.conscription_law[0] = 2;
        }),
        ("country.economy_law", |w| {
            w.country.economy_law[0] = 2;
        }),
        ("country.construction_speed_bp", |w| {
            w.country.construction_speed_bp[0] = 11_500;
        }),
        ("country.queues", |w| {
            w.country.queues[0].push(ConstructionOrder {
                state_id: StateId(0),
                building: kuro_types::BuildingKind::CivFactory,
                progress_bp: 0,
                cost_days: 30,
            });
        }),
        ("diplomacy.relations", |w| {
            w.diplomacy.adjust_relations(NationId(0), NationId(1), 10);
        }),
        ("diplomacy.alliances", |w| {
            w.diplomacy.add_alliance(NationId(0), NationId(1));
        }),
        ("diplomacy.market_discount_bp", |w| {
            w.diplomacy.market_discount_bp[0] = 8_500;
        }),
        ("events.world_tension_bp", |w| {
            w.events.world_tension_bp = 500;
        }),
        ("events.fired_total", |w| {
            w.events.fired_total += 1;
        }),
        ("events.scheduled", |w| {
            w.events.scheduled.push(ScheduledEvent {
                fire_day: 30,
                nation: NationId(0),
                event_idx: 0,
            });
        }),
        ("locations.fort_level", |w| w.locations.fort_level[0] += 1),
        ("locations.infra_level", |w| w.locations.infra_level[0] += 1),
        ("locations.impassable", |w| {
            w.locations.impassable[0] = !w.locations.impassable[0]
        }),
        ("locations.active_flags", |w| {
            w.locations.active_flags[1] ^= ACTIVE_SUPPLY
        }),
        ("locations.active_locations", |w| {
            w.locations.active_locations.push(LocationId(1));
        }),
        ("corps.next_id", |w| w.corps.next_id += 1),
        ("corps.location", |w| w.corps.location[0] = LocationId(1)),
        ("corps.brigades", |w| w.corps.brigades[0] = [2, 1, 1]),
        ("corps.org_bp", |w| w.corps.org_bp[0] -= 1),
        ("corps.strength_bp", |w| w.corps.strength_bp[0] -= 1),
        ("corps.entrench_bp", |w| w.corps.entrench_bp[0] += 1),
        ("corps.move_progress_bp", |w| {
            w.corps.move_progress_bp[0] += 1
        }),
        ("corps.in_combat", |w| w.corps.in_combat[0] = true),
    ];

    for &(name, mutate) in mutators {
        let mut w = base.clone();
        mutate(&mut w);
        assert_ne!(
            w.compute_checksum(),
            base_chk,
            "checksum failed to detect mutation to '{name}'"
        );
    }
}

#[test]
fn zero_pop_or_zero_tax_rate_yields_zero_monthly_tax() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);
    world.states.population[0] = 0;
    world.states.control_bp[1] = 0;
    let owner2 = world.states.owner[2].0 as usize;
    world.nations.tax_rate_bp[owner2] = 0;
    world.mark_all_modifiers_dirty();
    world.step_day();

    assert_eq!(
        world.state_mods.monthly_tax_income[0], 0,
        "zero pop => 0 tax"
    );
    assert_eq!(
        world.state_mods.monthly_tax_income[1], 0,
        "zero control => 0 tax"
    );
    assert_eq!(
        world.state_mods.monthly_tax_income[2], 0,
        "zero tax rate => 0 tax"
    );
}

#[test]
fn monthly_economy_uses_same_day_control_recovery_not_1_day_stale() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);
    // Zero out all other states so nation 0 only gets tax from state 0.
    for s in 1..world.states.len() {
        world.states.population[s] = 0;
        world.states.civ_factories[s] = 0;
    }
    world.states.owner[0] = NationId(0);
    world.states.population[0] = 5_000_000;
    world.states.civ_factories[0] = 500;
    world.states.control_bp[0] = 0;
    world.states.wake_control(StateId(0));
    world.mark_all_modifiers_dirty();
    // Advance to Jan 31 (day before Feb 1). Set control back to 0 right before Feb 1.
    // Day 0 is 1900-01-01; after 30 days it is 1900-01-31.
    for _ in 0..30 {
        world.step_day();
    }
    assert_eq!(world.date.to_string(), "1900-01-31");
    world.states.control_bp[0] = 0;
    world.states.wake_control(StateId(0));
    world.mark_all_modifiers_dirty();
    // Flush modifiers at control=0 so cached monthly_tax_income[0] == 0 before Feb 1.
    let mut mod_view = ModifierCacheView {
        nation_stability_bp: &world.nations.stability_bp,
        nation_tax_rate_bp: &world.nations.tax_rate_bp,
        nation_conscription_bp: &world.nations.conscription_bp,
        state_owner: &world.states.owner,
        state_population: &world.states.population,
        state_control_bp: &world.states.control_bp,
        state_civ_factories: &world.states.civ_factories,
        state_infra_level: &world.states.infra_level,
        nation_mods: &mut world.nation_mods,
        state_mods: &mut world.state_mods,
    };
    flush_dirty_modifiers(&mut mod_view);
    assert_eq!(world.state_mods.monthly_material_output[0], 0);

    let mat_before = world.nations.material[0];
    // Next day is 1900-02-01: control recovers from 0 -> >0, then monthly collection must see it!
    world.step_day();
    assert_eq!(world.date.to_string(), "1900-02-01");
    assert!(world.states.control_bp[0] > 0);
    assert!(
        world.nations.material[0] > mat_before,
        "monthly collection on Feb 1 was 1 day stale behind control recovery"
    );
}

#[test]
fn impassable_locations_never_wake_and_control_change_wakes_playable_locations() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let world = WorldState::new_from_map(&map, 8, true);
    for i in 0..world.locations.len() {
        if map.graph.is_node_impassable(LocationId(i as u32)) {
            assert_eq!(world.locations.supply_bp[i], 0, "impassable loc {i} supply");
            assert_eq!(
                world.locations.active_flags[i], 0,
                "impassable loc {i} must sleep"
            );
        }
    }

    // Start peaceful, lower state 0 control, wake state 0 control: its playable locations must wake.
    let mut peaceful = WorldState::new_phase0_demo(&map);
    let loc0 = (0..peaceful.locations.len())
        .find(|&i| {
            peaceful.locations.state_id[i] == StateId(0)
                && !map.graph.is_node_impassable(LocationId(i as u32))
        })
        .unwrap_or(0);
    peaceful.states.control_bp[0] = 5_000;
    peaceful.locations.supply_bp[loc0] = 7_500;
    peaceful.states.wake_control(StateId(0));
    let m = peaceful.step_day();
    assert!(
        m.active_locations_processed > 0,
        "state control recovery must wake sleeping playable locations in that state"
    );
}

#[test]
fn verify_invariants_catches_column_lengths_reverse_membership_and_duplicates() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let base = WorldState::new_phase0_demo(&map);
    assert_eq!(base.verify_invariants(), Ok(()));

    let mut bad_fort = base.clone();
    bad_fort.locations.fort_level.pop();
    assert!(bad_fort.verify_invariants().is_err(), "fort_level mismatch");

    let mut bad_civ = base.clone();
    bad_civ.states.civ_factories.pop();
    assert!(
        bad_civ.verify_invariants().is_err(),
        "civ_factories mismatch"
    );

    let mut bad_nmods = base.clone();
    bad_nmods.nation_mods.dirty.pop();
    assert!(
        bad_nmods.verify_invariants().is_err(),
        "nation_mods mismatch"
    );

    let mut bad_smods = base.clone();
    bad_smods.state_mods.dirty.pop();
    assert!(
        bad_smods.verify_invariants().is_err(),
        "state_mods mismatch"
    );

    // Reverse membership: is_active_control[0] = true but absent from active_control_states
    let mut bad_rev_state = base.clone();
    bad_rev_state.states.is_active_control[0] = true;
    assert!(
        bad_rev_state.verify_invariants().is_err(),
        "missing from active_control_states"
    );

    // Duplicate entry in active_control_states
    let mut bad_dup_state = base.clone();
    bad_dup_state.states.is_active_control[0] = true;
    bad_dup_state.states.active_control_states.push(StateId(0));
    bad_dup_state.states.active_control_states.push(StateId(0));
    assert!(
        bad_dup_state.verify_invariants().is_err(),
        "duplicate in active_control_states"
    );

    // Reverse membership: active_flags[0] != 0 but absent from active_locations
    let mut bad_rev_loc = base.clone();
    bad_rev_loc.locations.active_flags[0] = ACTIVE_SUPPLY;
    assert!(
        bad_rev_loc.verify_invariants().is_err(),
        "missing from active_locations"
    );

    // Duplicate entry in active_locations
    let mut bad_dup_loc = base.clone();
    bad_dup_loc.locations.active_flags[0] = ACTIVE_SUPPLY;
    bad_dup_loc.locations.active_locations.push(LocationId(0));
    bad_dup_loc.locations.active_locations.push(LocationId(0));
    assert!(
        bad_dup_loc.verify_invariants().is_err(),
        "duplicate in active_locations"
    );
}

#[test]
fn try_new_from_scenario_rejects_unknown_state_and_oob_nation() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut cat = DataCatalog::default();
    assert!(WorldState::try_new_from_scenario(&map, &cat).is_err());

    cat.scenarios.push(kuro_data::ScenarioDef {
        id: "test".to_string(),
        era_id: 0,
        start_day_index: 0,
        factions: vec![kuro_data::ScenarioFactionDef {
            nation_id: NationId(0),
            key: "f0".to_string(),
            trait_key: "tr0".to_string(),
            color_rgb: [10, 20, 30],
            capital_state: StateId(0),
            state_keys: vec!["state_does_not_exist".to_string()],
            starting_money: 100,
            starting_material: 50,
            starting_manpower: 1000,
            stability_bp: 7500,
        }],
    });
    assert!(
        WorldState::try_new_from_scenario(&map, &cat).is_err(),
        "unknown st_key must error"
    );

    cat.scenarios[0].factions[0].state_keys = vec!["state_synth_0".to_string()];
    cat.scenarios[0].factions[0].nation_id = NationId(99);
    assert!(
        WorldState::try_new_from_scenario(&map, &cat).is_err(),
        "oob nation_id must error"
    );

    cat.scenarios[0].factions[0].nation_id = NationId(0);
    assert!(WorldState::try_new_from_scenario(&map, &cat).is_ok());
}
