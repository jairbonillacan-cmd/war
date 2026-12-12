#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Thin GDExtension adapter (`KuroBridge`) connecting `kuro-runtime` to Godot 4.7 (`gdext`).
//!
//! Architectural invariant (ADR-001, ADR-009, ADR-013):
//! - Depends ONLY on `kuro-types` and `kuro-runtime` (FORBIDDEN from importing `kuro-core` or `kuro-ai`).
//! - Zero simulation logic, zero debug command parsing, and single-snapshot latching per frame.

mod bridge_core;
mod warfare_bridge;

use bridge_core::BridgeCore;
use godot::classes::{INode, Node};
use godot::prelude::*;
use kuro_types::{
    BrigadeKind, CorpsId, FrontlineOrder, LocationId, NationId, RuntimeControl, RuntimeMessage,
    SimCommand,
};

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
            "battles_version" => snap.battles_version as i64,
            "production_version" => snap.production_version as i64,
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
        warfare_bridge::corps_to_array(&self.core.snapshot().corps)
    }

    /// Returns active land battles from the latched snapshot (`T-14`).
    #[func]
    fn get_battles_array(&self) -> Array<VarDictionary> {
        warfare_bridge::battles_to_array(&self.core.snapshot().battles)
    }

    /// Returns non-blocking Tier-3 tactical alert pills from the latched snapshot (`T-14`).
    #[func]
    fn get_alerts_array(&self) -> Array<VarDictionary> {
        warfare_bridge::alerts_to_array(&self.core.snapshot().alerts)
    }

    /// Returns single-source Hover Combat Forecast when selected Corps hover an adjacent hostile tile.
    #[func]
    fn get_combat_forecast_dict(&self) -> VarDictionary {
        warfare_bridge::forecast_to_dict(self.core.snapshot().combat_forecast.as_ref())
    }

    /// Returns contested war border segments for friendly/hostile frontline ribbon rendering (`T-15`).
    #[func]
    fn get_frontline_segments_array(&self) -> Array<VarDictionary> {
        warfare_bridge::frontlines_to_array(&self.core.snapshot().frontline_segments)
    }

    /// Returns rail corridor segments for Map Mode 3 (Supply) overlay rendering (`T-15`).
    #[func]
    fn get_rail_segments_array(&self) -> Array<VarDictionary> {
        warfare_bridge::rails_to_array(&self.core.snapshot().rail_segments)
    }

    /// Returns supply hub markers for Map Mode 3 (Supply) overlay rendering (`T-15`).
    #[func]
    fn get_supply_hubs_array(&self) -> Array<VarDictionary> {
        warfare_bridge::supply_hubs_to_array(&self.core.snapshot().supply_hubs)
    }

    /// Sets Assisted Frontline posture (`0=Manual, 1=Defend, 2=Attack`) on an Operational Corps (`T-15`).
    #[func]
    fn set_frontline_order(&self, corps_id: i32, order: i32) -> bool {
        if corps_id < 0 {
            return false;
        }
        self.core
            .enqueue(RuntimeMessage::Sim(SimCommand::SetFrontlineOrder {
                corps_id: CorpsId(corps_id as u32),
                order: FrontlineOrder::from_u8(order.clamp(0, 2) as u8),
            }))
    }

    /// Returns player's 3-Axis Weapon Designer models, Production Lines, and flat stockpile (`T-16`).
    #[func]
    fn get_player_production_dict(&self) -> VarDictionary {
        warfare_bridge::production_to_dict(&self.core.snapshot().player_production)
    }

    /// Saves a custom national weapon model (`family: 0..2`, `0..5` per axis, `<= 6 DP`) (`T-16`).
    #[func]
    fn design_weapon_model(
        &self,
        family: i32,
        name: GString,
        attack_pts: i32,
        defense_pts: i32,
        mass_prod_pts: i32,
    ) -> bool {
        self.core
            .enqueue(RuntimeMessage::Sim(SimCommand::DesignWeaponModel {
                nation: NationId(0),
                family: BrigadeKind::from_u8(family.clamp(0, 2) as u8),
                name: name.to_string(),
                attack_pts: attack_pts.clamp(0, 5) as u8,
                defense_pts: defense_pts.clamp(0, 5) as u8,
                mass_prod_pts: mass_prod_pts.clamp(0, 5) as u8,
            }))
    }

    /// Assigns military factories to a land weapon production line (`T-16`).
    #[func]
    fn set_production_factories(&self, family: i32, factories: i32) -> bool {
        self.core
            .enqueue(RuntimeMessage::Sim(SimCommand::SetProductionFactories {
                nation: NationId(0),
                family: BrigadeKind::from_u8(family.clamp(0, 2) as u8),
                factories: factories.clamp(0, 500) as u16,
            }))
    }

    /// Declares war between two nations (`T-14` / `T-19`).
    #[func]
    fn declare_war(&self, attacker: i32, defender: i32) -> bool {
        if attacker < 0 || defender < 0 {
            return false;
        }
        self.core
            .enqueue(RuntimeMessage::Sim(SimCommand::DeclareWar {
                attacker: NationId(attacker as u16),
                defender: NationId(defender as u16),
            }))
    }

    /// Sets fortification level `0..=3` on a playable location (`T-14` / `T-18`).
    #[func]
    fn set_fort_level(&self, location: i32, level: i32) -> bool {
        if location < 0 {
            return false;
        }
        self.core
            .enqueue(RuntimeMessage::Sim(SimCommand::SetFortLevel {
                location: LocationId(location as u32),
                level: level.clamp(0, 3) as u8,
            }))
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
