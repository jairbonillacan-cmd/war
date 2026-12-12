#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Thin GDExtension adapter (`KuroBridge`) connecting `kuro-runtime` to Godot 4.7 (`gdext`).
//!
//! Architectural invariant (ADR-001, ADR-009, ADR-013):
//! - Depends ONLY on `kuro-types` and `kuro-runtime` (FORBIDDEN from importing `kuro-core` or `kuro-ai`).
//! - Zero simulation logic, zero debug command parsing, and single-snapshot latching per frame.

mod bridge_core;
mod cmd_bridge;
mod events_bridge;
mod view_bridge;
mod warfare_bridge;

use bridge_core::BridgeCore;
use godot::classes::{INode, Node};
use godot::prelude::*;
use kuro_types::{
    CorpsId, FrontlineOrder, LocationId, NationId, RuntimeControl, RuntimeMessage, SimCommand,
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
    #[func]
    fn poll_snapshot_version(&mut self) -> i64 {
        self.core.poll_snapshot_version()
    }

    #[func]
    fn get_map_info_dict(&self) -> VarDictionary {
        view_bridge::map_info_to_dict(&self.core.map_runtime_info())
    }

    #[func]
    fn get_top_bar_dict(&self) -> VarDictionary {
        view_bridge::top_bar_to_dict(self.core.snapshot())
    }

    #[func]
    fn get_selected_location_dict(&self) -> VarDictionary {
        view_bridge::selected_location_to_dict(self.core.snapshot())
    }

    #[func]
    fn get_map_labels_array(&self) -> Array<VarDictionary> {
        view_bridge::map_labels_to_array(&self.core.snapshot().map_labels)
    }

    #[func]
    fn get_localization_dict(&self, lang: GString) -> VarDictionary {
        let entries = self.core.localization_map(&lang.to_string());
        let mut dict = VarDictionary::new();
        for (k, v) in entries {
            dict.set(k.as_str(), v.as_str());
        }
        dict
    }

    #[func]
    fn get_map_lut_bytes(&self) -> PackedByteArray {
        PackedByteArray::from(self.core.snapshot().map_lut.as_slice())
    }

    #[func]
    fn get_console_lines(&self) -> PackedStringArray {
        let mut arr = PackedStringArray::new();
        for line in self.core.snapshot().console_lines.iter() {
            arr.push(line);
        }
        arr
    }

    #[func]
    fn pick_location_at_uv(&self, u: f32, v: f32) -> i32 {
        self.core.pick_location_at_uv(u, v)
    }

    #[func]
    fn pick_location_at_lon_lat(&self, lon_deg: f64, lat_deg: f64) -> i64 {
        self.core.pick_location_at_lon_lat(lon_deg, lat_deg)
    }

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
        self.core.enqueue_control(RuntimeControl::SetSpeed {
            speed: speed.clamp(0, 5) as u8,
        })
    }

    #[func]
    fn set_map_mode(&self, mode: i32) -> bool {
        self.core.enqueue_control(RuntimeControl::SetMapMode {
            mode: mode.clamp(0, 2) as u8,
        })
    }

    #[func]
    fn set_hover_location(&self, loc_id: i32) -> bool {
        let location = (loc_id >= 0).then_some(LocationId(loc_id as u32));
        self.core
            .enqueue_control(RuntimeControl::SetHoverLocation { location })
    }

    #[func]
    fn select_location(&self, loc_id: i32) -> bool {
        self.core.select_location(loc_id)
    }

    #[func]
    fn get_corps_array(&self) -> Array<VarDictionary> {
        warfare_bridge::corps_to_array(&self.core.snapshot().corps)
    }

    #[func]
    fn get_battles_array(&self) -> Array<VarDictionary> {
        warfare_bridge::battles_to_array(&self.core.snapshot().battles)
    }

    #[func]
    fn get_alerts_array(&self) -> Array<VarDictionary> {
        warfare_bridge::alerts_to_array(&self.core.snapshot().alerts)
    }

    #[func]
    fn get_combat_forecast_dict(&self) -> VarDictionary {
        warfare_bridge::forecast_to_dict(self.core.snapshot().combat_forecast.as_ref())
    }

    #[func]
    fn get_frontline_segments_array(&self) -> Array<VarDictionary> {
        warfare_bridge::frontlines_to_array(&self.core.snapshot().frontline_segments)
    }

    #[func]
    fn get_rail_segments_array(&self) -> Array<VarDictionary> {
        warfare_bridge::rails_to_array(&self.core.snapshot().rail_segments)
    }

    #[func]
    fn get_supply_hubs_array(&self) -> Array<VarDictionary> {
        warfare_bridge::supply_hubs_to_array(&self.core.snapshot().supply_hubs)
    }

    #[func]
    fn get_player_production_dict(&self) -> VarDictionary {
        warfare_bridge::production_to_dict(&self.core.snapshot().player_production)
    }

    #[func]
    fn get_player_tech_dict(&self) -> VarDictionary {
        view_bridge::tech_to_dict(&self.core.snapshot().player_tech)
    }

    #[func]
    fn get_player_country_dict(&self) -> VarDictionary {
        view_bridge::country_to_dict(&self.core.snapshot().player_country)
    }

    #[func]
    fn get_player_diplomacy_dict(&self) -> VarDictionary {
        view_bridge::diplomacy_to_dict(&self.core.snapshot().player_diplomacy)
    }

    #[func]
    fn get_player_events_dict(&self) -> VarDictionary {
        events_bridge::events_to_dict(&self.core.snapshot().player_events)
    }

    #[func]
    fn get_selected_corps_ids(&self) -> PackedInt32Array {
        let mut out = PackedInt32Array::new();
        for cid in self.core.snapshot().selected_corps.iter() {
            out.push(cid.0 as i32);
        }
        out
    }

    #[func]
    fn select_corps(&self, ids: PackedInt32Array) -> bool {
        let corps_ids = ids
            .as_slice()
            .iter()
            .filter(|&&raw| raw >= 0)
            .map(|&raw| CorpsId(raw as u32))
            .collect();
        self.core
            .enqueue_control(RuntimeControl::SelectCorps { corps_ids })
    }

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

    #[func]
    fn design_weapon_model(
        &self,
        family: i32,
        name: GString,
        attack_pts: i32,
        defense_pts: i32,
        mass_prod_pts: i32,
    ) -> bool {
        cmd_bridge::design_weapon(
            &self.core,
            family,
            name,
            attack_pts,
            defense_pts,
            mass_prod_pts,
        )
    }

    #[func]
    fn set_production_factories(&self, family: i32, factories: i32) -> bool {
        cmd_bridge::set_factories(&self.core, family, factories)
    }

    #[func]
    fn start_research(&self, tech_id: i32) -> bool {
        cmd_bridge::start_research(&self.core, tech_id)
    }

    #[func]
    fn recruit_corps(&self, location: i32, inf: i32, art: i32, arm: i32) -> bool {
        cmd_bridge::recruit_corps(&self.core, location, inf, art, arm)
    }

    #[func]
    fn set_law(&self, category: i32, tier: i32) -> bool {
        cmd_bridge::set_law(&self.core, category, tier)
    }

    #[func]
    fn queue_building(&self, state_id: i32, building: i32) -> bool {
        cmd_bridge::queue_building(&self.core, state_id, building)
    }

    #[func]
    fn improve_relations(&self, target: i32) -> bool {
        cmd_bridge::improve_relations(&self.core, target)
    }

    #[func]
    fn propose_alliance(&self, target: i32) -> bool {
        cmd_bridge::propose_alliance(&self.core, target)
    }

    #[func]
    fn break_alliance(&self, target: i32) -> bool {
        cmd_bridge::break_alliance(&self.core, target)
    }

    #[func]
    fn offer_peace(&self, defender: i32, annex_state_ids: PackedInt32Array) -> bool {
        cmd_bridge::offer_peace(&self.core, defender, annex_state_ids)
    }

    #[func]
    fn market_trade(&self, commodity_key: GString, is_buy: bool, batches: i32) -> bool {
        cmd_bridge::market_trade(&self.core, commodity_key, is_buy, batches)
    }

    #[func]
    fn choose_event_option(&self, event_idx: i32, option_index: i32) -> bool {
        cmd_bridge::choose_event_option(&self.core, event_idx, option_index)
    }

    #[func]
    fn dismiss_news(&self) -> bool {
        cmd_bridge::dismiss_news(&self.core)
    }

    #[func]
    fn start_new_campaign(&self, player_nation: i32, observe_mode: bool) -> bool {
        self.core.enqueue_control(RuntimeControl::NewCampaign {
            player_nation: NationId(player_nation.clamp(0, 7) as u16),
            observe_mode,
        })
    }

    #[func]
    fn save_game(&self, slot_name: GString) -> bool {
        self.core.enqueue_control(RuntimeControl::SaveGame {
            slot_name: slot_name.to_string(),
        })
    }

    #[func]
    fn load_game(&self, slot_name: GString) -> bool {
        self.core.enqueue_control(RuntimeControl::LoadGame {
            slot_name: slot_name.to_string(),
        })
    }

    #[func]
    fn list_saves_array(&self) -> Array<VarDictionary> {
        view_bridge::saves_to_array(&self.core.list_saves())
    }

    #[func]
    fn get_scenario_blocs_array(&self) -> Array<VarDictionary> {
        view_bridge::scenario_blocs_to_array(&self.core.scenario_blocs())
    }

    #[func]
    fn exec_debug_command(&self, line: GString) -> GString {
        GString::from(&self.core.exec_debug_command(&line.to_string()))
    }

    #[func]
    fn shutdown_sim(&mut self) {
        self.core.shutdown();
    }
}
