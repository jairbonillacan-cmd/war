//! Baseline `SimRuntime` integration unit tests (ping latency, snapshot caching, Speed 4/5).

use crate::SimRuntime;
use kuro_types::{FrameSnapshot, LocationId, MapMode, RuntimeControl, SimCommand, UiTab};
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
fn worker_handles_ping_low_latency_while_paused() {
    let mut rt = SimRuntime::start_phase0();
    let t0 = Instant::now();
    assert!(rt.enqueue_control(RuntimeControl::Ping { nonce: 42 }));

    let seen = wait_until(&rt, Duration::from_millis(200), |s| s.ping_nonce == 42);
    let elapsed = t0.elapsed();
    assert!(seen.is_some(), "Ping was not reflected in FrameSnapshot");
    assert!(
        elapsed < Duration::from_millis(50),
        "Excessive ping round-trip latency: {elapsed:?}"
    );
    rt.shutdown();
}

#[test]
fn runtime_toggle_observe_and_map_mode_keep_checksum_identical() {
    let mut rt = SimRuntime::start_phase0();
    let initial_checksum = rt.load_snapshot().checksum_short.clone();

    assert!(rt.enqueue_control(RuntimeControl::ToggleObserve));
    assert!(rt.enqueue_control(RuntimeControl::SetMapMode { mode: 2 }));
    assert!(rt.enqueue_control(RuntimeControl::DumpChecksum));

    let snap = wait_until(&rt, Duration::from_millis(200), |s| {
        s.observe_mode
            && s.map_mode == MapMode::Supply
            && s.console_lines.iter().any(|l| l.contains("checksum="))
    });
    assert!(snap.is_some(), "Runtime controls were not processed");
    if let Some(s) = snap {
        assert_eq!(s.checksum_short, initial_checksum);
    }
    rt.shutdown();
}

#[test]
fn snapshot_caches_lut_labels_console_and_defers_checksum_until_requested() {
    let mut rt = SimRuntime::start_phase0();
    let snap0 = rt.load_snapshot();
    let initial_checksum = snap0.checksum_short.clone();

    // Tab-only focus update without changing selected_location reuses LUT, labels, and console Arcs.
    assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
        tab: UiTab::Country,
        selected_location: None,
        selected_state: None,
    }));
    let snap1 = wait_until(&rt, Duration::from_millis(200), |s| {
        s.active_tab == UiTab::Country
    });
    assert!(snap1.is_some(), "SetUiFocus was not applied");
    if let Some(s1) = snap1 {
        assert!(Arc::ptr_eq(&snap0.map_lut, &s1.map_lut));
        assert!(Arc::ptr_eq(&snap0.map_labels, &s1.map_labels));
        assert!(Arc::ptr_eq(&snap0.console_lines, &s1.console_lines));
        assert_eq!(s1.checksum_short, initial_checksum);

        // Selecting CDMX (or location 6) populates selected_location_view and updates LUT Row 2.
        assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
            tab: UiTab::Country,
            selected_location: Some(LocationId(6)),
            selected_state: None,
        }));
        let snap_sel = wait_until(&rt, Duration::from_millis(200), |s| {
            s.selected_location == Some(LocationId(6))
        });
        assert!(snap_sel.is_some());
        if let Some(ss) = snap_sel {
            assert!(ss.selected_location_view.is_some());
            assert!(!Arc::ptr_eq(&s1.map_lut, &ss.map_lut));
            assert!(Arc::ptr_eq(&s1.map_labels, &ss.map_labels));
        }

        // Mutating resources must NOT hash checksum until DumpChecksum is requested.
        assert!(rt.enqueue_sim(SimCommand::GiveResources {
            money: 500,
            material: 100,
        }));
        let snap2 = wait_until(&rt, Duration::from_millis(200), |s| {
            s.player_money == snap0.player_money + 500
        });
        assert!(snap2.is_some(), "GiveResources was not applied");
        if let Some(s2) = snap2 {
            assert!(!Arc::ptr_eq(&s1.console_lines, &s2.console_lines));
            assert_eq!(
                s2.checksum_short, initial_checksum,
                "Checksum should remain cached until explicit DumpChecksum"
            );

            assert!(rt.enqueue_control(RuntimeControl::DumpChecksum));
            let snap3 = wait_until(&rt, Duration::from_millis(200), |s| {
                s.checksum_short != initial_checksum
            });
            assert!(snap3.is_some(), "DumpChecksum did not refresh checksum");

            assert!(rt.enqueue_control(RuntimeControl::SetMapMode { mode: 2 }));
            let snap4 = wait_until(&rt, Duration::from_millis(200), |s| {
                s.map_mode == MapMode::Supply
            });
            assert!(snap4.is_some(), "SetMapMode was not applied");
            if let Some(s4) = snap4 {
                assert!(!Arc::ptr_eq(&s2.map_lut, &s4.map_lut));
            }
        }
    }
    rt.shutdown();
}

#[test]
fn speed4_ticks_are_not_starved_by_continuous_ui_commands() {
    let mut rt = SimRuntime::start_phase0();
    assert!(rt.enqueue_control(RuntimeControl::SetSpeed { speed: 4 }));

    let end = Instant::now() + Duration::from_millis(220);
    let mut loc_idx: u32 = 0;
    while Instant::now() < end {
        let _ = rt.enqueue_control(RuntimeControl::SetHoverLocation {
            location: Some(LocationId(loc_idx % 80)),
        });
        loc_idx = loc_idx.saturating_add(1);
        thread::sleep(Duration::from_millis(5));
    }

    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: true }));
    let snap = wait_until(&rt, Duration::from_millis(200), |s| s.paused);
    assert!(snap.is_some(), "Pause was not observed");
    if let Some(s) = snap {
        assert!(
            s.tick_count >= 2,
            "Continuous UI commands starved Speed 4 ticks (tick_count={})",
            s.tick_count
        );
    }
    rt.shutdown();
}

#[test]
fn speed5_batches_many_ticks_per_frame_budget_and_handles_debug_commands() {
    let mut rt = SimRuntime::start_phase0();
    let _ = rt.exec_debug_command("observe");
    let _ = rt.exec_debug_command("reload_data");
    assert!(rt.enqueue_control(RuntimeControl::SetSpeed { speed: 5 }));

    thread::sleep(Duration::from_millis(70));
    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: true }));
    let _ = rt.exec_debug_command("dump_checksum");

    let snap = wait_until(&rt, Duration::from_millis(200), |s| {
        s.paused && s.console_lines.iter().any(|l| l.contains("checksum="))
    });
    assert!(
        snap.is_some(),
        "Post-Speed5 pause/checksum snapshot missing"
    );
    if let Some(s) = snap {
        assert!(s.observe_mode);
        assert!(
            s.tick_count >= 50,
            "Speed 5 failed to batch significantly faster than 1 tick/16ms (ticks={})",
            s.tick_count
        );
        assert!(
            s.snapshot_version < s.tick_count,
            "Speed 5 should publish batched snapshots, not 1 per tick (ver={}, ticks={})",
            s.snapshot_version,
            s.tick_count
        );
        assert_eq!(rt.load_data_catalog().reload_generation, 2);
    }
    rt.shutdown();
}

#[test]
fn runtime_exposes_280_world_overlay_geo_picking_and_foreign_focus() {
    let mut rt = SimRuntime::start_phase0();
    let info = rt.map_runtime_info();
    assert_eq!(info.location_count, 280);
    assert_eq!(info.mexico_location_count, 84);
    assert_eq!(info.world_country_count, 196);
    assert_eq!(info.state_count, 32);
    assert_eq!(info.world_width, 8192);
    assert_eq!(info.world_height, 4096);
    assert_eq!(info.mexico_lon_min_x100, -11_850);
    assert_eq!(info.mexico_lon_max_x100, -8_650);
    assert_eq!(info.mexico_lat_min_x100, 1_400);
    assert_eq!(info.mexico_lat_max_x100, 3_300);
    assert!(rt.world_map_dir().is_some());

    let snap0 = rt.load_snapshot();
    assert_eq!(snap0.location_count, 280);
    assert_eq!(snap0.map_lut.len(), 280 * 3 * 4);
    assert_eq!(snap0.map_labels.len(), 66);

    // Unified geographic picking covers Mexico, foreign countries, and ocean.
    assert_eq!(
        rt.pick_location_at_lon_lat_x100(-9_913, 1_943),
        Some(LocationId(6))
    );
    assert_eq!(
        rt.pick_location_at_lon_lat_x100(-9_832, 3_908),
        Some(LocationId(269))
    );
    assert_eq!(rt.pick_location_at_lon_lat_x100(-14_000, 0), None);

    // Selecting and hovering foreign countries (84..279) updates snapshot, inspector, and LUT Row 2.
    assert!(rt.enqueue_control(RuntimeControl::SetUiFocus {
        tab: UiTab::None,
        selected_location: Some(LocationId(269)),
        selected_state: None,
    }));
    assert!(rt.enqueue_control(RuntimeControl::SetHoverLocation {
        location: Some(LocationId(108)),
    }));
    let snap_usa = wait_until(&rt, Duration::from_millis(200), |s| {
        s.selected_location == Some(LocationId(269)) && s.hovered_location == Some(LocationId(108))
    });
    assert!(snap_usa.is_some(), "Foreign SetUiFocus/Hover not applied");
    if let Some(s) = snap_usa {
        let Some(view) = s.selected_location_view.as_ref() else {
            panic!("expected SelectedLocationView for foreign country USA");
        };
        assert!(view.is_foreign);
        assert_eq!(view.iso_a3, "USA");
        assert_eq!(view.continent_key, "continent_north_america");
        assert_eq!(s.selected_state, None);
        let row2_base = 2 * 280 * 4;
        assert_eq!(s.map_lut[row2_base + 269 * 4], 255); // USA selected R
        assert_eq!(s.map_lut[row2_base + 108 * 4 + 1], 255); // Brazil hovered G
    }
    rt.shutdown();
}

#[test]
fn runtime_new_campaign_save_load_and_scenario_blocs_roundtrip() {
    let dir = std::env::temp_dir().join(format!("kuro_rt_save_t22_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut rt = match SimRuntime::try_start_with_saves(Some(dir.clone())) {
        Ok(r) => r,
        Err(e) => panic!("failed to start runtime with saves_dir: {e}"),
    };

    let blocs = rt.scenario_blocs();
    assert_eq!(blocs.len(), 8);
    assert_eq!(blocs[0].key, "bloc_northeast");
    assert_eq!(blocs[4].key, "bloc_west");

    assert!(rt.enqueue_control(RuntimeControl::NewCampaign {
        player_nation: kuro_types::NationId(4),
        observe_mode: false,
    }));
    let Some(s_west) = wait_until(&rt, Duration::from_millis(400), |s| {
        s.player_nation == kuro_types::NationId(4) && s.player_bloc_key.as_str() == "bloc_west"
    }) else {
        panic!("NewCampaign did not switch to West bloc");
    };
    assert_eq!(s_west.player_country.bloc_key, "bloc_west");

    assert!(rt.enqueue_control(RuntimeControl::SetSpeed { speed: 5 }));
    assert!(wait_until(&rt, Duration::from_millis(500), |s| s.tick_count >= 45).is_some());
    assert!(rt.enqueue_control(RuntimeControl::SetPaused { paused: true }));
    let Some(s_saved_pre) = wait_until(&rt, Duration::from_millis(400), |s| s.paused) else {
        panic!("pause timed out");
    };
    let saved_tick = s_saved_pre.tick_count;

    assert!(rt.enqueue_control(RuntimeControl::SaveGame {
        slot_name: "manual".to_string(),
    }));
    let Some(s_after_save) = wait_until(&rt, Duration::from_millis(500), |s| {
        s.last_save_notice.starts_with("Saved manual (")
    }) else {
        panic!("SaveGame notice did not appear");
    };
    assert!(s_after_save.last_save_notice.contains("ms)"));

    let saves = rt.list_saves();
    assert!(saves
        .iter()
        .any(|s| s.slot_name == "manual" && s.player_bloc_key == "bloc_west"));

    assert!(rt.enqueue_control(RuntimeControl::NewCampaign {
        player_nation: kuro_types::NationId(0),
        observe_mode: false,
    }));
    assert!(wait_until(&rt, Duration::from_millis(400), |s| {
        s.player_nation == kuro_types::NationId(0) && s.tick_count == 0
    })
    .is_some());

    assert!(rt.enqueue_control(RuntimeControl::LoadGame {
        slot_name: "manual".to_string(),
    }));
    let Some(s_loaded) = wait_until(&rt, Duration::from_millis(500), |s| {
        s.player_nation == kuro_types::NationId(4) && s.tick_count == saved_tick
    }) else {
        panic!("LoadGame did not restore saved West campaign");
    };
    assert_eq!(s_loaded.player_bloc_key.as_str(), "bloc_west");
    assert!(s_loaded.paused);

    rt.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
}
