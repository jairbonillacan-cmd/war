#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Headless verification and benchmarking CLI for Kuro Engine.
//!
//! Supports:
//! - `--days <N>` + `--world-size <mvp|world|mexico>` (+ `--active`): runs N days and prints BLAKE3 checksum.
//! - `--bench-module <step_day|step_day_sleeping|step_day_world|lut|checksum|pathfind>`: p50/p99 micro-benchmarks (ADR-013).

use kuro_core::{build_color_lut_rgba8, WorldState, ACTIVE_SUPPLY};
use kuro_data::DataCatalog;
use kuro_map::{MapStaticData, PathfindWorkspace};
use kuro_types::{LocationId, MapMode, StateId};
use mimalloc::MiMalloc;
use std::env;
use std::hint::black_box;
use std::time::Instant;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Clone, Debug, Eq, PartialEq)]
enum WorldSize {
    Mvp,
    World,
    Mexico,
}

impl WorldSize {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Mvp => "mvp",
            Self::World => "world",
            Self::Mexico => "mexico",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CliConfig {
    days: u64,
    world_size: WorldSize,
    active_front: bool,
    bench_module: Option<String>,
}

const VALID_BENCHES: &[&str] = &[
    "step_day",
    "step_day_sleeping",
    "step_day_world",
    "lut",
    "checksum",
    "pathfind",
];

fn parse_cli(args: &[String]) -> Result<CliConfig, String> {
    let mut cfg = CliConfig {
        days: 365,
        world_size: WorldSize::Mvp,
        active_front: false,
        bench_module: None,
    };

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--days" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value after --days".to_string())?;
                cfg.days = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --days value '{raw}' (expected u64)"))?;
                i += 2;
            }
            "--world-size" => {
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value after --world-size".to_string())?;
                cfg.world_size = match raw.as_str() {
                    "mvp" => WorldSize::Mvp,
                    "world" => WorldSize::World,
                    "mexico" => WorldSize::Mexico,
                    _ => {
                        return Err(format!(
                            "unknown --world-size '{raw}' (expected mvp | world | mexico)"
                        ));
                    }
                };
                i += 2;
            }
            "--active" => {
                cfg.active_front = true;
                i += 1;
            }
            "--bench-module" => {
                let name = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value after --bench-module".to_string())?;
                if !VALID_BENCHES.contains(&name.as_str()) {
                    return Err(format!(
                        "unknown --bench-module '{name}' (valid: {})",
                        VALID_BENCHES.join(" | ")
                    ));
                }
                cfg.bench_module = Some(name.clone());
                i += 2;
            }
            other => {
                return Err(format!("unknown argument '{other}'"));
            }
        }
    }
    Ok(cfg)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cfg = match parse_cli(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("CLI ERROR: {err}");
            std::process::exit(2);
        }
    };

    if let Some(module_name) = cfg.bench_module {
        run_module_benchmark(&module_name);
        return;
    }

    let (map, mut world) = match cfg.world_size {
        WorldSize::World => {
            let map = MapStaticData::synthetic_world_benchmark();
            let world = WorldState::new_from_map(&map, 32, true);
            (map, world)
        }
        WorldSize::Mexico => {
            let (_, map) = match MapStaticData::load_mexico_compiled() {
                Ok(loaded) => loaded,
                Err(err) => {
                    eprintln!("MAP LOAD FAILURE: {err}");
                    std::process::exit(4);
                }
            };
            let catalog = DataCatalog::load_default();
            let mut world = match WorldState::try_new_from_scenario(&map, &catalog) {
                Ok(w) => w,
                Err(err) => {
                    eprintln!("SCENARIO FAILURE: {err}");
                    std::process::exit(4);
                }
            };
            if cfg.active_front {
                reseed_active_window(&mut world);
            }
            (map, world)
        }
        WorldSize::Mvp => {
            let map = MapStaticData::synthetic_mexico_placeholder();
            let world = WorldState::new_from_map(&map, 8, cfg.active_front);
            (map, world)
        }
    };

    let start = Instant::now();
    for _ in 0..cfg.days {
        world.step_day();
    }
    let elapsed_us = start.elapsed().as_micros();
    let avg_ns = if cfg.days > 0 {
        start.elapsed().as_nanos() / u128::from(cfg.days)
    } else {
        0
    };

    if let Err(err) = world.verify_invariants() {
        eprintln!("INVARIANT FAILURE: {err}");
        std::process::exit(3);
    }

    println!(
        "Kuro Engine Headless | size={} ({} locs) | days={} | end_date={} | elapsed_us={} | avg_ns_per_day={} | checksum={}",
        cfg.world_size.as_str(),
        map.location_count,
        cfg.days,
        world.date,
        elapsed_us,
        avg_ns,
        world.compute_checksum_short_hex()
    );
}

fn run_module_benchmark(module_name: &str) {
    match module_name {
        "step_day" => bench_step_day_active("step_day", false),
        "step_day_sleeping" => bench_step_day_sleeping(),
        "step_day_world" => bench_step_day_active("step_day_world", true),
        "lut" => bench_lut(),
        "checksum" => bench_checksum(),
        "pathfind" => bench_pathfind_world(),
        other => {
            eprintln!("Unknown benchmark module '{other}'");
            std::process::exit(2);
        }
    }
}

/// Ensures every sample runs inside an active frontier window (never measuring an asleep world).
fn reseed_active_window(world: &mut WorldState) {
    for s in (0..world.states.len()).step_by(2) {
        world.states.control_bp[s] = 6_000;
        world.states.wake_control(StateId(s as u16));
    }
    for i in (0..world.locations.len()).step_by(10) {
        if !world.locations.impassable[i] {
            world.locations.supply_bp[i] = 5_000;
            world
                .locations
                .wake_location(LocationId(i as u32), ACTIVE_SUPPLY);
        }
    }
}

fn bench_step_day_active(label: &str, is_world: bool) {
    let samples: usize = if is_world { 120 } else { 200 };
    let map = if is_world {
        MapStaticData::synthetic_world_benchmark()
    } else {
        MapStaticData::synthetic_mexico_placeholder()
    };
    let mut world = if is_world {
        WorldState::new_world_benchmark(&map)
    } else {
        WorldState::new_from_map(&map, 8, true)
    };
    // Warm up initial modifier flush outside timed loop.
    let _ = world.step_day();

    let mut samples_ns = Vec::with_capacity(samples);
    let mut total_active_states = 0usize;
    let mut total_active_locs = 0usize;

    for sample_idx in 0..samples {
        // Re-seed every 15 days (before locations converge at day ~20) so 100% of samples are active.
        if sample_idx % 15 == 0 {
            reseed_active_window(&mut world);
        }
        let t0 = Instant::now();
        let metrics = black_box(world.step_day());
        let elapsed_ns = t0.elapsed().as_nanos() as u64;
        total_active_states += metrics.active_states_processed;
        total_active_locs += metrics.active_locations_processed;
        samples_ns.push(elapsed_ns);
    }

    samples_ns.sort_unstable();
    let p50 = samples_ns[samples / 2];
    let p99 = samples_ns[(samples * 99) / 100];
    let p50_ms = (p50 as f64) / 1_000_000.0;
    let p99_ms = (p99 as f64) / 1_000_000.0;

    println!(
        "Kuro Bench | module={label} | locs={} | active_states_avg={} | active_locs_avg={} | p50_ns={p50} ({p50_ms:.4} ms) | p99_ns={p99} ({p99_ms:.4} ms) | checksum={}",
        map.location_count,
        total_active_states / samples,
        total_active_locs / samples,
        world.compute_checksum_short_hex()
    );
}

fn bench_step_day_sleeping() {
    const SAMPLES: usize = 200;
    let map = MapStaticData::synthetic_mexico_placeholder();
    let mut world = WorldState::new_phase0_demo(&map);
    let _ = world.step_day();

    let mut samples_ns = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let t0 = Instant::now();
        black_box(world.step_day());
        samples_ns.push(t0.elapsed().as_nanos() as u64);
    }
    samples_ns.sort_unstable();
    let p50 = samples_ns[SAMPLES / 2];
    let p99 = samples_ns[(SAMPLES * 99) / 100];
    println!(
        "Kuro Bench | module=step_day_sleeping | locs={} | p50_ns={p50} | p99_ns={p99} | checksum={}",
        map.location_count,
        world.compute_checksum_short_hex()
    );
}

fn bench_lut() {
    const SAMPLES: usize = 200;
    const ITERS: usize = 100;
    let map = MapStaticData::load_mexico_compiled()
        .map(|(_, m)| m)
        .unwrap_or_else(|_| MapStaticData::synthetic_mexico_placeholder());
    let catalog = DataCatalog::load_default();
    let world = WorldState::new_from_scenario(&map, &catalog);
    let mut samples_ns = Vec::with_capacity(SAMPLES);

    for _ in 0..SAMPLES {
        let t0 = Instant::now();
        for _ in 0..ITERS {
            let lut = build_color_lut_rgba8(
                &world,
                &map,
                &catalog,
                MapMode::Political,
                Some(LocationId(6)),
                Some(LocationId(0)),
            );
            black_box(lut.len());
        }
        samples_ns.push((t0.elapsed().as_nanos() / (ITERS as u128)) as u64);
    }
    samples_ns.sort_unstable();
    println!(
        "Kuro Bench | module=lut | locs={} | p50_ns={} | p99_ns={} | checksum={}",
        map.location_count,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_string()).collect()
    }

    #[test]
    fn cli_rejects_invalid_days_unknown_world_size_and_unknown_flags() {
        assert!(parse_cli(&s(&["bin", "--days", "abc"])).is_err());
        assert!(parse_cli(&s(&["bin", "--days"])).is_err());
        assert!(parse_cli(&s(&["bin", "--world-size", "typo"])).is_err());
        assert!(parse_cli(&s(&["bin", "--world-size"])).is_err());
        assert!(parse_cli(&s(&["bin", "--bench-module", "bogus"])).is_err());
        assert!(parse_cli(&s(&["bin", "--bogus-flag"])).is_err());
    }

    #[test]
    fn cli_parses_valid_world_sizes_and_bench_targets() {
        let c1 = parse_cli(&s(&[
            "bin",
            "--world-size",
            "mexico",
            "--days",
            "30",
            "--active",
        ]));
        assert_eq!(
            c1,
            Ok(CliConfig {
                days: 30,
                world_size: WorldSize::Mexico,
                active_front: true,
                bench_module: None,
            })
        );
        for target in VALID_BENCHES {
            let parsed = parse_cli(&s(&["bin", "--bench-module", target]));
            assert!(parsed.is_ok(), "valid bench target '{target}' rejected");
        }
    }

    #[test]
    fn reseed_active_window_keeps_world_awake_and_valid() {
        let map = MapStaticData::synthetic_mexico_placeholder();
        let mut world = WorldState::new_phase0_demo(&map);
        reseed_active_window(&mut world);
        let m = world.step_day();
        assert!(m.active_states_processed > 0);
        assert!(m.active_locations_processed > 0);
        assert_eq!(world.verify_invariants(), Ok(()));
    }
}
