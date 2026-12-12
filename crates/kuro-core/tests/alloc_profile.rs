#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Deterministic heap allocation profiler for `kuro-core` hot paths.
//!
//! Uses a standalone counting wrapper around `std::alloc::System` scoped strictly
//! to this integration test binary (zero allocator pollution in library crates).

use kuro_core::{build_color_lut_rgba8, WorldState, ACTIVE_SUPPLY};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, MapMode, StateId};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct CountingAlloc;

static TRACK_GLOBAL: AtomicBool = AtomicBool::new(false);
static GLOBAL_ALLOCS: AtomicUsize = AtomicUsize::new(0);
static GLOBAL_BYTES: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static TRACK_THREAD: Cell<bool> = const { Cell::new(false) };
    static THREAD_ALLOCS: Cell<usize> = const { Cell::new(0) };
    static THREAD_BYTES: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACK_GLOBAL.load(Ordering::Relaxed) {
            GLOBAL_ALLOCS.fetch_add(1, Ordering::Relaxed);
            GLOBAL_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        }
        let _ = TRACK_THREAD.try_with(|flag| {
            if flag.get() {
                THREAD_ALLOCS.with(|c| c.set(c.get() + 1));
                THREAD_BYTES.with(|b| b.set(b.get() + layout.size()));
            }
        });
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if TRACK_GLOBAL.load(Ordering::Relaxed) {
            GLOBAL_ALLOCS.fetch_add(1, Ordering::Relaxed);
            GLOBAL_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        }
        let _ = TRACK_THREAD.try_with(|flag| {
            if flag.get() {
                THREAD_ALLOCS.with(|c| c.set(c.get() + 1));
                THREAD_BYTES.with(|b| b.set(b.get() + layout.size()));
            }
        });
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if TRACK_GLOBAL.load(Ordering::Relaxed) {
            GLOBAL_ALLOCS.fetch_add(1, Ordering::Relaxed);
            GLOBAL_BYTES.fetch_add(new_size, Ordering::Relaxed);
        }
        let _ = TRACK_THREAD.try_with(|flag| {
            if flag.get() {
                THREAD_ALLOCS.with(|c| c.set(c.get() + 1));
                THREAD_BYTES.with(|b| b.set(b.get() + new_size));
            }
        });
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
struct AllocStats {
    allocs: usize,
    bytes: usize,
}

fn measure_thread<R>(f: impl FnOnce() -> R) -> (R, AllocStats) {
    THREAD_ALLOCS.with(|c| c.set(0));
    THREAD_BYTES.with(|b| b.set(0));
    TRACK_THREAD.with(|t| t.set(true));
    let res = f();
    TRACK_THREAD.with(|t| t.set(false));
    let stats = AllocStats {
        allocs: THREAD_ALLOCS.with(Cell::get),
        bytes: THREAD_BYTES.with(Cell::get),
    };
    (res, stats)
}

fn measure_global<R>(f: impl FnOnce() -> R) -> (R, AllocStats) {
    GLOBAL_ALLOCS.store(0, Ordering::SeqCst);
    GLOBAL_BYTES.store(0, Ordering::SeqCst);
    TRACK_GLOBAL.store(true, Ordering::SeqCst);
    let res = f();
    TRACK_GLOBAL.store(false, Ordering::SeqCst);
    let stats = AllocStats {
        allocs: GLOBAL_ALLOCS.load(Ordering::SeqCst),
        bytes: GLOBAL_BYTES.load(Ordering::SeqCst),
    };
    (res, stats)
}

fn reseed_active_front(world: &mut WorldState) {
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

/// Runs all `kuro-core` allocation profiles sequentially inside a single test thread so
/// global atomic counters accurately include `rayon` worker allocations without test-runner noise.
#[test]
fn core_hot_path_allocation_profiles() {
    // 1. Peaceful step_day (after sleep stabilization, non-monthly + monthly).
    let mvp_map = MapStaticData::synthetic_mexico_placeholder();
    let mut peaceful = WorldState::new_phase0_demo(&mvp_map);
    // Day 1 flushes initial dirty modifiers; day 2..20 are strictly asleep.
    let _ = peaceful.step_day();
    let (m_peace, s_peace) = measure_thread(|| black_box(peaceful.step_day()));
    println!(
        "[alloc] peaceful_step_day_mvp: allocs={} bytes={} metrics={m_peace:?}",
        s_peace.allocs, s_peace.bytes
    );
    assert_eq!(m_peace.modifiers_recomputed, 0);
    assert_eq!(m_peace.active_states_processed, 0);
    assert_eq!(m_peace.active_locations_processed, 0);
    assert_eq!(s_peace.allocs, 0, "peaceful step_day MUST allocate 0 times");
    assert_eq!(s_peace.bytes, 0, "peaceful step_day MUST allocate 0 bytes");

    // Advance to Jan 31 and measure monthly peaceful tick (Feb 1) + modifier flush (Feb 2).
    while !peaceful.date.next_day().is_first_of_month() {
        let _ = peaceful.step_day();
    }
    let (_, s_monthly) = measure_thread(|| black_box(peaceful.step_day()));
    let (_, s_post_monthly) = measure_thread(|| black_box(peaceful.step_day()));
    println!(
        "[alloc] peaceful_monthly_mvp: allocs={} bytes={} | post_monthly_mod_flush: allocs={} bytes={}",
        s_monthly.allocs, s_monthly.bytes, s_post_monthly.allocs, s_post_monthly.bytes
    );
    assert_eq!(s_monthly.allocs, 0, "peaceful monthly tick must allocate 0");
    assert_eq!(s_monthly.bytes, 0);
    assert_eq!(
        s_post_monthly.allocs, 0,
        "post-monthly modifier flush on MVP must allocate 0"
    );
    assert_eq!(s_post_monthly.bytes, 0);

    // 2. Active step_day on MVP 80 (dirty states + modifiers + active locations).
    let mut active_mvp = WorldState::new_from_map(&mvp_map, 8, true);
    let _ = active_mvp.step_day(); // warm up sleep list / scratch capacity
    reseed_active_front(&mut active_mvp);
    active_mvp.mark_all_modifiers_dirty();
    let (m_act_mvp, s_act_mvp) = measure_thread(|| black_box(active_mvp.step_day()));
    println!(
        "[alloc] active_step_day_mvp80: allocs={} bytes={} metrics={m_act_mvp:?}",
        s_act_mvp.allocs, s_act_mvp.bytes
    );
    assert!(m_act_mvp.active_states_processed > 0);
    assert!(m_act_mvp.active_locations_processed > 0);
    assert!(m_act_mvp.modifiers_recomputed > 0);
    assert_eq!(
        s_act_mvp.allocs, 0,
        "warmed active MVP step_day must allocate 0"
    );
    assert_eq!(s_act_mvp.bytes, 0);

    // 3. Active step_day on 15,000-node World (exercises rayon Gather-Compute-Scatter).
    let world_map = MapStaticData::synthetic_world_benchmark();
    let mut active_world = WorldState::new_world_benchmark(&world_map);
    // Warm up rayon global pool and sleep-list / scratch capacities over 2 active ticks.
    let _ = active_world.step_day();
    let _ = active_world.step_day();
    reseed_active_front(&mut active_world);
    active_world.mark_all_modifiers_dirty();
    let (m_act_world, s_act_world) = measure_global(|| black_box(active_world.step_day()));
    println!(
        "[alloc] active_step_day_world15k: allocs={} bytes={} metrics={m_act_world:?}",
        s_act_world.allocs, s_act_world.bytes
    );
    assert!(m_act_world.active_states_processed >= 256);
    assert!(m_act_world.active_locations_processed >= 1_000);
    assert!(m_act_world.modifiers_recomputed >= 600);
    assert_eq!(
        s_act_world.allocs, 0,
        "warmed active 15k World step_day must allocate 0"
    );
    assert_eq!(s_act_world.bytes, 0);

    // 4. Unified 280-entity build_color_lut_rgba8 across all 3 map modes.
    let Ok((_dir, mex_map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico + world_mvp map must load");
    };
    let catalog = DataCatalog::load_default();
    let mex_world = WorldState::new_from_scenario(&mex_map, &catalog);
    assert_eq!(mex_map.total_location_count(), 280);
    let expected_bytes = 280 * 12;

    for mode in [MapMode::Political, MapMode::Terrain, MapMode::Supply] {
        let (lut, s_lut) = measure_thread(|| {
            black_box(build_color_lut_rgba8(
                &mex_world,
                &mex_map,
                &catalog,
                mode,
                Some(LocationId(6)),
                Some(LocationId(269)),
            ))
        });
        println!(
            "[alloc] lut_280_{mode:?}: allocs={} bytes={} len={}",
            s_lut.allocs,
            s_lut.bytes,
            lut.len()
        );
        assert_eq!(lut.len(), expected_bytes);
        assert_eq!(s_lut.allocs, 1, "LUT build in {mode:?} must be 1 alloc");
        assert_eq!(
            s_lut.bytes, expected_bytes,
            "LUT build in {mode:?} must allocate exact 280*12 bytes"
        );
    }

    // 5. Active marching Corps step_day must allocate ZERO heap memory on daily movement ticks (T-13).
    let mut marching_world = WorldState::new_from_scenario(&mex_map, &catalog);
    let _ = kuro_core::order_move_corps(
        &mut marching_world.corps,
        &marching_world.locations.impassable,
        &mex_map,
        kuro_types::CorpsId(0),
        LocationId(6),
        false,
    );
    let _ = marching_world.step_day(); // warm scratch
    let (m_march, s_march) = measure_thread(|| black_box(marching_world.step_day()));
    println!(
        "[alloc] marching_corps_step_day: allocs={} bytes={} active_corps={}",
        s_march.allocs, s_march.bytes, m_march.active_corps_processed
    );
    assert!(m_march.active_corps_processed >= 1);
    assert_eq!(s_march.allocs, 0, "marching Corps step_day MUST allocate 0");
    assert_eq!(s_march.bytes, 0);
}
