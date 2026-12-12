#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Deterministic heap allocation profiler for steady-state `SimRuntime` snapshot publication.

use kuro_runtime::SimRuntime;
use kuro_types::{FrameSnapshot, RuntimeControl, UiTab};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

struct CountingAlloc;

static TRACK: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

fn record(size: usize) {
    if TRACK.load(Ordering::Relaxed) {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(size, Ordering::Relaxed);
    }
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

fn wait_until<F: Fn(&FrameSnapshot) -> bool>(
    rt: &SimRuntime,
    timeout: Duration,
    pred: F,
) -> Option<Arc<FrameSnapshot>> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let snap = rt.load_snapshot();
        if pred(&snap) {
            return Some(snap);
        }
        thread::yield_now();
    }
    None
}

fn assert_shared_arcs(base: &FrameSnapshot, next: &FrameSnapshot) {
    assert!(Arc::ptr_eq(&base.map_lut, &next.map_lut));
    assert!(Arc::ptr_eq(&base.map_labels, &next.map_labels));
    assert!(Arc::ptr_eq(&base.console_lines, &next.console_lines));
}

#[test]
fn runtime_steady_state_ticks_and_tab_switches_reuse_cached_arcs_without_lut_or_label_rebuilds() {
    let mut rt = SimRuntime::start_phase0();
    let snap0 = rt.load_snapshot();
    assert_eq!(snap0.map_lut.len(), 280 * 12);
    assert_eq!(snap0.map_labels.len(), 66);

    // 1. Measure 10 steady-state snapshot publications via tab switches (LUT/labels/console unchanged).
    ALLOCS.store(0, Ordering::SeqCst);
    BYTES.store(0, Ordering::SeqCst);
    TRACK.store(true, Ordering::SeqCst);

    let tabs = [UiTab::Country, UiTab::Diplomacy];
    let mut last_snap = Arc::clone(&snap0);
    for i in 0..10usize {
        let tab = tabs[i % 2];
        let target_ver = last_snap.snapshot_version + 1;
        assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
            tab,
            selected_location: None,
            selected_state: None,
        }));
        let Some(next) = wait_until(&rt, Duration::from_millis(500), |s| {
            s.snapshot_version >= target_ver && s.active_tab == tab
        }) else {
            panic!("tab switch #{i} did not publish snapshot");
        };
        assert_shared_arcs(&snap0, &next);
        last_snap = next;
    }

    TRACK.store(false, Ordering::SeqCst);
    let tab_allocs = ALLOCS.load(Ordering::SeqCst);
    let tab_bytes = BYTES.load(Ordering::SeqCst);
    println!(
        "[alloc] runtime_10_steady_snapshots: total_allocs={tab_allocs} total_bytes={tab_bytes} per_snap_allocs={} per_snap_bytes={}",
        tab_allocs / 10,
        tab_bytes / 10
    );

    // 2. Warm up Speed 5, then measure steady-state Speed 5 ticking (zero LUT/label/console rebuilds).
    assert!(rt.enqueue_control(RuntimeControl::SetSpeed { speed: 5 }));
    assert!(wait_until(&rt, Duration::from_millis(500), |s| s.tick_count >= 50).is_some());
    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: true }));
    let Some(pre_tick) = wait_until(&rt, Duration::from_millis(500), |s| s.paused) else {
        panic!("pause after warmup timed out");
    };

    ALLOCS.store(0, Ordering::SeqCst);
    BYTES.store(0, Ordering::SeqCst);
    TRACK.store(true, Ordering::SeqCst);

    assert!(rt.enqueue_control(RuntimeControl::SetSpeed { speed: 5 }));
    let target_ticks = pre_tick.tick_count + 200;
    let Some(after_run) = wait_until(&rt, Duration::from_millis(500), |s| {
        s.tick_count >= target_ticks
    }) else {
        panic!("Speed 5 steady run did not advance 200 ticks");
    };
    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: true }));
    let Some(post_tick) = wait_until(&rt, Duration::from_millis(500), |s| s.paused) else {
        panic!("pause after Speed 5 run timed out");
    };

    TRACK.store(false, Ordering::SeqCst);
    let run_allocs = ALLOCS.load(Ordering::SeqCst);
    let run_bytes = BYTES.load(Ordering::SeqCst);
    let ticks_done = post_tick.tick_count.saturating_sub(pre_tick.tick_count);
    let snaps_done = post_tick
        .snapshot_version
        .saturating_sub(pre_tick.snapshot_version);
    println!(
        "[alloc] runtime_speed5_steady: ticks={ticks_done} snaps={snaps_done} total_allocs={run_allocs} total_bytes={run_bytes} bytes_per_snap={}",
        if snaps_done > 0 { run_bytes / (snaps_done as usize) } else { 0 }
    );

    assert_shared_arcs(&snap0, &after_run);
    assert_shared_arcs(&snap0, &post_tick);
    assert!(
        tab_allocs <= 40 && tab_bytes / 10 < 1024,
        "steady snapshot exceeded budget: allocs={tab_allocs} bytes/snap={}",
        tab_bytes / 10
    );
    // Budget covers Phase 3-4 live production & historical event/news snapshot views while
    // `assert_shared_arcs` strictly forbids LUT, map-label, or console rebuilds.
    let max_speed5_bytes = (snaps_done as usize).saturating_add(2) * 2048;
    assert!(
        run_bytes < max_speed5_bytes,
        "Speed 5 burst allocated {run_bytes} bytes (limit < {max_speed5_bytes})"
    );
    rt.shutdown();
}
