//! Presentation-side snapshot latch and UI focus coordinator for `KuroBridge` (R-08).
//!
//! Separated from `#[derive(GodotClass)]` so the latching and tab-preservation invariants
//! are directly unit-testable with `cargo test -p kuro-godot` outside the Godot runtime.

use kuro_runtime::{MapRuntimeInfo, SimRuntime};
use kuro_types::{FrameSnapshot, LocationId, RuntimeControl, RuntimeMessage};
use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

pub(crate) struct BridgeCore {
    runtime: SimRuntime,
    latched: Arc<FrameSnapshot>,
}

impl BridgeCore {
    pub(crate) fn new() -> (Self, Option<io::Error>) {
        let (runtime, spawn_err) = match SimRuntime::try_start_phase0() {
            Ok(rt) => (rt, None),
            Err(err) => {
                let degraded = SimRuntime::start_degraded(&err);
                (degraded, Some(err))
            }
        };
        let latched = runtime.load_snapshot();
        (Self { runtime, latched }, spawn_err)
    }

    /// Latches the newest `FrameSnapshot` for the current frame and returns its version.
    /// Every getter reads from `self.latched` until the next call to `poll_snapshot_version`.
    pub(crate) fn poll_snapshot_version(&mut self) -> i64 {
        self.latched = self.runtime.load_snapshot();
        self.latched.snapshot_version as i64
    }

    /// Returns the single immutable snapshot latched for the current frame.
    #[inline]
    pub(crate) fn snapshot(&self) -> &FrameSnapshot {
        &self.latched
    }

    #[inline]
    pub(crate) fn map_runtime_info(&self) -> MapRuntimeInfo {
        self.runtime.map_runtime_info()
    }

    #[inline]
    pub(crate) fn localization_map(&self, lang: &str) -> BTreeMap<String, String> {
        self.runtime.localization_map(lang)
    }

    #[inline]
    pub(crate) fn pick_location_bp(&self, u_bp: u32, v_bp: u32) -> Option<LocationId> {
        self.runtime.pick_location_bp(u_bp, v_bp)
    }

    #[inline]
    pub(crate) fn pick_location_at_lon_lat_x100(
        &self,
        lon_x100: i32,
        lat_x100: i32,
    ) -> Option<LocationId> {
        self.runtime
            .pick_location_at_lon_lat_x100(lon_x100, lat_x100)
    }

    #[inline]
    pub(crate) fn enqueue(&self, msg: RuntimeMessage) -> bool {
        self.runtime.enqueue(msg)
    }

    #[inline]
    pub(crate) fn enqueue_control(&self, ctrl: RuntimeControl) -> bool {
        self.runtime.enqueue_control(ctrl)
    }

    /// Selects or clears a map location while preserving the active UI tab from the latched snapshot.
    pub(crate) fn select_location(&self, loc_id: i32) -> bool {
        let selected_location = if loc_id < 0 {
            None
        } else {
            Some(LocationId(loc_id as u32))
        };
        self.runtime.enqueue_control(RuntimeControl::SetUiFocus {
            tab: self.latched.active_tab,
            selected_location,
            selected_state: None,
        })
    }

    #[inline]
    pub(crate) fn exec_debug_command(&self, line: &str) -> String {
        self.runtime.exec_debug_command(line)
    }

    pub(crate) fn shutdown(&mut self) {
        self.runtime.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kuro_types::UiTab;
    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    fn r08_getters_stay_consistent_between_polls_and_select_location_preserves_active_tab() {
        let (mut bridge, spawn_err) = BridgeCore::new();
        assert!(spawn_err.is_none());

        let v0 = bridge.poll_snapshot_version();
        let s0_ver = bridge.snapshot().snapshot_version;
        let s0_lut = Arc::clone(&bridge.snapshot().map_lut);
        assert_eq!(s0_ver as i64, v0);

        // Run Speed 5 + Ping so the runtime publishes newer snapshots while we stay unpolled.
        assert!(bridge.enqueue_control(RuntimeControl::Ping { nonce: 11 }));
        assert!(bridge.enqueue_control(RuntimeControl::SetSpeed { speed: 5 }));
        let deadline = Instant::now() + Duration::from_millis(250);
        while bridge.runtime.load_snapshot().snapshot_version <= s0_ver + 1
            && Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(1));
        }
        assert!(bridge.runtime.load_snapshot().snapshot_version > s0_ver);

        // Every read before the next poll_snapshot_version() MUST see the exact latched snapshot.
        let s_same_frame = bridge.snapshot();
        assert_eq!(s_same_frame.snapshot_version, s0_ver);
        assert_eq!(s_same_frame.ping_nonce, 0);
        assert!(Arc::ptr_eq(&s0_lut, &s_same_frame.map_lut));

        // Polling latches the newer snapshot cleanly.
        assert!(bridge.enqueue_control(RuntimeControl::SetPaused { paused: true }));
        let v1 = bridge.poll_snapshot_version();
        assert!(v1 > v0);
        assert_eq!(bridge.snapshot().snapshot_version as i64, v1);

        // Open Country tab, poll to latch it, then call select_location(6): active_tab must stay Country.
        assert!(bridge.enqueue_control(RuntimeControl::SetUiFocus {
            tab: UiTab::Country,
            selected_location: None,
            selected_state: None,
        }));
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            bridge.poll_snapshot_version();
            if bridge.snapshot().active_tab == UiTab::Country {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(bridge.snapshot().active_tab, UiTab::Country);

        assert!(bridge.select_location(6));
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            bridge.poll_snapshot_version();
            if bridge.snapshot().selected_location == Some(LocationId(6)) {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(bridge.snapshot().selected_location, Some(LocationId(6)));
        assert_eq!(bridge.snapshot().active_tab, UiTab::Country);

        // Closing the inspector (-1) must also keep active_tab intact.
        assert!(bridge.select_location(-1));
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            bridge.poll_snapshot_version();
            if bridge.snapshot().selected_location.is_none() {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(bridge.snapshot().selected_location, None);
        assert_eq!(bridge.snapshot().active_tab, UiTab::Country);

        // Verify unified 280-entry world overlay metadata, geo picking, and foreign selection.
        let info = bridge.map_runtime_info();
        assert_eq!(info.location_count, 280);
        assert_eq!(info.mexico_location_count, 84);
        assert_eq!(info.world_country_count, 196);
        assert_eq!(info.world_width, 4096);
        assert_eq!(info.world_height, 2048);
        assert_eq!(
            bridge.pick_location_at_lon_lat_x100(-9_832, 3_908),
            Some(LocationId(269))
        );
        assert!(bridge.select_location(269));
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            bridge.poll_snapshot_version();
            if bridge.snapshot().selected_location == Some(LocationId(269)) {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(bridge.snapshot().location_count, 280);
        assert_eq!(bridge.snapshot().map_lut.len(), 280 * 3 * 4);
        assert!(bridge
            .snapshot()
            .selected_location_view
            .as_ref()
            .is_some_and(|v| v.is_foreign && v.iso_a3 == "USA"));

        bridge.shutdown();
    }
}
