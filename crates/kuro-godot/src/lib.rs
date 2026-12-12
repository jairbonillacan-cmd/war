#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Thin GDExtension adapter (`KuroBridge`) connecting `kuro-runtime` to Godot 4.7 (`gdext`).
//!
//! Architectural invariant (ADR-001, ADR-009, ADR-013):
//! - Depends ONLY on `kuro-types` and `kuro-runtime` (FORBIDDEN from importing `kuro-core` or `kuro-ai`).
//! - Zero simulation logic, zero debug command parsing, and zero locks on read paths.

use godot::classes::{INode, Node};
use godot::prelude::*;
use kuro_runtime::SimRuntime;
use kuro_types::{LocationId, RuntimeControl, RuntimeMessage, UiTab};

struct KuroExtension;

#[gdextension]
unsafe impl ExtensionLibrary for KuroExtension {}

/// Single Godot-exposed bridge class controlling and reading `SimRuntime`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct KuroBridge {
    base: Base<Node>,
    runtime: SimRuntime,
}

#[godot_api]
impl INode for KuroBridge {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            runtime: SimRuntime::start_phase0(),
        }
    }

    fn exit_tree(&mut self) {
        self.runtime.shutdown();
    }
}

#[godot_api]
impl KuroBridge {
    /// Lock-free atomic read of the current `FrameSnapshot` version.
    #[func]
    fn poll_snapshot_version(&self) -> i64 {
        self.runtime.load_snapshot().snapshot_version as i64
    }

    /// Returns static map raster metadata (`width`, `height`, `location_count`, `map_dir`).
    #[func]
    fn get_map_info_dict(&self) -> VarDictionary {
        let (width, height, location_count, map_dir) = self.runtime.map_info();
        vdict! {
            "width" => i64::from(width),
            "height" => i64::from(height),
            "location_count" => i64::from(location_count),
            "map_dir" => map_dir,
        }
    }

    /// Returns top-bar metrics and clock state from the latest immutable snapshot.
    #[func]
    fn get_top_bar_dict(&self) -> VarDictionary {
        let snap = self.runtime.load_snapshot();
        vdict! {
            "snapshot_version" => snap.snapshot_version as i64,
            "location_count" => i64::from(snap.location_count),
            "date" => snap.date_text.as_str(),
            "tick_count" => snap.tick_count as i64,
            "paused" => snap.paused,
            "speed" => i64::from(snap.speed.as_u8()),
            "observe_mode" => snap.observe_mode,
            "map_mode" => i64::from(snap.map_mode as u8),
            "last_tick_us" => snap.last_tick_us as i64,
            "checksum" => snap.checksum_short.as_str(),
            "lut_version" => snap.lut_version as i64,
            "labels_version" => snap.labels_version as i64,
            "money" => snap.player_money,
            "material" => snap.player_material,
            "manpower" => snap.player_manpower,
            "stability" => i64::from(snap.player_stability),
            "political_power" => i64::from(snap.player_political_power),
            "ping_nonce" => snap.ping_nonce as i64,
            "selected_location" => snap.selected_location.map_or(-1i64, |l| i64::from(l.0)),
            "hovered_location" => snap.hovered_location.map_or(-1i64, |l| i64::from(l.0)),
        }
    }

    /// Returns pre-computed Inspector fields for the currently selected location (empty dict if none).
    #[func]
    fn get_selected_location_dict(&self) -> VarDictionary {
        let snap = self.runtime.load_snapshot();
        let Some(view) = &snap.selected_location_view else {
            return VarDictionary::new();
        };
        vdict! {
            "location_id" => i64::from(view.location_id.0),
            "location_key" => view.location_key.as_str(),
            "state_id" => i64::from(view.state_id.0),
            "state_key" => view.state_key.as_str(),
            "terrain_id" => i64::from(view.terrain_id.0),
            "terrain_key" => view.terrain_key.as_str(),
            "defense_bonus_bp" => i64::from(view.defense_bonus_bp),
            "is_state_capital" => view.is_state_capital,
            "impassable" => view.impassable,
            "owner_nation" => i64::from(view.owner_nation.0),
            "owner_key" => view.owner_key.as_str(),
            "owner_trait_key" => view.owner_trait_key.as_str(),
            "owner_color_r" => i64::from(view.owner_color_rgb[0]),
            "owner_color_g" => i64::from(view.owner_color_rgb[1]),
            "owner_color_b" => i64::from(view.owner_color_rgb[2]),
            "control_bp" => i64::from(view.control_bp),
            "supply_bp" => i64::from(view.supply_bp),
        }
    }

    /// Returns cached faction map label anchors (updated ONLY when `labels_version` increments).
    #[func]
    fn get_map_labels_array(&self) -> Array<VarDictionary> {
        let snap = self.runtime.load_snapshot();
        let mut out = Array::new();
        for lbl in snap.map_labels.iter() {
            out.push(&vdict! {
                "nation_id" => i64::from(lbl.nation_id.0),
                "text_key" => lbl.text_key.as_str(),
                "u" => (lbl.u_bp as f64) / 10_000.0,
                "v" => (lbl.v_bp as f64) / 10_000.0,
                "color_r" => i64::from(lbl.color_rgb[0]),
                "color_g" => i64::from(lbl.color_rgb[1]),
                "color_b" => i64::from(lbl.color_rgb[2]),
                "location_count" => i64::from(lbl.location_count),
            });
        }
        out
    }

    /// Returns localized string dictionary for `"en"` or `"es"` loaded from `data/localization/*.ron`.
    #[func]
    fn get_localization_dict(&self, lang: GString) -> VarDictionary {
        let entries = self.runtime.localization_map(&lang.to_string());
        let mut dict = VarDictionary::new();
        for (k, v) in entries {
            dict.set(k.as_str(), v.as_str());
        }
        dict
    }

    /// Returns the flat 3-row RGBA8 `Color LUT` buffer for the GPU map shader.
    #[func]
    fn get_map_lut_bytes(&self) -> PackedByteArray {
        let snap = self.runtime.load_snapshot();
        PackedByteArray::from(snap.map_lut.as_slice())
    }

    /// Returns recent log lines for the F1 Debug Console.
    #[func]
    fn get_console_lines(&self) -> PackedStringArray {
        let snap = self.runtime.load_snapshot();
        let mut arr = PackedStringArray::new();
        for line in snap.console_lines.iter() {
            arr.push(line);
        }
        arr
    }

    /// O(1) lock-free location picking via `kuro-runtime` (OpenVic pattern).
    #[func]
    fn pick_location_at_uv(&self, u: f32, v: f32) -> i32 {
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return -1;
        }
        let u_bp = (u * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
        let v_bp = (v * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
        match self.runtime.pick_location_bp(u_bp, v_bp) {
            Some(loc) => loc.0 as i32,
            None => -1,
        }
    }

    /// Enqueues a JSON-serialized `RuntimeMessage` (`SimCommand` or `RuntimeControl`).
    #[func]
    fn enqueue_command_json(&self, cmd_json: GString) -> bool {
        let raw = cmd_json.to_string();
        match serde_json::from_str::<RuntimeMessage>(&raw) {
            Ok(msg) => self.runtime.enqueue(msg),
            Err(_) => false,
        }
    }

    #[func]
    fn toggle_pause(&self) -> bool {
        self.runtime.enqueue_control(RuntimeControl::TogglePause)
    }

    #[func]
    fn set_paused(&self, paused: bool) -> bool {
        self.runtime
            .enqueue_control(RuntimeControl::SetPaused { paused })
    }

    #[func]
    fn set_speed(&self, speed: i32) -> bool {
        let clamped = speed.clamp(0, 5) as u8;
        self.runtime
            .enqueue_control(RuntimeControl::SetSpeed { speed: clamped })
    }

    #[func]
    fn set_map_mode(&self, mode: i32) -> bool {
        let clamped = mode.clamp(0, 2) as u8;
        self.runtime
            .enqueue_control(RuntimeControl::SetMapMode { mode: clamped })
    }

    #[func]
    fn set_hover_location(&self, loc_id: i32) -> bool {
        let location = if loc_id < 0 {
            None
        } else {
            Some(LocationId(loc_id as u32))
        };
        self.runtime
            .enqueue_control(RuntimeControl::SetHoverLocation { location })
    }

    #[func]
    fn select_location(&self, loc_id: i32) -> bool {
        let selected_location = if loc_id < 0 {
            None
        } else {
            Some(LocationId(loc_id as u32))
        };
        self.runtime.enqueue_control(RuntimeControl::SetUiFocus {
            tab: UiTab::None,
            selected_location,
            selected_state: None,
        })
    }

    /// Dispatches a Jomini-style F1 debug console line directly to `kuro-runtime`.
    #[func]
    fn exec_debug_command(&self, line: GString) -> GString {
        GString::from(&self.runtime.exec_debug_command(&line.to_string()))
    }

    #[func]
    fn shutdown_sim(&mut self) {
        self.runtime.shutdown();
    }
}
