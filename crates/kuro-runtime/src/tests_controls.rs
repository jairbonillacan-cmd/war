//! Hardening regression tests for R-14 (pause/resume speed & no-op churn) and R-15 (debug console).

use crate::debug_console::{parse_debug_command, parse_unit_decimal_to_bp, DebugCommandAction};
use crate::SimRuntime;
use kuro_types::{FrameSnapshot, LocationId, RuntimeControl, SimSpeed, UiTab};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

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

#[test]
fn r14_set_paused_true_preserves_last_non_paused_speed() {
    let mut rt = SimRuntime::start_phase0();
    assert!(rt.enqueue_control(RuntimeControl::SetSpeed { speed: 4 }));
    assert!(
        wait_until(&rt, Duration::from_millis(200), |s| !s.paused
            && s.speed == SimSpeed::Speed4)
        .is_some(),
        "SetSpeed(4) not observed"
    );

    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: true }));
    let paused_snap = wait_until(&rt, Duration::from_millis(200), |s| s.paused);
    assert!(paused_snap.is_some(), "SetPaused(true) not observed");
    if let Some(snap) = paused_snap {
        assert_eq!(snap.speed, SimSpeed::Speed4);
    }

    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: false }));
    let resumed_snap = wait_until(&rt, Duration::from_millis(200), |s| !s.paused);
    assert!(resumed_snap.is_some(), "SetPaused(false) not observed");
    if let Some(snap) = resumed_snap {
        assert_eq!(snap.speed, SimSpeed::Speed4);
    }
    rt.shutdown();
}

#[test]
fn r14_noop_controls_do_not_bump_snapshot_version() {
    let mut rt = SimRuntime::start_phase0();

    assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
        tab: UiTab::Country,
        selected_location: Some(LocationId(6)),
        selected_state: None,
    }));
    assert!(rt.enqueue_control(RuntimeControl::SetHoverLocation {
        location: Some(LocationId(6)),
    }));
    let snap1 = wait_until(&rt, Duration::from_millis(200), |s| {
        s.hovered_location == Some(LocationId(6)) && s.active_tab == UiTab::Country
    });
    assert!(snap1.is_some(), "Initial focus/hover not observed");
    let v1 = snap1.map_or(0, |s| s.snapshot_version);

    // Repeat identical hover, map mode (Political=0), paused=true, and UI focus: all no-ops.
    assert!(rt.enqueue_control(RuntimeControl::SetHoverLocation {
        location: Some(LocationId(6)),
    }));
    assert!(rt.enqueue_control(RuntimeControl::SetMapMode { mode: 0 }));
    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: true }));
    assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
        tab: UiTab::Country,
        selected_location: Some(LocationId(6)),
        selected_state: None,
    }));
    thread::sleep(Duration::from_millis(40));

    let v2 = rt.load_snapshot().snapshot_version;
    assert_eq!(
        v2, v1,
        "R-14: no-op controls bumped snapshot_version from {v1} to {v2}"
    );
    rt.shutdown();
}

#[test]
fn r15_parse_unit_decimal_rejects_malformed_plus_and_empty_digits() {
    assert_eq!(parse_unit_decimal_to_bp("+"), None);
    assert_eq!(parse_unit_decimal_to_bp("++0.5"), None);
    assert_eq!(parse_unit_decimal_to_bp("+."), None);
    assert_eq!(parse_unit_decimal_to_bp("."), None);
    assert_eq!(parse_unit_decimal_to_bp("1.00001"), None);
    assert_eq!(parse_unit_decimal_to_bp("+0.5"), Some(5_000));
}

#[test]
fn r15_parse_debug_command_rejects_malformed_args_and_supports_toggle_debug_ids() {
    for bad in [
        "help extra",
        "observe extra",
        "reload_data extra",
        "dump_checksum extra",
        "pause extra",
        "toggle_debug_ids extra",
        "speed",
        "speed abc",
        "speed -1",
        "speed +2",
        "speed 2 extra",
        "give_resources",
        "give_resources x y",
        "give_resources 100",
        "give_resources 100 y",
        "give_resources +100 50",
        "ping abc",
        "ping +1",
        "ping 1 2",
        "fire_event",
        "fire_event a b",
        "pick",
        "pick 0.5",
        "pick + 0.5",
        "pick ++0.5 0.5",
        "pick abc 0.5",
        "pick 0.5 1.5",
        "pick 0.5 0.5 0.5",
    ] {
        match parse_debug_command(bad) {
            DebugCommandAction::Reply(msg) => {
                assert!(
                    msg.starts_with("Usage:"),
                    "R-15: expected Usage error for '{bad}', got '{msg}'"
                );
            }
            other => {
                panic!("R-15: malformed command '{bad}' was not rejected (got {other:?})");
            }
        }
    }

    assert_eq!(
        parse_debug_command("toggle_debug_ids"),
        DebugCommandAction::ToggleDebugIds
    );
}

#[test]
fn r15_exec_debug_command_reports_enqueue_failure_and_toggles_debug_ids() {
    let mut rt = SimRuntime::start_phase0();
    assert!(!rt.debug_ids_enabled());
    assert_eq!(
        rt.exec_debug_command("toggle_debug_ids"),
        "-> debug_ids = ON"
    );
    assert!(rt.debug_ids_enabled());
    assert_eq!(
        rt.exec_debug_command("TOGGLE_DEBUG_IDS"),
        "-> debug_ids = OFF"
    );
    assert!(!rt.debug_ids_enabled());

    rt.shutdown();
    let reply = rt.exec_debug_command("observe");
    assert!(
        reply.contains("error") && reply.contains("dropped"),
        "R-15: exec_debug_command ignored enqueue()==false and returned '{reply}'"
    );
}

#[test]
fn r2_05_focus_and_hover_bounds_checked_and_foreign_clears_state() {
    let mut rt = SimRuntime::start_phase0();

    // 1. Out-of-bounds selected_location (280) must normalize to None (no split-brain).
    assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
        tab: UiTab::Country,
        selected_location: Some(LocationId(280)),
        selected_state: Some(kuro_types::StateId(99)),
    }));
    let snap = wait_until(&rt, Duration::from_millis(200), |s| {
        s.active_tab == UiTab::Country
    });
    assert!(snap.is_some(), "SetUiFocus tab change not observed");
    if let Some(s) = snap {
        assert_eq!(s.selected_location, None);
        assert_eq!(s.selected_location_view, None);
        assert_eq!(s.selected_state, None);
    }

    // 2. Out-of-bounds hover must NOT bump lut_version or snapshot_version when hover is None.
    let before = rt.load_snapshot();
    for bad_id in 280u32..285 {
        assert!(rt.enqueue_control(RuntimeControl::SetHoverLocation {
            location: Some(LocationId(bad_id)),
        }));
    }
    thread::sleep(Duration::from_millis(40));
    let after = rt.load_snapshot();
    assert_eq!(after.hovered_location, None);
    assert_eq!(
        after.lut_version, before.lut_version,
        "R2-05: OOB hover bumped lut_version"
    );
    assert_eq!(
        after.snapshot_version, before.snapshot_version,
        "R2-05: OOB hover bumped snapshot_version"
    );

    // 3. Foreign selected_location (USA = 269) + explicit StateId(2) must clear selected_state = None.
    assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
        tab: UiTab::Country,
        selected_location: Some(LocationId(269)),
        selected_state: Some(kuro_types::StateId(2)),
    }));
    let usa_snap = wait_until(&rt, Duration::from_millis(200), |s| {
        s.selected_location == Some(LocationId(269))
    });
    assert!(usa_snap.is_some(), "Foreign selection not observed");
    if let Some(s) = usa_snap {
        assert!(s.selected_location_view.is_some());
        assert_eq!(
            s.selected_state, None,
            "R2-05: foreign location must clear selected_state"
        );
    }
    rt.shutdown();
}
