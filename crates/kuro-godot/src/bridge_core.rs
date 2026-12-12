//! Presentation-side snapshot latch and UI focus coordinator for `KuroBridge` (R-08).
//!
//! Separated from `#[derive(GodotClass)]` so the latching and tab-preservation invariants
//! are directly unit-testable with `cargo test -p kuro-godot` outside the Godot runtime.

use kuro_runtime::{MapRuntimeInfo, SimRuntime};
use kuro_types::{
    FrameSnapshot, LocationId, RuntimeControl, RuntimeMessage, SavePreviewView, ScenarioBlocView,
};
use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

/// Converts normalized map UV floats (`0.0..=1.0`) to fixed-point basis points (`0..=10_000`).
/// Returns `None` for NaN, infinite, or out-of-range coordinates.
#[inline]
pub(crate) fn uv_to_bp(u: f32, v: f32) -> Option<(u32, u32)> {
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
        return None;
    }
    let u_bp = (u * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
    let v_bp = (v * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
    Some((u_bp, v_bp))
}

/// Converts geographic `(lon_deg, lat_deg)` to fixed-point hundredths of a degree.
/// Wraps finite longitude into `[-180.0, 180.0)` and rejects non-finite inputs or `|lat_deg| > 90.0`.
#[inline]
pub(crate) fn lon_lat_deg_to_x100(lon_deg: f64, lat_deg: f64) -> Option<(i32, i32)> {
    if !lon_deg.is_finite() || !lat_deg.is_finite() || !(-90.0..=90.0).contains(&lat_deg) {
        return None;
    }
    let mut wrapped_lon = lon_deg.rem_euclid(360.0);
    if wrapped_lon >= 180.0 {
        wrapped_lon -= 360.0;
    }
    let lon_x100 = (wrapped_lon * 100.0).round() as i32;
    let lat_x100 = (lat_deg * 100.0).round() as i32;
    Some((lon_x100, lat_x100))
}

pub(crate) struct BridgeCore {
    runtime: SimRuntime,
    latched: Arc<FrameSnapshot>,
}

impl BridgeCore {
    pub(crate) fn new() -> (Self, Option<io::Error>) {
        #[cfg(not(test))]
        let start = SimRuntime::try_start_interactive();
        #[cfg(test)]
        let start = SimRuntime::try_start_phase0();
        let (runtime, spawn_err) = match start {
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
    pub(crate) fn pick_location_at_uv(&self, u: f32, v: f32) -> i32 {
        let Some((u_bp, v_bp)) = uv_to_bp(u, v) else {
            return -1;
        };
        match self.runtime.pick_location_bp(u_bp, v_bp) {
            Some(loc) => loc.0 as i32,
            None => -1,
        }
    }

    #[inline]
    pub(crate) fn pick_location_at_lon_lat(&self, lon_deg: f64, lat_deg: f64) -> i64 {
        let Some((lon_x100, lat_x100)) = lon_lat_deg_to_x100(lon_deg, lat_deg) else {
            return -1;
        };
        match self
            .runtime
            .pick_location_at_lon_lat_x100(lon_x100, lat_x100)
        {
            Some(loc) => i64::from(loc.0),
            None => -1,
        }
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
    pub(crate) fn list_saves(&self) -> Vec<SavePreviewView> {
        self.runtime.list_saves()
    }

    #[inline]
    pub(crate) fn scenario_blocs(&self) -> Vec<ScenarioBlocView> {
        self.runtime.scenario_blocs()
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

        // Selecting loc_id = 0 selects LocationId(0), and negative IDs (e.g. -2) clear selection.
        assert!(bridge.select_location(0));
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            bridge.poll_snapshot_version();
            if bridge.snapshot().selected_location == Some(LocationId(0)) {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(bridge.snapshot().selected_location, Some(LocationId(0)));
        assert!(bridge.select_location(-2));
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            bridge.poll_snapshot_version();
            if bridge.snapshot().selected_location.is_none() {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(bridge.snapshot().selected_location, None);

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
        assert_eq!(bridge.pick_location_at_lon_lat(-98.32, 39.08), 269);
        assert_eq!(bridge.pick_location_at_lon_lat(-140.0, 0.0), -1); // Pacific ocean
        assert_eq!(bridge.pick_location_at_lon_lat(0.0, -95.0), -1);
        assert_eq!(bridge.pick_location_at_lon_lat(0.0, -85.0), 91);
        assert_eq!(bridge.pick_location_at_uv(0.6053, 0.7142), 6);
        assert_eq!(bridge.pick_location_at_uv(0.20, 0.80), -1); // Pacific ocean UV
        assert_eq!(bridge.pick_location_at_uv(-0.1, 0.5), -1);

        // Verify localization_map, enqueue, and exec_debug_command forwarding.
        let l10n_en = bridge.localization_map("en");
        assert_eq!(
            l10n_en.get("country_united_states").map(String::as_str),
            Some("United States")
        );
        let l10n_es = bridge.localization_map("es");
        assert_eq!(
            l10n_es.get("country_united_states").map(String::as_str),
            Some("Estados Unidos")
        );
        assert_eq!(
            bridge.exec_debug_command("toggle_debug_ids"),
            "-> debug_ids = ON"
        );
        assert!(bridge.enqueue(RuntimeMessage::Control(RuntimeControl::Ping { nonce: 77 })));
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            bridge.poll_snapshot_version();
            if bridge.snapshot().ping_nonce == 77 {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(bridge.snapshot().ping_nonce, 77);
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
        assert!(!bridge.enqueue_control(RuntimeControl::ToggleObserve));
        assert!(!bridge.enqueue(RuntimeMessage::Control(RuntimeControl::ToggleObserve)));
    }

    #[test]
    fn r2_06_coord_converters_reject_non_finite_and_out_of_range_inputs() {
        assert_eq!(uv_to_bp(0.0, 0.0), Some((0, 0)));
        assert_eq!(uv_to_bp(1.0, 1.0), Some((10_000, 10_000)));
        assert_eq!(uv_to_bp(0.5, 0.25), Some((5_000, 2_500)));
        for &(u, v) in &[
            (f32::NAN, 0.5),
            (0.5, f32::NAN),
            (f32::INFINITY, 0.5),
            (0.5, f32::NEG_INFINITY),
            (-0.0001, 0.5),
            (1.0001, 0.5),
            (0.5, -0.0001),
            (0.5, 1.0001),
        ] {
            assert_eq!(uv_to_bp(u, v), None, "uv_to_bp({u}, {v}) must be None");
        }

        assert_eq!(lon_lat_deg_to_x100(-99.13, 19.43), Some((-9_913, 1_943)));
        assert_eq!(lon_lat_deg_to_x100(180.0, 90.0), Some((-18_000, 9_000)));
        assert_eq!(lon_lat_deg_to_x100(-180.0, -90.0), Some((-18_000, -9_000)));
        assert_eq!(lon_lat_deg_to_x100(179.999, 0.0), Some((18_000, 0)));
        assert_eq!(lon_lat_deg_to_x100(260.87, 19.43), Some((-9_913, 1_943)));
        assert!(lon_lat_deg_to_x100(f64::MAX, 0.0)
            .is_some_and(|(lon, lat)| (-18_000..=18_000).contains(&lon) && lat == 0));
        assert!(lon_lat_deg_to_x100(-f64::MAX, 0.0)
            .is_some_and(|(lon, lat)| (-18_000..=18_000).contains(&lon) && lat == 0));

        for &(lon, lat) in &[
            (f64::NAN, 0.0),
            (0.0, f64::NAN),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
            (0.0, f64::INFINITY),
            (0.0, f64::NEG_INFINITY),
            (0.0, 90.5),
            (0.0, -90.5),
            (0.0, 90.0001),
            (0.0, -90.0001),
        ] {
            assert_eq!(
                lon_lat_deg_to_x100(lon, lat),
                None,
                "lon_lat_deg_to_x100({lon}, {lat}) must be None"
            );
        }
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(256))]

        #[test]
        fn prop_lon_lat_deg_to_x100_enforces_finite_and_latitude_bounds(
            lon in proptest::prop_oneof![
                -1080.0f64..=1080.0,
                proptest::prelude::Just(f64::NAN),
                proptest::prelude::Just(f64::INFINITY),
                proptest::prelude::Just(f64::NEG_INFINITY),
                proptest::prelude::Just(f64::MAX),
                proptest::prelude::Just(-f64::MAX),
                proptest::prelude::Just(180.0),
                proptest::prelude::Just(-180.0),
                proptest::prelude::Just(179.999),
            ],
            lat in proptest::prop_oneof![
                -180.0f64..=180.0,
                proptest::prelude::Just(f64::NAN),
                proptest::prelude::Just(f64::INFINITY),
                proptest::prelude::Just(f64::NEG_INFINITY),
                proptest::prelude::Just(90.0),
                proptest::prelude::Just(-90.0),
                proptest::prelude::Just(90.5),
                proptest::prelude::Just(-90.5),
            ],
        ) {
            let res = lon_lat_deg_to_x100(lon, lat);
            if !lon.is_finite() || !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
                proptest::prop_assert_eq!(res, None);
            } else {
                let Some((lx, ly)) = res else {
                    proptest::prop_assert!(false, "valid finite ({lon}, {lat}) must return Some");
                    unreachable!();
                };
                proptest::prop_assert!((-18_000..=18_000).contains(&lx));
                proptest::prop_assert!((-9_000..=9_000).contains(&ly));
            }
        }

        #[test]
        fn prop_uv_to_bp_enforces_unit_square_bounds(
            u in proptest::prop_oneof![
                -2.0f32..=2.0,
                proptest::prelude::Just(f32::NAN),
                proptest::prelude::Just(f32::INFINITY),
                proptest::prelude::Just(f32::NEG_INFINITY),
                proptest::prelude::Just(0.0),
                proptest::prelude::Just(1.0),
            ],
            v in proptest::prop_oneof![
                -2.0f32..=2.0,
                proptest::prelude::Just(f32::NAN),
                proptest::prelude::Just(f32::INFINITY),
                proptest::prelude::Just(f32::NEG_INFINITY),
                proptest::prelude::Just(0.0),
                proptest::prelude::Just(1.0),
            ],
        ) {
            let res = uv_to_bp(u, v);
            if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                proptest::prop_assert_eq!(res, None);
            } else {
                let Some((ub, vb)) = res else {
                    proptest::prop_assert!(false, "valid UV ({u}, {v}) must return Some");
                    unreachable!();
                };
                proptest::prop_assert!(ub <= 10_000);
                proptest::prop_assert!(vb <= 10_000);
            }
        }
    }
}
