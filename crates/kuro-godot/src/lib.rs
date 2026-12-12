#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Thin GDExtension adapter (`KuroBridge`) connecting `kuro-runtime` to Godot 4.7 (`gdext`).
//!
//! Architectural invariant (ADR-001, ADR-009, ADR-013):
//! - Depends ONLY on `kuro-types` and `kuro-runtime` (FORBIDDEN from importing `kuro-core` or `kuro-ai`).
//! - Zero simulation logic, zero debug command parsing, and single-snapshot latching per frame.

mod bridge_core;

use bridge_core::BridgeCore;
use godot::classes::{INode, Node};
use godot::prelude::*;
use kuro_types::{CorpsId, LocationId, RuntimeControl, RuntimeMessage, SimCommand};

struct KuroExtension;

#[gdextension]
unsafe impl ExtensionLibrary for KuroExtension {}

/// Single Godot-exposed bridge class controlling and reading `SimRuntime`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct KuroBridge {
    base: Base<Node>,
    core: BridgeCore,
}

#[godot_api]
impl INode for KuroBridge {
    fn init(base: Base<Node>) -> Self {
        let (core, spawn_err) = BridgeCore::new();
        if let Some(err) = spawn_err {
            godot_error!("[kuro] Failed to start simulation worker thread: {err}");
        }
        Self { base, core }
    }

    fn exit_tree(&mut self) {
        self.core.shutdown();
    }
}

#[godot_api]
impl KuroBridge {
    /// Latches one consistent `Arc<FrameSnapshot>` for the current frame and returns its version.
    /// All getter methods read exclusively from this latched snapshot until the next poll.
    #[func]
    fn poll_snapshot_version(&mut self) -> i64 {
        self.core.poll_snapshot_version()
    }

    /// Returns static map and world-overlay metadata for Godot shader and camera setup.
    #[func]
    fn get_map_info_dict(&self) -> VarDictionary {
        let info = self.core.map_runtime_info();
        vdict! {
            "width" => i64::from(info.width),
            "height" => i64::from(info.height),
            "location_count" => i64::from(info.location_count),
            "mexico_location_count" => i64::from(info.mexico_location_count),
            "world_country_count" => i64::from(info.world_country_count),
            "state_count" => i64::from(info.state_count),
            "map_dir" => info.map_dir.as_str(),
            "world_dir" => info.world_dir.as_str(),
            "world_width" => i64::from(info.world_width),
            "world_height" => i64::from(info.world_height),
            "mexico_lon_min" => f64::from(info.mexico_lon_min_x100) / 100.0,
            "mexico_lon_max" => f64::from(info.mexico_lon_max_x100) / 100.0,
            "mexico_lat_min" => f64::from(info.mexico_lat_min_x100) / 100.0,
            "mexico_lat_max" => f64::from(info.mexico_lat_max_x100) / 100.0,
        }
    }

    /// Returns top-bar metrics and clock state from the latched frame snapshot.
    #[func]
    fn get_top_bar_dict(&self) -> VarDictionary {
        let snap = self.core.snapshot();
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
            "corps_version" => snap.corps_version as i64,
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

    /// Returns pre-computed Inspector fields for the selected location from the latched snapshot.
    #[func]
    fn get_selected_location_dict(&self) -> VarDictionary {
        let snap = self.core.snapshot();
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
            "is_foreign" => view.is_foreign,
            "iso_a3" => view.iso_a3.as_str(),
            "continent_key" => view.continent_key.as_str(),
        }
    }

    /// Returns cached 3-tier map label anchors from the latched snapshot.
    #[func]
    fn get_map_labels_array(&self) -> Array<VarDictionary> {
        let snap = self.core.snapshot();
        let mut out = Array::new();
        for lbl in snap.map_labels.iter() {
            out.push(&vdict! {
                "nation_id" => i64::from(lbl.nation_id.0),
                "text_key" => lbl.text_key.as_str(),
                "u" => (lbl.u_bp as f64) / 10_000.0,
                "v" => (lbl.v_bp as f64) / 10_000.0,
                "lon" => f64::from(lbl.lon_x100) / 100.0,
                "lat" => f64::from(lbl.lat_x100) / 100.0,
                "tier" => i64::from(lbl.tier),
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
        let entries = self.core.localization_map(&lang.to_string());
        let mut dict = VarDictionary::new();
        for (k, v) in entries {
            dict.set(k.as_str(), v.as_str());
        }
        dict
    }

    /// Returns the flat 3-row RGBA8 `Color LUT` buffer from the latched snapshot.
    #[func]
    fn get_map_lut_bytes(&self) -> PackedByteArray {
        let snap = self.core.snapshot();
        PackedByteArray::from(snap.map_lut.as_slice())
    }

    /// Returns recent log lines for the F1 Debug Console from the latched snapshot.
    #[func]
    fn get_console_lines(&self) -> PackedStringArray {
        let snap = self.core.snapshot();
        let mut arr = PackedStringArray::new();
        for line in snap.console_lines.iter() {
            arr.push(line);
        }
        arr
    }

    /// O(1) lock-free location picking via `kuro-runtime` (OpenVic pattern).
    #[func]
    fn pick_location_at_uv(&self, u: f32, v: f32) -> i32 {
        self.core.pick_location_at_uv(u, v)
    }

    /// O(1) lock-free unified geographic picking (`0..83` Mexico, `84..279` foreign nation, `-1` ocean).
    #[func]
    fn pick_location_at_lon_lat(&self, lon_deg: f64, lat_deg: f64) -> i64 {
        self.core.pick_location_at_lon_lat(lon_deg, lat_deg)
    }

    /// Enqueues a JSON-serialized `RuntimeMessage` (`SimCommand` or `RuntimeControl`).
    #[func]
    fn enqueue_command_json(&self, cmd_json: GString) -> bool {
        let raw = cmd_json.to_string();
        match serde_json::from_str::<RuntimeMessage>(&raw) {
            Ok(msg) => self.core.enqueue(msg),
            Err(_) => false,
        }
    }

    #[func]
    fn toggle_pause(&self) -> bool {
        self.core.enqueue_control(RuntimeControl::TogglePause)
    }

    #[func]
    fn set_paused(&self, paused: bool) -> bool {
        self.core
            .enqueue_control(RuntimeControl::SetPaused { paused })
    }

    #[func]
    fn set_speed(&self, speed: i32) -> bool {
        let clamped = speed.clamp(0, 5) as u8;
        self.core
            .enqueue_control(RuntimeControl::SetSpeed { speed: clamped })
    }

    #[func]
    fn set_map_mode(&self, mode: i32) -> bool {
        let clamped = mode.clamp(0, 2) as u8;
        self.core
            .enqueue_control(RuntimeControl::SetMapMode { mode: clamped })
    }

    #[func]
    fn set_hover_location(&self, loc_id: i32) -> bool {
        let location = if loc_id < 0 {
            None
        } else {
            Some(LocationId(loc_id as u32))
        };
        self.core
            .enqueue_control(RuntimeControl::SetHoverLocation { location })
    }

    /// Selects a map location while preserving the active UI tab from the latched snapshot.
    #[func]
    fn select_location(&self, loc_id: i32) -> bool {
        self.core.select_location(loc_id)
    }

    /// Returns cached Operational Corps views from the latched snapshot (`T-13`).
    #[func]
    fn get_corps_array(&self) -> Array<VarDictionary> {
        let snap = self.core.snapshot();
        let mut out = Array::new();
        for c in snap.corps.iter() {
            let mut route = PackedFloat32Array::new();
            for pt in &c.route_geo_x100 {
                route.push((pt[0] as f32) / 100.0);
                route.push((pt[1] as f32) / 100.0);
            }
            out.push(&vdict! {
                "corps_id" => i64::from(c.corps_id.0),
                "owner" => i64::from(c.owner.0),
                "owner_key" => c.owner_key.as_str(),
                "ordinal" => i64::from(c.ordinal),
                "location" => i64::from(c.location.0),
                "next_location" => c.next_location.map_or(-1i64, |l| i64::from(l.0)),
                "target_location" => c.target_location.map_or(-1i64, |l| i64::from(l.0)),
                "move_progress" => f64::from(c.move_progress_bp) / 10_000.0,
                "route_geo" => &route,
                "infantry" => i64::from(c.brigades[0]),
                "artillery" => i64::from(c.brigades[1]),
                "armor" => i64::from(c.brigades[2]),
                "org_bp" => i64::from(c.org_bp),
                "strength_bp" => i64::from(c.strength_bp),
                "entrench_bp" => i64::from(c.entrench_bp),
                "supply_bp" => i64::from(c.supply_bp),
                "frontline_order" => i64::from(c.frontline_order as u8),
                "lon" => f64::from(c.lon_x100) / 100.0,
                "lat" => f64::from(c.lat_x100) / 100.0,
                "next_lon" => f64::from(c.next_lon_x100) / 100.0,
                "next_lat" => f64::from(c.next_lat_x100) / 100.0,
                "color_r" => i64::from(c.color_rgb[0]),
                "color_g" => i64::from(c.color_rgb[1]),
                "color_b" => i64::from(c.color_rgb[2]),
                "is_moving" => c.is_moving,
                "in_combat" => c.in_combat,
            });
        }
        out
    }

    /// Returns currently selected `CorpsId`s from the latched snapshot (`T-13`).
    #[func]
    fn get_selected_corps_ids(&self) -> PackedInt32Array {
        let snap = self.core.snapshot();
        let mut out = PackedInt32Array::new();
        for cid in snap.selected_corps.iter() {
            out.push(cid.0 as i32);
        }
        out
    }

    /// Selects a set of Operational Corps (local session control; does not mutate simulation state).
    #[func]
    fn select_corps(&self, ids: PackedInt32Array) -> bool {
        let mut corps_ids = Vec::with_capacity(ids.len());
        for raw in ids.as_slice() {
            if *raw >= 0 {
                corps_ids.push(CorpsId(*raw as u32));
            }
        }
        self.core
            .enqueue_control(RuntimeControl::SelectCorps { corps_ids })
    }

    /// Dispatches a direct or Shift-queued A* movement order for a Corps (`T-13`).
    #[func]
    fn order_move_corps(&self, corps_id: i32, target_loc: i32, append_queue: bool) -> bool {
        if corps_id < 0 || target_loc < 0 {
            return false;
        }
        self.core
            .enqueue(RuntimeMessage::Sim(SimCommand::MoveCorps {
                corps_id: CorpsId(corps_id as u32),
                target: LocationId(target_loc as u32),
                append_queue,
            }))
    }

    /// Halts an Operational Corps immediately (`T-13`).
    #[func]
    fn halt_corps(&self, corps_id: i32) -> bool {
        if corps_id < 0 {
            return false;
        }
        self.core
            .enqueue(RuntimeMessage::Sim(SimCommand::HaltCorps {
                corps_id: CorpsId(corps_id as u32),
            }))
    }

    /// Dispatches a Jomini-style F1 debug console line directly to `kuro-runtime`.
    #[func]
    fn exec_debug_command(&self, line: GString) -> GString {
        GString::from(&self.core.exec_debug_command(&line.to_string()))
    }

    #[func]
    fn shutdown_sim(&mut self) {
        self.core.shutdown();
    }
}
