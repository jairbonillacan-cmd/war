//! Unit and invariant tests for Operational Corps SoA, A* movement, Shift-queue, and sleep states (`T-13`).

use crate::{apply_sim_command, build_corps_views, WorldState, MAX_ENTRENCH_BP};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{CorpsId, LocationId, SimCommand};

#[test]
fn scenario_seeds_16_operational_corps_across_8_mexican_blocs_and_sleeps_when_stationary() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    assert_eq!(world.corps.len(), 16, "8 blocs x 2 starting Corps = 16");
    assert_eq!(world.verify_invariants(), Ok(()));

    // All starting Corps spawn fully entrenched and stationary -> ZERO daily active corps work.
    let m1 = world.step_day();
    assert_eq!(m1.active_corps_processed, 0);

    let views = build_corps_views(&world.corps, &world.locations.supply_bp, &map, &catalog);
    assert_eq!(views.len(), 16);
    for v in &views {
        let sum = v.brigades[0] + v.brigades[1] + v.brigades[2];
        assert!((3..=5).contains(&sum));
        assert!((-11900..=-8600).contains(&v.lon_x100));
        assert!((1400..=3350).contains(&v.lat_x100));
        assert!(!v.is_moving);
    }
}

#[test]
fn move_corps_shift_queue_halt_and_impassable_rejection() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    let cid = CorpsId(0);
    let start_loc = world.corps.location[0];
    let cdmx = LocationId(6); // Mexico City
    let veracruz = map
        .loc_keys
        .iter()
        .position(|k| k == "loc_veracruz")
        .map(|i| LocationId(i as u32));
    assert!(veracruz.is_some());
    let veracruz = veracruz.unwrap_or(LocationId(0));

    // Impassable target (loc 80..83) and foreign target (>= 84) must be rejected cleanly.
    let bad_imp = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MoveCorps {
            corps_id: cid,
            target: LocationId(80),
            append_queue: false,
        },
    );
    assert!(!bad_imp.corps_dirty);
    assert!(bad_imp.log_message.is_some());

    let bad_foreign = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MoveCorps {
            corps_id: cid,
            target: LocationId(269),
            append_queue: false,
        },
    );
    assert!(!bad_foreign.corps_dirty);

    // Direct move Monterrey -> CDMX, then Shift-queue CDMX -> Veracruz.
    let out1 = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MoveCorps {
            corps_id: cid,
            target: cdmx,
            append_queue: false,
        },
    );
    assert!(out1.corps_dirty);
    assert_eq!(world.corps.entrench_bp[0], 0);
    let leg1_len = world.corps.path[0].len();
    assert!(leg1_len >= 2);

    let out2 = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MoveCorps {
            corps_id: cid,
            target: veracruz,
            append_queue: true,
        },
    );
    assert!(out2.corps_dirty);
    assert!(world.corps.path[0].len() > leg1_len);
    assert_eq!(world.corps.path[0].first().map(|h| h.0), Some(veracruz));

    // Advance until arrival, checking invariants every single day.
    for _ in 0..120 {
        let _ = world.step_day();
        assert_eq!(world.verify_invariants(), Ok(()));
        if world.corps.location[0] == veracruz && world.corps.path[0].is_empty() {
            break;
        }
    }
    assert_eq!(world.corps.location[0], veracruz);
    assert_ne!(world.corps.location[0], start_loc);

    // After arriving, Corps re-entrenches to MAX_ENTRENCH_BP (10 days) and returns to sleep (0 active).
    for _ in 0..12 {
        let _ = world.step_day();
    }
    assert_eq!(world.corps.entrench_bp[0], MAX_ENTRENCH_BP);
    let m_sleep = world.step_day();
    assert_eq!(m_sleep.active_corps_processed, 0);

    // Verify HaltCorps cancels an active order mid-march cleanly.
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MoveCorps {
            corps_id: cid,
            target: start_loc,
            append_queue: false,
        },
    );
    let _ = world.step_day();
    let halt = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::HaltCorps { corps_id: cid },
    );
    assert!(halt.corps_dirty);
    assert!(world.corps.path[0].is_empty());
    assert_eq!(world.corps.move_progress_bp[0], 0);
}
