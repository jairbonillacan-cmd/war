#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Headless verification and benchmarking CLI for Kuro Engine.
//!
//! Supports:
//! - `--days <N>` + `--world-size <mvp|world>` (+ `--active`): runs N days and prints BLAKE3 checksum.
//! - `--bench-module <step_day|step_day_world|lut|checksum|pathfind>`: p50/p99 micro-benchmarks (ADR-013).

use kuro_core::WorldState;
use kuro_map::{MapStaticData, PathfindWorkspace};
use kuro_types::{LocationId, MapMode};
use mimalloc::MiMalloc;
use std::env;
use std::hint::black_box;
use std::time::Instant;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    let mut days: u64 = 365;
    let mut world_size = "mvp".to_string();
    let mut active_front = false;
    let mut bench_module: Option<String> = None;

    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--days" => {
                if let Some(val) = args.get(i + 1).and_then(|s| s.parse::<u64>().ok()) {
                    days = val;
                    i += 2;
                    continue;
                }
            }
            "--world-size" => {
                if let Some(val) = args.get(i + 1) {
                    world_size = val.clone();
                    i += 2;
                    continue;
                }
            }
            "--active" => {
                active_front = true;
                i += 1;
                continue;
            }
            "--bench-module" => {
                if let Some(name) = args.get(i + 1) {
                    bench_module = Some(name.clone());
                    i += 2;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }

    if let Some(module_name) = bench_module {
        run_module_benchmark(&module_name);
        return;
    }

    let (map, mut world) = match world_size.as_str() {
        "world" => {
            let map = MapStaticData::synthetic_world_benchmark();
            let world = WorldState::new_from_map(&map, 32, true);
            (map, world)
        }
        _ => {
            let map = MapStaticData::synthetic_mexico_placeholder();
            let world = WorldState::new_from_map(&map, 8, active_front);
            (map, world)
        }
    };

    let start = Instant::now();
    for _ in 0..days {
        world.step_day();
    }
    let elapsed_us = start.elapsed().as_micros();
    let avg_ns = if days > 0 {
        start.elapsed().as_nanos() / u128::from(days)
    } else {
        0
    };

    if let Err(err) = world.verify_invariants() {
        eprintln!("INVARIANT FAILURE: {err}");
        std::process::exit(3);
    }

    println!(
        "Kuro Engine Headless | size={} ({} locs) | days={} | end_date={} | elapsed_us={} | avg_ns_per_day={} | checksum={}",
        world_size,
        map.location_count,
        days,
        world.date,
        elapsed_us,
        avg_ns,
        world.compute_checksum_short_hex()
    );
}

fn run_module_benchmark(module_name: &str) {
    match module_name {
        "step_day" => bench_step_day("step_day", false),
        "step_day_world" => bench_step_day("step_day_world", true),
        "lut" => bench_lut(),
        "checksum" => bench_checksum(),
        "pathfind" => bench_pathfind_world(),
        other => {
            eprintln!(
                "Unknown benchmark module '{other}'. Valid targets: step_day | step_day_world | lut | checksum | pathfind"
            );
            std::process::exit(2);
        }
    }
}

fn bench_step_day(label: &str, is_world: bool) {
    let samples: usize = if is_world { 60 } else { 200 };
    let iters_per_sample: usize = if is_world { 30 } else { 100 };

    let map = if is_world {
        MapStaticData::synthetic_world_benchmark()
    } else {
        MapStaticData::synthetic_mexico_placeholder()
    };
    let mut world = if is_world {
        WorldState::new_world_benchmark(&map)
    } else {
        WorldState::new_phase0_demo(&map)
    };

    let mut samples_ns = Vec::with_capacity(samples);
    for _ in 0..samples {
        let t0 = Instant::now();
        for _ in 0..iters_per_sample {
            black_box(world.step_day());
        }
        let per_iter_ns = (t0.elapsed().as_nanos() / (iters_per_sample as u128)) as u64;
        samples_ns.push(per_iter_ns);
    }

    samples_ns.sort_unstable();
    let p50 = samples_ns[samples / 2];
    let p99 = samples_ns[(samples * 99) / 100];
    let p50_ms = (p50 as f64) / 1_000_000.0;
    let p99_ms = (p99 as f64) / 1_000_000.0;

    println!(
        "Kuro Bench | module={label} | locs={} | p50_ns={p50} ({p50_ms:.4} ms) | p99_ns={p99} ({p99_ms:.4} ms) | checksum={}",
        map.location_count,
        world.compute_checksum_short_hex()
    );
}

fn bench_lut() {
    const SAMPLES: usize = 200;
    const ITERS: usize = 100;
    let map = MapStaticData::synthetic_mexico_placeholder();
    let world = WorldState::new_phase0_demo(&map);
    let mut samples_ns = Vec::with_capacity(SAMPLES);

    for _ in 0..SAMPLES {
        let t0 = Instant::now();
        for _ in 0..ITERS {
            let lut = world.build_color_lut_rgba8(MapMode::Political);
            black_box(lut.len());
        }
        samples_ns.push((t0.elapsed().as_nanos() / (ITERS as u128)) as u64);
    }
    samples_ns.sort_unstable();
    println!(
        "Kuro Bench | module=lut | p50_ns={} | p99_ns={} | checksum={}",
        samples_ns[SAMPLES / 2],
        samples_ns[(SAMPLES * 99) / 100],
        world.compute_checksum_short_hex()
    );
}

fn bench_checksum() {
    const SAMPLES: usize = 200;
    const ITERS: usize = 100;
    let map = MapStaticData::synthetic_mexico_placeholder();
    let world = WorldState::new_phase0_demo(&map);
    let mut samples_ns = Vec::with_capacity(SAMPLES);

    for _ in 0..SAMPLES {
        let t0 = Instant::now();
        for _ in 0..ITERS {
            let chk = world.compute_checksum();
            black_box(chk[0]);
        }
        samples_ns.push((t0.elapsed().as_nanos() / (ITERS as u128)) as u64);
    }
    samples_ns.sort_unstable();
    println!(
        "Kuro Bench | module=checksum | p50_ns={} | p99_ns={} | checksum={}",
        samples_ns[SAMPLES / 2],
        samples_ns[(SAMPLES * 99) / 100],
        world.compute_checksum_short_hex()
    );
}

fn bench_pathfind_world() {
    const SAMPLES: usize = 100;
    let world_map = MapStaticData::synthetic_world_benchmark();
    let mut ws = PathfindWorkspace::with_capacity(world_map.location_count as usize);
    let start = LocationId(15 * 150 + 12);
    let goal = LocationId(84 * 150 + 137);

    let mut samples_ns = Vec::with_capacity(SAMPLES);
    let mut path_len = 0usize;
    let mut total_cost = 0u32;

    for _ in 0..SAMPLES {
        let t0 = Instant::now();
        let res = world_map
            .graph
            .find_path_with_workspace(&mut ws, start, goal, |_, _| true);
        let elapsed_ns = t0.elapsed().as_nanos() as u64;
        if let Some(r) = res {
            path_len = r.path.len();
            total_cost = r.total_cost;
            black_box(r.total_cost);
        }
        samples_ns.push(elapsed_ns);
    }

    samples_ns.sort_unstable();
    let p50 = samples_ns[SAMPLES / 2];
    let p99 = samples_ns[(SAMPLES * 99) / 100];
    let p50_ms = (p50 as f64) / 1_000_000.0;
    let p99_ms = (p99 as f64) / 1_000_000.0;
    println!(
        "Kuro Bench | module=pathfind | locs={} | path_len={path_len} | cost={total_cost} | p50_ns={p50} ({p50_ms:.4} ms) | p99_ns={p99} ({p99_ms:.4} ms)",
        world_map.location_count
    );
}
