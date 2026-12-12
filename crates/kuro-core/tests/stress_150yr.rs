#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Stage B Round 3 Extreme Stress Gate: 150-year continuous compiled-Mexico simulation (1900 -> 2050).
//!
//! Runs 54,787 days (`1900-01-01` -> `2050-01-01`) with annual active control/supply perturbations
//! and periodic occupation flips, verifying invariants every 10 years and at termination,
//! zero integer overflow, bounded tick speed, and 2-run bit-identical BLAKE3 determinism.

use kuro_core::{WorldState, ACTIVE_OCCUPATION, ACTIVE_SUPPLY, MAX_BP};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, NationId, StateId};
use std::time::Instant;

const DAYS_150_YEARS: u64 = 54_787;
const INVARIANT_INTERVAL_DAYS: u64 = 3_650;

/// Injects deterministic annual active control, supply, and occupation perturbations so the
/// 150-year run continuously exercises active sleep-list waking, convergence, and modifier flushes.
fn apply_annual_perturbation(world: &mut WorldState, year_idx: usize) {
    let state_count = world.states.len();
    for s in 0..state_count {
        if (s + year_idx).is_multiple_of(4) {
            world.states.control_bp[s] = 6_500;
            world.states.wake_control(StateId(s as u16));
        }
    }

    let loc_count = world.locations.len();
    for i in 0..loc_count {
        if world.locations.impassable[i] {
            continue;
        }
        if (i + year_idx).is_multiple_of(5) {
            world.locations.supply_bp[i] = 5_500;
            world
                .locations
                .wake_location(LocationId(i as u32), ACTIVE_SUPPLY);
        }
    }

    // Periodically occupy and liberate one playable location every 5 years to exercise ACTIVE_OCCUPATION.
    if year_idx.is_multiple_of(5) {
        let target = year_idx % loc_count;
        if !world.locations.impassable[target] {
            let owner = world.locations.owner[target];
            let n_count = world.nations.len() as u16;
            let alt = NationId((owner.0 + 1) % n_count.max(1));
            if world.locations.controller[target] == owner {
                world.locations.controller[target] = alt;
                world
                    .locations
                    .wake_location(LocationId(target as u32), ACTIVE_OCCUPATION | ACTIVE_SUPPLY);
            } else {
                world.locations.controller[target] = owner;
                world
                    .locations
                    .wake_location(LocationId(target as u32), ACTIVE_SUPPLY);
            }
        }
    }
}

fn run_150yr_simulation(map: &MapStaticData, catalog: &DataCatalog) -> (WorldState, u128, usize) {
    let Ok(mut world) = WorldState::try_new_from_scenario(map, catalog) else {
        panic!("compiled Mexico scenario must initialize cleanly");
    };
    assert_eq!(world.date.to_string(), "1900-01-01");

    let t0 = Instant::now();
    let mut active_days = 0usize;
    let mut year_idx = 0usize;

    for day in 1..=DAYS_150_YEARS {
        if day % 365 == 1 {
            apply_annual_perturbation(&mut world, year_idx);
            year_idx += 1;
        }
        let metrics = world.step_day();
        if metrics.active_states_processed > 0 || metrics.active_locations_processed > 0 {
            active_days += 1;
        }
        if day.is_multiple_of(INVARIANT_INTERVAL_DAYS) {
            if let Err(err) = world.verify_invariants() {
                panic!("invariant failed at day {day} ({}): {err}", world.date);
            }
        }
    }

    let elapsed_us = t0.elapsed().as_micros();
    assert_eq!(
        world.verify_invariants(),
        Ok(()),
        "final day {DAYS_150_YEARS} invariant check failed"
    );
    (world, elapsed_us, active_days)
}

#[test]
fn stress_150_years_compiled_mexico_invariants_bounds_and_determinism() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();

    let (w1, elapsed_us_1, active_days_1) = run_150yr_simulation(&map, &catalog);
    let (w2, elapsed_us_2, active_days_2) = run_150yr_simulation(&map, &catalog);

    assert_eq!(w1.tick_count, DAYS_150_YEARS);
    assert_eq!(w1.date.to_string(), "2050-01-01");
    assert_eq!(active_days_1, active_days_2);
    assert!(
        active_days_1 > 20_000,
        "150-year stress test should have > 20k active perturbation days, got {active_days_1}"
    );

    // Zero integer overflow or runaway saturation across 150 years (1,800 monthly cycles).
    for n in 0..w1.nations.len() {
        assert!(
            w1.nations.money[n] > 0 && w1.nations.money[n] < i64::MAX / 2,
            "nation {n} money out of safe range: {}",
            w1.nations.money[n]
        );
        assert!(
            w1.nations.material[n] > 0 && w1.nations.material[n] < i64::MAX / 2,
            "nation {n} material out of safe range: {}",
            w1.nations.material[n]
        );
        assert!(
            w1.nations.manpower[n] > 0 && w1.nations.manpower[n] < i64::MAX / 2,
            "nation {n} manpower out of safe range: {}",
            w1.nations.manpower[n]
        );
        assert!(
            w1.nations.political_power[n] > 0 && w1.nations.political_power[n] < i32::MAX / 2,
            "nation {n} political_power out of safe range: {}",
            w1.nations.political_power[n]
        );
    }
    for s in 0..w1.states.len() {
        assert!(
            w1.states.population[s] > 0 && w1.states.population[s] < i64::MAX / 2,
            "state {s} population out of safe range: {}",
            w1.states.population[s]
        );
        assert!(w1.states.control_bp[s] <= MAX_BP);
    }

    // 2-run bit-identical BLAKE3 determinism.
    assert_eq!(
        w1.compute_checksum(),
        w2.compute_checksum(),
        "150-year simulation diverged between runs"
    );

    // Bounded execution latency (generous for debug CI, ~10-25 ms in release).
    assert!(
        elapsed_us_1 < 10_000_000,
        "150-year stress exceeded 10s ceiling ({elapsed_us_1} us)"
    );

    println!(
        "[stress_150yr] date={} days={} active_days={} run1_us={} run2_us={} avg_ns_per_day={} checksum={}",
        w1.date,
        w1.tick_count,
        active_days_1,
        elapsed_us_1,
        elapsed_us_2,
        (elapsed_us_1 * 1_000) / u128::from(DAYS_150_YEARS),
        w1.compute_checksum_short_hex()
    );
}
