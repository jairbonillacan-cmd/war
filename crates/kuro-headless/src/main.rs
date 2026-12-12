#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Headless verification and benchmarking CLI for Kuro Engine.
//!
//! Supports:
//! - `--days <N>`: runs N days and reports elapsed time + BLAKE3 checksum.
//! - `--bench-module <step_day|lut|checksum>`: runs per-module p50/p99 micro-benchmark (ADR-013).

use kuro_core::WorldState;
use kuro_map::MapStaticData;
use kuro_types::MapMode;
use mimalloc::MiMalloc;
use std::env;
use std::hint::black_box;
use std::time::Instant;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    let mut days: u64 = 365;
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

    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);

    let start = Instant::now();
    for _ in 0..days {
        world.step_day();
    }
    let elapsed_us = start.elapsed().as_micros();
    let avg_ns = if days > 0 {
        (start.elapsed().as_nanos()) / u128::from(days)
    } else {
        0
    };

    println!(
        "Kuro Engine Headless | days={} | end_date={} | elapsed_us={} | avg_ns_per_day={} | checksum={}",
        days,
        world.date,
        elapsed_us,
        avg_ns,
        world.compute_checksum_short_hex()
    );
}

fn run_module_benchmark(module_name: &str) {
    const SAMPLES: usize = 200;
    const ITERS_PER_SAMPLE: usize = 100;

    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);
    let mut samples_ns = Vec::with_capacity(SAMPLES);

    for _ in 0..SAMPLES {
        let t0 = Instant::now();
        match module_name {
            "step_day" => {
                for _ in 0..ITERS_PER_SAMPLE {
                    world.step_day();
                }
            }
            "lut" => {
                for _ in 0..ITERS_PER_SAMPLE {
                    let lut = world.build_color_lut_rgba8(MapMode::Political);
                    black_box(lut.len());
                }
            }
            "checksum" => {
                for _ in 0..ITERS_PER_SAMPLE {
                    let chk = world.compute_checksum();
                    black_box(chk[0]);
                }
            }
            other => {
                eprintln!(
                    "Unknown benchmark module '{other}'. Valid targets: step_day | lut | checksum"
                );
                std::process::exit(2);
            }
        }
        let per_iter_ns = (t0.elapsed().as_nanos() / (ITERS_PER_SAMPLE as u128)) as u64;
        samples_ns.push(per_iter_ns);
    }

    samples_ns.sort_unstable();
    let p50 = samples_ns[SAMPLES / 2];
    let p99 = samples_ns[(SAMPLES * 99) / 100];

    println!(
        "Kuro Bench | module={} | p50_ns={} | p99_ns={} | checksum={}",
        module_name,
        p50,
        p99,
        world.compute_checksum_short_hex()
    );
}
