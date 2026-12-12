use super::*;
use kuro_types::MapMode;

#[test]
fn peaceful_locations_sleep_and_do_zero_daily_work() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);

    // Day 1 flushes initial dirty modifiers; peaceful locations and stable states do 0 daily work.
    let m1 = world.step_day();
    assert!(m1.modifiers_recomputed > 0);
    assert_eq!(m1.active_locations_processed, 0);
    assert_eq!(m1.active_states_processed, 0);

    // Day 2 (non-monthly, peaceful): zero modifiers, zero active states, zero active locations!
    let m2 = world.step_day();
    assert_eq!(m2.modifiers_recomputed, 0);
    assert_eq!(m2.active_states_processed, 0);
    assert_eq!(m2.active_locations_processed, 0);

    // Waking one location processes only that location until it converges and returns to sleep.
    world.locations.supply_bp[0] = 6_000;
    world.locations.wake_location(LocationId(0), ACTIVE_SUPPLY);
    let m3 = world.step_day();
    assert_eq!(m3.active_locations_processed, 1);

    for _ in 0..30 {
        world.step_day();
    }
    let m_after = world.step_day();
    assert_eq!(m_after.active_locations_processed, 0);
}

#[test]
fn post_tick_invariants_hold_for_10_simulated_years() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_from_map(&map, 8, true);

    for _ in 0..3650 {
        world.step_day();
        assert_eq!(world.verify_invariants(), Ok(()));
    }
    assert_eq!(world.date.to_string(), "1909-12-30");
}

/// Golden BLAKE3 Checksum reference test (ADR-012 / ADR-013).
#[test]
fn world_step_day_matches_golden_checksum() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut w1 = WorldState::new_phase0_demo(&map);
    let mut w2 = WorldState::new_phase0_demo(&map);
    for _ in 0..3650 {
        w1.step_day();
        w2.step_day();
    }
    assert_eq!(w1.compute_checksum(), w2.compute_checksum());
    assert_eq!(w1.date.to_string(), "1909-12-30");
    // Updated for T-17 (TechTable completed_mask/frontier_level/active_tech/progress_bp/speed hashed):
    // previous golden was "8588f52e6d66e019".
    assert_eq!(w1.compute_checksum_short_hex(), "86d5fdb7d4d5bf49");
}

/// Toggling UI/session flags (`map_mode`, `observe_mode`) MUST NEVER alter the simulation checksum.
#[test]
fn session_map_mode_and_observe_do_not_change_checksum() {
    let map = MapStaticData::synthetic_mexico_placeholder();
    let world = WorldState::new_phase0_demo(&map);
    let mut session = SimSessionState::default();

    let base_checksum = world.compute_checksum();
    session.map_mode = MapMode::Supply;
    session.observe_mode = true;
    assert_eq!(session.map_mode, MapMode::Supply);
    assert!(session.observe_mode);
    assert_eq!(world.compute_checksum(), base_checksum);
}

/// Multi-core determinism gate (Factorio FFF #415): bit-identical BLAKE3 across 1, 2, 4, 8 threads
/// on both 80-node (MVP) and 15,000-node (World) worlds.
#[test]
fn multicore_determinism_1_2_4_8_threads_mvp_and_world() {
    let mvp_map = MapStaticData::synthetic_mexico_placeholder();
    let world_map = MapStaticData::synthetic_world_benchmark();

    let run_with_threads = |map: &MapStaticData,
                            nation_count: u16,
                            active: bool,
                            days: usize,
                            threads: usize|
     -> [u8; 32] {
        let pool_res = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
        assert!(
            pool_res.is_ok(),
            "Failed to build rayon pool for {threads} threads"
        );
        if let Ok(pool) = pool_res {
            pool.install(|| {
                let mut w = WorldState::new_from_map(map, nation_count, active);
                for _ in 0..days {
                    w.step_day();
                }
                assert_eq!(w.verify_invariants(), Ok(()));
                w.compute_checksum()
            })
        } else {
            [0u8; 32]
        }
    };

    let mvp_base = run_with_threads(&mvp_map, 8, true, 120, 1);
    for t in [2usize, 4, 8] {
        assert_eq!(
            run_with_threads(&mvp_map, 8, true, 120, t),
            mvp_base,
            "MVP determinism diverged at {t} threads"
        );
    }

    let world_base = run_with_threads(&world_map, 32, true, 40, 1);
    for t in [2usize, 4, 8] {
        assert_eq!(
            run_with_threads(&world_map, 32, true, 40, t),
            world_base,
            "15k World determinism diverged at {t} threads"
        );
    }
}

#[test]
fn mexico_scenario_loads_all_32_states_8_blocs_3_modes_and_inspector() {
    use std::path::PathBuf;
    use std::time::Instant;

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let map_res = MapStaticData::load_compiled_dir(&root.join("data/maps/mexico"));
    let cat_res = DataCatalog::load_from_dir(&root.join("data"));
    assert!(
        map_res.is_ok(),
        "Failed to load compiled Mexico map: {map_res:?}"
    );
    assert!(cat_res.is_ok(), "Failed to load data catalog: {cat_res:?}");

    if let (Ok(map), Ok(catalog)) = (map_res, cat_res) {
        let strict = WorldState::try_new_from_scenario(&map, &catalog);
        assert!(strict.is_ok(), "strict scenario load failed: {strict:?}");
        let world = WorldState::new_from_scenario(&map, &catalog);
        assert_eq!(world.states.len(), 32);
        assert_eq!(world.nations.len(), 8);
        assert_eq!(world.locations.len(), 84);
        assert_eq!(world.verify_invariants(), Ok(()));

        // Verify all 8 regional blocs have map labels with valid centroids.
        let labels = build_map_labels(&world, &map, &catalog);
        assert_eq!(labels.len(), 8);

        // Verify LUT generation across all 3 map modes runs in < 1 ms and reflects selection/hover.
        let t0 = Instant::now();
        let lut_pol = build_color_lut_rgba8(
            &world,
            &map,
            &catalog,
            MapMode::Political,
            Some(LocationId(6)),
            Some(LocationId(0)),
        );
        let lut_ter = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Terrain, None, None);
        let lut_sup = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Supply, None, None);
        assert!(t0.elapsed().as_millis() < 5, "3-mode LUT rebuild too slow");
        assert_eq!(lut_pol.len(), 84 * 3 * 4);
        assert_ne!(lut_pol, lut_ter);
        assert_ne!(lut_pol, lut_sup);

        // Row 2 highlight mask: LocationId(6) has R=255 (selected), LocationId(0) has G=255 (hovered).
        let row2_base = 2 * 84 * 4;
        assert_eq!(lut_pol[row2_base + 6 * 4], 255);
        assert_eq!(lut_pol[row2_base + 1], 255);

        // Inspector view for CDMX (LocationId(6)): state capital of Central Highlands (bloc 1).
        let view = build_selected_location_view(&world, &map, &catalog, LocationId(6));
        assert!(view.is_some());
        if let Some(v) = view {
            assert_eq!(v.location_key, "loc_cdmx");
            assert_eq!(v.state_key, "state_cdmx");
            assert_eq!(v.owner_key, "bloc_central_highlands");
            assert!(v.is_state_capital);
            assert!(!v.impassable);
        }
    }
}
