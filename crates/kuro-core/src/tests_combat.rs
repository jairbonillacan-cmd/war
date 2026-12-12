//! Tests for T-14 Combat Engine, single-source Hover Forecast, Encirclement 35% Capture,
//! LUT Row 1 Occupation Stripes, and EU5 10-day State Capital Auto-Capture.

use crate::{
    apply_sim_command, build_color_lut_rgba8, build_combat_forecast, evaluate_combat_modifiers,
    WorldState, CAPITAL_CAPTURE_DAYS,
};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{CorpsId, ForecastVerdict, LocationId, MapMode, NationId, SimCommand};

#[test]
fn combat_forecast_matches_live_battle_modifiers_and_flanking_ratio() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    // Declare war Northeast (0) vs North (3) and place attacker adjacent to Saltillo / Coahuila.
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DeclareWar {
            attacker: NationId(0),
            defender: NationId(3),
        },
    );
    let mty = world.corps.location[0];
    // Find an adjacent hostile location belonging to North (3).
    let target = map
        .graph
        .neighbor_range(mty)
        .map(|e| map.graph.neighbors[e])
        .find(|&nb| world.locations.controller[nb.0 as usize] == NationId(3));
    assert!(target.is_some(), "Monterrey must border North (3)");
    let target = target.unwrap_or(LocationId(1));

    // Place a single controlled duel: attacker Corps 0 at Monterrey vs 1 weaker enemy Corps at `target`.
    world.corps = crate::CorpsTable::default();
    let _ = world.corps.spawn(NationId(0), mty, [3, 1, 1], 0);
    let def_id = world.corps.spawn(NationId(3), target, [3, 0, 0], 500);
    assert!(def_id.is_some());

    let fc = build_combat_forecast(
        &world.corps,
        &world.wars,
        &world.locations.controller,
        &world.locations.supply_bp,
        &world.locations.fort_level,
        &world.locations.impassable,
        &[CorpsId(0)],
        Some(target),
        &map,
        &catalog,
    );
    assert!(
        fc.is_some(),
        "Hovering adjacent hostile loc must produce CombatForecastView"
    );
    let fc = fc.unwrap_or_default();
    assert!(fc.ratio_bp >= 8_000);

    // Direct call to single-source evaluate_combat_modifiers must match forecast bit-for-bit.
    let def_slot = world
        .corps
        .index_of(def_id.unwrap_or(CorpsId(99)))
        .unwrap_or(0);
    let eval = evaluate_combat_modifiers(
        &[0],
        &[def_slot],
        &world.corps,
        crate::terrain_defense_bp_for(&map, &catalog, target),
        world.locations.fort_level[target.0 as usize],
        world.locations.supply_bp[mty.0 as usize],
        world.locations.supply_bp[target.0 as usize],
        1,
    );
    assert_eq!(fc.ratio_bp, eval.ratio_bp);
    assert_eq!(fc.verdict, eval.verdict);
    assert_eq!(fc.top_modifiers, eval.top_modifiers);

    // Attacking into `target` opens an active battle, then defeats the weaker defender cleanly.
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MoveCorps {
            corps_id: CorpsId(0),
            target,
            append_queue: false,
        },
    );
    let m1 = world.step_day_with_context(&map, &catalog);
    assert!(
        m1.active_battles_processed >= 1
            || world.locations.controller[target.0 as usize] == NationId(0)
    );

    for _ in 0..20 {
        let _ = world.step_day_with_context(&map, &catalog);
        if world.locations.controller[target.0 as usize] == NationId(0) {
            break;
        }
    }
    assert_eq!(world.locations.controller[target.0 as usize], NationId(0));

    // Verify LUT Row 1 alpha == 255 for the newly occupied location in Political mode.
    let lut = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Political, None, None);
    let stride = map.total_location_count() * 4;
    let r1_alpha = lut[stride + (target.0 as usize) * 4 + 3];
    assert_eq!(
        r1_alpha, 255,
        "Occupied location MUST render LUT Row 1 stripes"
    );
}

#[test]
fn encirclement_destroys_pocket_and_captures_35_percent_weapons() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DeclareWar {
            attacker: NationId(0),
            defender: NationId(3),
        },
    );

    let pocket_loc = LocationId(1);
    // Surround every passable neighbor of `pocket_loc` with attacker NationId(0) control!
    let mut atk_origin = LocationId(0);
    for e in map.graph.neighbor_range(pocket_loc) {
        let nb = map.graph.neighbors[e];
        if !world.locations.impassable[nb.0 as usize] {
            world.locations.controller[nb.0 as usize] = NationId(0);
            atk_origin = nb;
        }
    }
    world.locations.controller[pocket_loc.0 as usize] = NationId(3);
    // Clear existing corps so only our controlled test duel runs.
    world.corps = crate::CorpsTable::default();
    let atk1 = world
        .corps
        .spawn(NationId(0), atk_origin, [3, 1, 1], 0)
        .unwrap_or(CorpsId(0));
    let atk2 = world
        .corps
        .spawn(NationId(0), atk_origin, [3, 1, 1], 0)
        .unwrap_or(CorpsId(1));
    let def = world
        .corps
        .spawn(NationId(3), pocket_loc, [2, 1, 1], 0)
        .unwrap_or(CorpsId(2));

    for c in [atk1, atk2] {
        let _ = apply_sim_command(
            &mut world,
            &map,
            &catalog,
            SimCommand::MoveCorps {
                corps_id: c,
                target: pocket_loc,
                append_queue: false,
            },
        );
    }
    // Pause production lines during isolated encirclement capture measurement.
    for line in &mut world.weapons.lines[0] {
        line.assigned_factories = 0;
    }
    let stock_before = world.weapon_stockpile[0];
    for _ in 0..25 {
        let _ = world.step_day_with_context(&map, &catalog);
        if world.corps.index_of(def).is_none() {
            break;
        }
    }
    assert!(
        world.corps.index_of(def).is_none(),
        "Encircled Corps with 0 retreat neighbors MUST surrender and be destroyed"
    );
    // 35% of [2 Inf, 1 Art, 1 Arm] * 100 = [70, 35, 35] captured into attacker flat stockpile!
    assert_eq!(world.weapon_stockpile[0][0][0] - stock_before[0][0], 70);
    assert_eq!(world.weapon_stockpile[0][1][0] - stock_before[1][0], 35);
    assert_eq!(world.weapon_stockpile[0][2][0] - stock_before[2][0], 35);
    assert_eq!(world.verify_invariants(), Ok(()));
}

#[test]
fn eu5_state_capital_autocapture_flips_unfortified_jalisco_and_blocks_when_fortified() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DeclareWar {
            attacker: NationId(0),
            defender: NationId(4), // West (Guadalajara / Jalisco)
        },
    );

    let jalisco_sid = map
        .find_state_by_key("state_jalisco")
        .unwrap_or(kuro_types::StateId(0));
    let gdl_loc = map.state_capital[jalisco_sid.0 as usize];
    let jalisco_locs: Vec<LocationId> = (0..world.locations.len())
        .filter(|&i| world.locations.state_id[i] == jalisco_sid && !world.locations.impassable[i])
        .map(|i| LocationId(i as u32))
        .collect();
    assert!(
        jalisco_locs.len() >= 2,
        "Jalisco must have capital + surrounding locations"
    );

    // Remove enemy Corps from Jalisco so capital capture is uncontested.
    world.corps = crate::CorpsTable::default();
    let _ = world.corps.spawn(NationId(0), gdl_loc, [3, 1, 1], 0);

    // Case A: Fortification Lv 1 on another Jalisco location BLOCKS EU5 auto-capture!
    let other_loc = jalisco_locs
        .iter()
        .copied()
        .find(|&l| l != gdl_loc)
        .unwrap_or(gdl_loc);
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetFortLevel {
            location: other_loc,
            level: 1,
        },
    );
    let _ = world.step_day_with_context(&map, &catalog);
    assert_eq!(world.locations.controller[gdl_loc.0 as usize], NationId(0));
    assert!(
        world.combat.capital_timers.is_empty(),
        "Enemy fort >= 1 in Jalisco MUST block EU5 auto-capture timer"
    );

    // Case B: Clear fort and re-occupy capital -> 10-day timer flips all uncontested Jalisco!
    world.locations.controller[gdl_loc.0 as usize] = NationId(4);
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetFortLevel {
            location: other_loc,
            level: 0,
        },
    );
    let _ = world.step_day_with_context(&map, &catalog);
    assert_eq!(world.combat.capital_timers.len(), 1);
    for _ in 0..CAPITAL_CAPTURE_DAYS {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    for &l in &jalisco_locs {
        assert_eq!(
            world.locations.controller[l.0 as usize],
            NationId(0),
            "All uncontested Jalisco locations MUST auto-capture after 10 days (failed on loc {})",
            l.0
        );
    }
    assert_eq!(
        ForecastVerdict::from_ratio_bp(13_000),
        ForecastVerdict::ClearAdvantage
    );
    assert_eq!(
        ForecastVerdict::from_ratio_bp(10_000),
        ForecastVerdict::Contested
    );
    assert_eq!(
        ForecastVerdict::from_ratio_bp(7_500),
        ForecastVerdict::Disadvantage
    );
}
