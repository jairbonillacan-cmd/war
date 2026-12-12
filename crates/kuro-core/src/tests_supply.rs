//! Tests for T-15 Rail/Hub Supply Propagation (`LogisticsView`) + Assisted Frontline.

use crate::{
    apply_sim_command, build_color_lut_rgba8, build_frontline_segments, build_supply_overlay,
    evaluate_combat_modifiers, terrain_defense_bp_for, WorldState, CRITICAL_SUPPLY_ALERT_BP,
    CUTOFF_SUPPLY_BP,
};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{AlertKind, CorpsId, FrontlineOrder, LocationId, MapMode, NationId, SimCommand};

#[test]
fn cutting_rail_corridor_turns_enemy_frontline_supply_red_and_breaks_defense() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    // Scenario begins at steady-state Dijkstra supply with all locations sleeping.
    // Durable constraint: zero playable Mexican locations start starving (< 25%) at peace!
    assert!(world.locations.active_locations.is_empty());
    for i in 0..world.locations.len() {
        if !world.locations.impassable[i] {
            assert!(
                world.locations.supply_bp[i] >= CRITICAL_SUPPLY_ALERT_BP,
                "Peaceful playable location {} ({}) started starving at {} bp",
                i,
                map.loc_keys.get(i).map_or("?", String::as_str),
                world.locations.supply_bp[i]
            );
        }
    }
    let mty = LocationId(0); // Monterrey (Northeast national capital)
    let saltillo = LocationId(36); // Saltillo (Coahuila, North)
    let torreon = LocationId(37);
    let piedras = LocationId(38);
    let fresnillo = LocationId(43);
    assert_eq!(world.locations.supply_bp[mty.0 as usize], 10_000);
    assert!(
        world.locations.supply_bp[saltillo.0 as usize] >= 7_000,
        "Connected Saltillo should start with strong supply, got {}",
        world.locations.supply_bp[saltillo.0 as usize]
    );

    // Declare war Northeast (0) vs North (3) and measure baseline combat ratio at Saltillo.
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DeclareWar {
            attacker: NationId(0),
            defender: NationId(3),
        },
    );
    world.corps = crate::CorpsTable::default();
    let _ = world.corps.spawn(NationId(0), mty, [3, 1, 1], 0);
    let _ = world.corps.spawn(NationId(3), saltillo, [3, 1, 0], 1_000);

    let eval_supplied = evaluate_combat_modifiers(
        &[0],
        &[1],
        &world.corps,
        terrain_defense_bp_for(&map, &catalog, saltillo),
        world.locations.fort_level[saltillo.0 as usize],
        world.locations.supply_bp[mty.0 as usize],
        world.locations.supply_bp[saltillo.0 as usize],
        1,
    );

    // Cut Saltillo's supply corridor from Chihuahua by occupying Torreón, Piedras Negras & Fresnillo.
    for cut_loc in [torreon, piedras, fresnillo] {
        world.locations.controller[cut_loc.0 as usize] = NationId(0);
    }
    world.supply_dirty_nations[3] = true;
    world.supply_dirty_nations[0] = true;

    for _ in 0..8 {
        let _ = world.step_day_with_context(&map, &catalog);
    }

    assert_eq!(
        world.locations.supply_target_bp[saltillo.0 as usize], CUTOFF_SUPPLY_BP,
        "Cut-off Saltillo target must drop to CUTOFF_SUPPLY_BP"
    );
    assert!(
        world.locations.supply_bp[saltillo.0 as usize] < CRITICAL_SUPPLY_ALERT_BP,
        "Cut-off Saltillo supply must fall below 25% (red), got {}",
        world.locations.supply_bp[saltillo.0 as usize]
    );

    // Map Mode 3 LUT MUST paint Saltillo Dark Crimson (#B8322E = [184, 50, 46]).
    let lut = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Supply, None, None);
    let off = (saltillo.0 as usize) * 4;
    assert_eq!(
        &lut[off..off + 3],
        &[184, 50, 46],
        "Starving Saltillo MUST render Dark Crimson in Map Mode 3"
    );

    // Enemy low supply visibly breaks defense (higher attacker ratio + `ui_mod_enemy_supply` modifier).
    let eval_starved = evaluate_combat_modifiers(
        &[0],
        &[1],
        &world.corps,
        terrain_defense_bp_for(&map, &catalog, saltillo),
        world.locations.fort_level[saltillo.0 as usize],
        world.locations.supply_bp[mty.0 as usize],
        world.locations.supply_bp[saltillo.0 as usize],
        1,
    );
    assert!(
        eval_starved.ratio_bp > eval_supplied.ratio_bp,
        "Starved defender ratio ({}) must favor attacker strictly more than supplied ({})",
        eval_starved.ratio_bp,
        eval_supplied.ratio_bp
    );
    assert!(
        eval_starved
            .top_modifiers
            .iter()
            .any(|m| m.label_key == "ui_mod_enemy_supply" && m.value_bp > 0),
        "Expected ui_mod_enemy_supply bonus in combat evaluation: {:?}",
        eval_starved.top_modifiers
    );
    assert!(
        world
            .combat
            .alerts
            .iter()
            .any(|a| a.kind == AlertKind::Encirclement && a.location == saltillo),
        "Starved Corps in Saltillo must raise Encirclement tactical alert"
    );

    // Supply overlay marks contested rail edges as severed (`intact == false`) and emits hubs.
    let (rails, hubs) = build_supply_overlay(
        &world.locations.controller,
        &world.locations.impassable,
        &world.locations.supply_bp,
        &world.nations.capital_location,
        &world.wars,
        &map,
    );
    assert!(!rails.is_empty());
    assert!(
        rails.iter().any(|r| !r.intact),
        "Cut/war rail edge must report intact=false"
    );
    assert!(
        hubs.iter()
            .any(|h| h.location == mty && h.is_national_capital),
        "Monterrey must appear as a national capital supply hub"
    );
    assert_eq!(world.verify_invariants(), Ok(()));
}

#[test]
fn assisted_frontline_defend_holds_border_and_attack_advances_deterministically() {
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

    let segments = build_frontline_segments(
        &world.locations.controller,
        &world.locations.impassable,
        &world.wars,
        &map,
    );
    assert!(
        !segments.is_empty(),
        "Northeast vs North war must produce war frontline border segments"
    );

    // Case A: Rear Corps at Tampico (loc 5) placed on `Defend` marches to the Northeast-North border & holds.
    world.corps = crate::CorpsTable::default();
    let def_cid = world
        .corps
        .spawn(NationId(0), LocationId(5), [3, 1, 0], 0)
        .unwrap_or(CorpsId(0));
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetFrontlineOrder {
            corps_id: def_cid,
            order: FrontlineOrder::Defend,
        },
    );
    let m1 = world.step_day_with_context(&map, &catalog);
    assert!(m1.corps_dirty);
    assert!(
        !world.corps.path[0].is_empty(),
        "Rear Defend Corps must autonomously march to friendly war border"
    );
    for _ in 0..20 {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    let settled_loc = world.corps.location[0];
    assert!(
        world.corps.path[0].is_empty(),
        "Defend Corps must stop and entrench once on the war border (no strobing)"
    );
    for _ in 0..5 {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    assert_eq!(
        world.corps.location[0], settled_loc,
        "Defend Corps must hold position without strobing"
    );

    // Case B: Vanguard Corps at Monterrey (loc 0) placed on `Attack` autonomously invades adjacent North tile.
    let atk_cid = world
        .corps
        .spawn(NationId(0), LocationId(0), [3, 1, 1], 0)
        .unwrap_or(CorpsId(1));
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetFrontlineOrder {
            corps_id: atk_cid,
            order: FrontlineOrder::Attack,
        },
    );
    for _ in 0..15 {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    let occupied_north = (0..world.locations.len()).any(|i| {
        world.locations.owner[i] == NationId(3) && world.locations.controller[i] == NationId(0)
    });
    assert!(
        occupied_north,
        "Attack posture Corps must autonomously advance into favorable enemy border territory"
    );
    assert_eq!(world.verify_invariants(), Ok(()));
}
