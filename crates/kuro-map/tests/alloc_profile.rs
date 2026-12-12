#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Deterministic heap allocation profiler for `kuro-map` A* pathfinding and map load timing.

use kuro_map::{MapStaticData, PathfindWorkspace};
use kuro_types::LocationId;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::mem::size_of;
use std::time::Instant;

struct CountingAlloc;

thread_local! {
    static TRACK: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

fn record_alloc(size: usize) {
    let _ = TRACK.try_with(|flag| {
        if flag.get() {
            ALLOCS.with(|c| c.set(c.get() + 1));
            BYTES.with(|b| b.set(b.get() + size));
        }
    });
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_alloc(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_alloc(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_alloc(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

fn measure<R>(f: impl FnOnce() -> R) -> (R, usize, usize) {
    ALLOCS.with(|c| c.set(0));
    BYTES.with(|b| b.set(0));
    TRACK.with(|t| t.set(true));
    let res = f();
    TRACK.with(|t| t.set(false));
    (res, ALLOCS.with(Cell::get), BYTES.with(Cell::get))
}

#[test]
fn pathfind_with_warmed_workspace_has_zero_scratch_allocations() {
    let mut load_us = Vec::with_capacity(5);
    let mut loaded_map = None;
    for _ in 0..5 {
        let t0 = Instant::now();
        let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
            panic!("compiled Mexico + world_mvp map must load");
        };
        load_us.push(t0.elapsed().as_micros());
        loaded_map = Some(map);
    }
    load_us.sort_unstable();
    println!(
        "[timing] load_mexico_compiled_us: median={} min={} max={} all={load_us:?}",
        load_us[2], load_us[0], load_us[4]
    );
    let Some(mex_map) = loaded_map else {
        panic!("expected loaded Mexico map");
    };

    // 1. Compiled Mexico A* with warmed workspace (reachable + unreachable).
    let mut mex_ws = PathfindWorkspace::with_capacity(mex_map.location_count as usize);
    let (mex_start, mex_goal) = (LocationId(0), LocationId(6));
    let _ = mex_map
        .graph
        .find_path_with_workspace(&mut mex_ws, mex_start, mex_goal, |_, _| true);

    let (mex_res, a_hit, b_hit) = measure(|| {
        black_box(mex_map.graph.find_path_with_workspace(
            &mut mex_ws,
            mex_start,
            mex_goal,
            |_, _| true,
        ))
    });
    let mex_len = mex_res.as_ref().map_or(0, |r| r.path.len());
    println!("[alloc] pathfind_mexico_hit: allocs={a_hit} bytes={b_hit} path_len={mex_len}");
    assert!(mex_len >= 2);
    assert_eq!(a_hit, 1, "warmed Mexico A* must do 1 exact path alloc");
    assert_eq!(b_hit, mex_len * size_of::<LocationId>());

    let (mex_none, a_miss, b_miss) = measure(|| {
        black_box(mex_map.graph.find_path_with_workspace(
            &mut mex_ws,
            mex_start,
            mex_goal,
            |_, _| false,
        ))
    });
    println!("[alloc] pathfind_mexico_unreachable: allocs={a_miss} bytes={b_miss}");
    assert!(mex_none.is_none());
    assert_eq!((a_miss, b_miss), (0, 0));

    // 2. 15,000-node World A* with warmed workspace (reachable + unreachable).
    let world_map = MapStaticData::synthetic_world_benchmark();
    let mut world_ws = PathfindWorkspace::with_capacity(world_map.location_count as usize);
    let (w_start, w_goal) = (LocationId(15 * 150 + 12), LocationId(84 * 150 + 137));
    let _ = world_map
        .graph
        .find_path_with_workspace(&mut world_ws, w_start, w_goal, |_, _| true);

    let (w_res, wa_hit, wb_hit) = measure(|| {
        black_box(world_map.graph.find_path_with_workspace(
            &mut world_ws,
            w_start,
            w_goal,
            |_, _| true,
        ))
    });
    let w_len = w_res.as_ref().map_or(0, |r| r.path.len());
    println!("[alloc] pathfind_world15k_hit: allocs={wa_hit} bytes={wb_hit} path_len={w_len}");
    assert!(w_len >= 190);
    assert_eq!(wa_hit, 1, "warmed 15k World A* must do 1 exact path alloc");
    assert_eq!(wb_hit, w_len * size_of::<LocationId>());

    let (w_none, wa_miss, wb_miss) = measure(|| {
        black_box(world_map.graph.find_path_with_workspace(
            &mut world_ws,
            w_start,
            w_goal,
            |loc, _| loc == w_start,
        ))
    });
    println!("[alloc] pathfind_world15k_unreachable: allocs={wa_miss} bytes={wb_miss}");
    assert!(w_none.is_none());
    assert_eq!((wa_miss, wb_miss), (0, 0));
}
