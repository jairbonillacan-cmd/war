#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Stage B Round 3 Extreme Stress Gate: 4,000-message interleaved command flood against `SimRuntime`.

use kuro_runtime::SimRuntime;
use kuro_types::{
    FrameSnapshot, LocationId, RuntimeControl, RuntimeMessage, SimCommand, StateId, UiTab,
};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const TOTAL_FLOOD_MESSAGES: usize = 4_000;
const FINAL_PING_NONCE: u64 = 0x57E5_4000;
const TABS: [UiTab; 5] = [
    UiTab::None,
    UiTab::Country,
    UiTab::WeaponsTech,
    UiTab::Diplomacy,
    UiTab::Army,
];

fn enqueue_with_backpressure(rt: &SimRuntime, msg: RuntimeMessage, deadline: Instant) -> bool {
    let mut retries = 0usize;
    loop {
        if rt.enqueue(msg.clone()) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        retries += 1;
        if retries.is_multiple_of(16) {
            thread::sleep(Duration::from_micros(200));
        } else {
            thread::yield_now();
        }
    }
}

fn assert_snapshot_consistent(snap: &FrameSnapshot) {
    assert_eq!(snap.location_count, 280);
    assert_eq!(snap.map_lut.len(), 280 * 12);
    assert_eq!(
        snap.selected_location.is_some(),
        snap.selected_location_view.is_some(),
        "selected_location ({:?}) vs selected_location_view desynced",
        snap.selected_location
    );
    if let (Some(sel), Some(view)) = (snap.selected_location, snap.selected_location_view.as_ref())
    {
        assert_eq!(view.location_id, sel);
    }
}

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
        thread::sleep(Duration::from_millis(1));
    }
    None
}

fn flood_message(i: usize) -> RuntimeMessage {
    match i % 10 {
        0 => RuntimeControl::SetMapMode {
            mode: (i % 3) as u8,
        }
        .into(),
        1 => RuntimeControl::SetUiFocus {
            tab: TABS[i % TABS.len()],
            selected_location: Some(LocationId((i % 84) as u32)),
            selected_state: Some(StateId((i % 32) as u16)),
        }
        .into(),
        2 => RuntimeControl::SetUiFocus {
            tab: TABS[(i + 1) % TABS.len()],
            selected_location: Some(LocationId(84 + (i % 196) as u32)),
            selected_state: None,
        }
        .into(),
        3 => RuntimeControl::SetUiFocus {
            tab: UiTab::None,
            selected_location: Some(LocationId(99_999 + (i as u32))),
            selected_state: Some(StateId(999)),
        }
        .into(),
        4 => RuntimeControl::SetHoverLocation {
            location: (i % 20 != 4).then_some(LocationId((i % 285) as u32)),
        }
        .into(),
        5 => SimCommand::GiveResources {
            money: 10,
            material: 5,
        }
        .into(),
        6 => RuntimeControl::TogglePause.into(),
        7 => RuntimeControl::SetSpeed { speed: 5 }.into(),
        8 => RuntimeControl::DumpChecksum.into(),
        _ => RuntimeControl::SetUiFocus {
            tab: UiTab::Country,
            selected_location: Some(LocationId(6)),
            selected_state: None,
        }
        .into(),
    }
}

#[test]
fn stress_command_flood_4000_interleaved_messages_no_deadlock_and_fast_shutdown() {
    let mut rt = SimRuntime::start_phase0();
    assert!(rt.is_worker_alive());
    assert_snapshot_consistent(&rt.load_snapshot());

    let flood_start = Instant::now();
    let deadline = flood_start + Duration::from_secs(10);
    let (mut backpressure_waits, mut snapshot_checks) = (0usize, 0usize);

    for i in 0..TOTAL_FLOOD_MESSAGES {
        let msg = flood_message(i);
        if !rt.enqueue(msg.clone()) {
            backpressure_waits += 1;
            assert!(
                enqueue_with_backpressure(&rt, msg, deadline),
                "command flood timed out / deadlocked at message {i}"
            );
        }
        if i.is_multiple_of(100) {
            assert_snapshot_consistent(&rt.load_snapshot());
            snapshot_checks += 1;
        }
    }

    assert!(enqueue_with_backpressure(
        &rt,
        RuntimeControl::SetPaused { paused: true }.into(),
        deadline,
    ));
    assert!(enqueue_with_backpressure(
        &rt,
        RuntimeControl::Ping {
            nonce: FINAL_PING_NONCE,
        }
        .into(),
        deadline,
    ));

    let Some(final_snap) = wait_until(&rt, Duration::from_secs(5), |s| {
        s.ping_nonce == FINAL_PING_NONCE && s.paused
    }) else {
        panic!("worker failed to drain 4,000-message flood before timeout");
    };
    let flood_ms = flood_start.elapsed().as_millis();

    assert_snapshot_consistent(&final_snap);
    assert_eq!(final_snap.selected_location, Some(LocationId(6)));
    assert!(flood_ms < 5_000, "flood took {flood_ms} ms (>= 5000 ms)");

    let shut_t0 = Instant::now();
    rt.shutdown();
    let shut_ms = shut_t0.elapsed().as_millis();
    assert!(!rt.is_worker_alive());
    assert!(shut_ms < 500, "shutdown took {shut_ms} ms (>= 500 ms)");

    println!(
        "[stress_command_flood] msgs={TOTAL_FLOOD_MESSAGES} flood_ms={flood_ms} shutdown_ms={shut_ms} backpressure_waits={backpressure_waits} snapshot_checks={snapshot_checks} final_ver={} final_ticks={}",
        final_snap.snapshot_version, final_snap.tick_count
    );
}
