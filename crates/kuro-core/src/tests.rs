use super::*;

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
    assert_eq!(w1.compute_checksum_short_hex(), "cf9590a276db074e");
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
