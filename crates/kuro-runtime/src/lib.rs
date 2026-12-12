#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Client-agnostic asynchronous simulation runtime for Kuro Engine (ADR-009, ADR-013).
//!
//! Owns `SimWorkerThread`, the bounded SPSC `RuntimeMessage` channel, lock-free
//! `ArcSwap<FrameSnapshot>` publication, immutable `Arc<MapStaticData>`, and immutable
//! `Arc<DataCatalog>`. Has ZERO dependencies on Godot, Bevy, wgpu, or any UI framework.

pub mod debug_console;
mod worker;

pub use debug_console::{parse_debug_command, DebugCommandAction};

use arc_swap::ArcSwap;
use crossbeam_channel::{bounded, Sender};
use kuro_core::{ConsoleLog, SimSessionState, WorldState};
use kuro_data::DataCatalog;
use kuro_map::{find_mexico_map_dir, MapStaticData};
use kuro_types::{FrameSnapshot, LocationId, RuntimeControl, RuntimeMessage, SimCommand};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use worker::{build_snapshot, SimWorker, SnapshotCache};

const COMMAND_CHANNEL_CAPACITY: usize = 256;

/// Presentation-agnostic handle to the live simulation worker thread.
pub struct SimRuntime {
    cmd_tx: Sender<RuntimeMessage>,
    snapshot: Arc<ArcSwap<FrameSnapshot>>,
    map_static: Arc<MapStaticData>,
    map_dir: String,
    data_catalog: Arc<ArcSwap<DataCatalog>>,
    worker: Option<JoinHandle<()>>,
}

impl SimRuntime {
    pub fn start_phase0() -> Self {
        let map_dir = find_mexico_map_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let map_static = Arc::new(MapStaticData::load_mexico_or_synthetic());
        let initial_catalog = Arc::new(DataCatalog::load_default());
        let data_catalog = Arc::new(ArcSwap::from(Arc::clone(&initial_catalog)));
        let world = WorldState::new_from_scenario(&map_static, &initial_catalog);
        let session = SimSessionState::default();
        let mut console = ConsoleLog::default();
        console.push(format!(
            "Kuro Engine v0.1 (Phase 2) initialized — Mexico ({} states, {} locs)",
            map_static.state_count, map_static.location_count
        ));
        console.push("Type 'help' in the F1 debug console to list available commands.");

        let mut cache =
            SnapshotCache::new(&world, &map_static, &initial_catalog, &session, &console);
        let initial_snapshot = build_snapshot(
            &world,
            &map_static,
            &initial_catalog,
            &session,
            &console,
            &mut cache,
        );
        let snapshot = Arc::new(ArcSwap::from_pointee(initial_snapshot));
        let (cmd_tx, cmd_rx) = bounded::<RuntimeMessage>(COMMAND_CHANNEL_CAPACITY);

        let worker_state = SimWorker {
            world,
            map_static: Arc::clone(&map_static),
            session,
            console,
            cache,
            data_catalog: initial_catalog,
            catalog_slot: Arc::clone(&data_catalog),
            cmd_rx,
            snapshot_slot: Arc::clone(&snapshot),
        };
        let worker = thread::Builder::new()
            .name("kuro-sim-worker".to_string())
            .spawn(move || worker_state.run())
            .ok();

        Self {
            cmd_tx,
            snapshot,
            map_static,
            map_dir,
            data_catalog,
            worker,
        }
    }

    /// Enqueues any `RuntimeMessage`, `SimCommand`, or `RuntimeControl` non-blockingly.
    pub fn enqueue(&self, msg: impl Into<RuntimeMessage>) -> bool {
        self.cmd_tx.try_send(msg.into()).is_ok()
    }

    /// Enqueues a deterministic gameplay `SimCommand` non-blockingly.
    pub fn enqueue_sim(&self, cmd: SimCommand) -> bool {
        self.enqueue(RuntimeMessage::Sim(cmd))
    }

    /// Enqueues a local `RuntimeControl` message non-blockingly.
    pub fn enqueue_control(&self, ctrl: RuntimeControl) -> bool {
        self.enqueue(RuntimeMessage::Control(ctrl))
    }

    /// Lock-free nanosecond read of the latest consistent `FrameSnapshot`.
    pub fn load_snapshot(&self) -> Arc<FrameSnapshot> {
        self.snapshot.load_full()
    }

    /// Lock-free read of the current immutable `DataCatalog`.
    pub fn load_data_catalog(&self) -> Arc<DataCatalog> {
        self.data_catalog.load_full()
    }

    /// Returns static map raster dimensions `(width, height, location_count)` and resolved asset dir.
    pub fn map_info(&self) -> (u32, u32, u32, &str) {
        (
            self.map_static.width,
            self.map_static.height,
            self.map_static.location_count,
            &self.map_dir,
        )
    }

    /// Returns cloned localization key-value map for `"en"` or `"es"` without touching the worker.
    pub fn localization_map(&self, lang: &str) -> BTreeMap<String, String> {
        self.data_catalog.load().localization_for(lang).clone()
    }

    /// O(1) lock-free location picking reading immutable `MapStaticData` without touching the worker.
    #[inline]
    pub fn pick_location_bp(&self, u_bp: u32, v_bp: u32) -> Option<LocationId> {
        self.map_static.pick_location_bp(u_bp, v_bp)
    }

    /// Parses and executes a Jomini-style F1 debug console command in pure Rust.
    pub fn exec_debug_command(&self, line: &str) -> String {
        match parse_debug_command(line) {
            DebugCommandAction::Reply(text) => text,
            DebugCommandAction::Enqueue { message, reply } => {
                let _ = self.enqueue(message);
                reply
            }
            DebugCommandAction::PickUvBp {
                u_bp,
                v_bp,
                raw_u,
                raw_v,
            } => {
                let loc = match (u_bp, v_bp) {
                    (Some(u), Some(v)) => match self.pick_location_bp(u, v) {
                        Some(id) => id.0 as i32,
                        None => -1,
                    },
                    _ => -1,
                };
                format!("-> pick_location_at_uv({raw_u}, {raw_v}) = {loc}")
            }
        }
    }

    /// Cleanly signals worker shutdown and joins the thread.
    pub fn shutdown(&mut self) {
        let _ = self
            .cmd_tx
            .try_send(RuntimeMessage::Control(RuntimeControl::Shutdown));
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for SimRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kuro_types::{MapMode, UiTab};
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
}
