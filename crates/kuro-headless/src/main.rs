#![deny(clippy::unwrap_used, clippy::expect_used)]

//! CLI headless de Kuro Engine: smoke test, verificación de determinismo y benchmarks.

use kuro_core::WorldState;
use kuro_map::MapStaticData;
use mimalloc::MiMalloc;
use std::env;
use std::time::Instant;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    let mut days: u64 = 365;
    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--days" {
            if let Some(val) = args.get(i + 1).and_then(|s| s.parse::<u64>().ok()) {
                days = val;
                i += 2;
                continue;
            }
        }
        i += 1;
    }

    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);

    let start = Instant::now();
    for _ in 0..days {
        world.step_day();
    }
    let elapsed = start.elapsed();
    let elapsed_us = elapsed.as_micros();
    let us_per_day = if days > 0 {
        elapsed_us / u128::from(days)
    } else {
        0
    };

    println!(
        "Kuro Engine Headless | days={} | end_date={} | elapsed_us={} | avg_us_per_day={} | checksum={}",
        days,
        world.date,
        elapsed_us,
        us_per_day,
        world.compute_checksum_short_hex()
    );
}
