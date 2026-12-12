//! Tests for T-16 3-Axis Weapon Designer, Military Production Lines, Flat Stockpile, and Reinforcement.

use crate::{
    apply_sim_command, build_nation_production_view, evaluate_combat_modifiers_with_stats,
    nation_brigade_stats, WorldState, BASE_LINE_EFFICIENCY_BP,
};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{BrigadeKind, LocationId, NationId, SimCommand};

#[test]
fn design_jaguar_mki_assign_factories_produce_and_reinforce_frontline_corps() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    assert_eq!(catalog.weapon_families.len(), 3);
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    // Northeast (`NationId(0)`) has `+15% mil factory output`; Bajio (`NationId(5)`) has `55%` base eff!
    assert_eq!(world.nations.mil_output_bp[0], 11_500);
    assert_eq!(world.nations.base_prod_eff_bp[5], 5_500);

    // 1. Reject invalid DP (> 6 total or > 5 axis) cleanly without mutating state.
    let bad = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DesignWeaponModel {
            nation: NationId(0),
            family: BrigadeKind::Armor,
            name: "Illegal Tank".to_string(),
            attack_pts: 4,
            defense_pts: 4,
            mass_prod_pts: 0,
        },
    );
    assert!(!bad.production_dirty);

    // 2. Design "Jaguar Mk.I Tank" (4 Attack, 1 Defense, 1 Mass Production = 6/6 DP).
    let prev_armor_curr = world.weapon_stockpile[0][2][0];
    let res = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DesignWeaponModel {
            nation: NationId(0),
            family: BrigadeKind::Armor,
            name: "Jaguar Mk.I Tank".to_string(),
            attack_pts: 4,
            defense_pts: 1,
            mass_prod_pts: 1,
        },
    );
    assert!(res.production_dirty);
    assert_eq!(world.weapons.models[0][2].name, "Jaguar Mk.I Tank");
    // O(1) anti-bloat consolidation shifted old Current -> Previous and reset Current to 0!
    assert_eq!(world.weapon_stockpile[0][2][0], 0);
    assert_eq!(world.weapon_stockpile[0][2][1], prev_armor_curr);
    assert_eq!(
        world.weapons.lines[0][2].efficiency_bp,
        BASE_LINE_EFFICIENCY_BP
    );

    // Give Nuevo Leon 3 mil factories + clear other lines so we can assign 3 factories to Armor!
    world.states.mil_factories[0] = 4;
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetProductionFactories {
            nation: NationId(0),
            family: BrigadeKind::Infantry,
            factories: 1,
        },
    );
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetProductionFactories {
            nation: NationId(0),
            family: BrigadeKind::Artillery,
            factories: 0,
        },
    );
    let assign = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetProductionFactories {
            nation: NationId(0),
            family: BrigadeKind::Armor,
            factories: 3,
        },
    );
    assert!(assign.production_dirty);
    assert_eq!(world.weapons.lines[0][2].assigned_factories, 3);

    // 3. Run 95 days: line efficiency ramps 40% -> 100%, and Jaguar Mk.I tanks accumulate in Current stockpile!
    for _ in 0..95 {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    assert_eq!(
        world.weapons.lines[0][2].efficiency_bp, 10_000,
        "Line efficiency must reach 100% after 90 days"
    );
    assert!(
        world.weapon_stockpile[0][2][0] >= 50,
        "Expected >= 50 Jaguar Mk.I Tanks produced, got {}",
        world.weapon_stockpile[0][2][0]
    );

    // 4. Higher Attack Jaguar Mk.I boosts armored Corps combat power transparently!
    let ne_stats = nation_brigade_stats(&world.weapons, &catalog, NationId(0));
    let north_stats = nation_brigade_stats(&world.weapons, &catalog, NationId(3));
    assert!(
        ne_stats[2][0] > north_stats[2][0],
        "Jaguar Mk.I Tank (atk {}) must outgun stock Armor (atk {})",
        ne_stats[2][0],
        north_stats[2][0]
    );
    let eval_upgraded = evaluate_combat_modifiers_with_stats(
        &[0],
        &[],
        &world.corps,
        ne_stats,
        north_stats,
        0,
        0,
        10_000,
        10_000,
        1,
    );
    let eval_stock = evaluate_combat_modifiers_with_stats(
        &[0],
        &[],
        &world.corps,
        north_stats,
        north_stats,
        0,
        0,
        10_000,
        10_000,
        1,
    );
    assert!(eval_upgraded.attacker_power > eval_stock.attacker_power);

    // 5. Damage frontline Corps 0 (`[3 Inf, 1 Art, 1 Arm]`) and watch tanks reinforce it automatically!
    world.corps.strength_bp[0] = 6_000;
    world.corps.org_bp[0] = 5_000;
    let tanks_before = world.weapon_stockpile[0][2][0];
    for _ in 0..10 {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    assert!(
        world.corps.strength_bp[0] > 6_000,
        "Damaged Corps must automatically reinforce strength"
    );
    assert!(
        world.corps.org_bp[0] > 5_000,
        "Stationary Corps must automatically recover org"
    );
    assert_ne!(
        world.weapon_stockpile[0][2][0], tanks_before,
        "Reinforcement & production must actively cycle flat stockpile"
    );

    let view = build_nation_production_view(
        NationId(0),
        &world.states.owner,
        &world.states.mil_factories,
        &world.nations.mil_output_bp,
        &world.weapons,
        &world.weapon_stockpile,
        &catalog,
    );
    assert_eq!(view.models[2].name, "Jaguar Mk.I Tank");
    assert_eq!(view.lines[2].assigned_factories, 3);
    assert!(view.lines[2].daily_output_x100 > 0);
    assert_eq!(world.verify_invariants(), Ok(()));
    let _ = LocationId(0);
}
