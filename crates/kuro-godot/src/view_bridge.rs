//! Thin Godot `VarDictionary` serializers for map info, top bar, inspector, labels, and tech tree.

use godot::prelude::*;
use kuro_runtime::MapRuntimeInfo;
use kuro_types::{
    FrameSnapshot, MapLabelView, NationCountryView, NationDiplomacyView, NationTechView,
    SavePreviewView, ScenarioBlocView,
};

pub(crate) fn map_info_to_dict(info: &MapRuntimeInfo) -> VarDictionary {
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

pub(crate) fn top_bar_to_dict(snap: &FrameSnapshot) -> VarDictionary {
    vdict! {
        "snapshot_version" => snap.snapshot_version as i64,
        "location_count" => i64::from(snap.location_count),
        "date" => snap.date_text.as_str(),
        "tick_count" => snap.tick_count as i64,
        "paused" => snap.paused,
        "speed" => i64::from(snap.speed.as_u8()),
        "observe_mode" => snap.observe_mode,
        "player_nation" => i64::from(snap.player_nation.0),
        "player_bloc_key" => snap.player_bloc_key.as_str(),
        "last_save_notice" => snap.last_save_notice.as_str(),
        "map_mode" => i64::from(snap.map_mode as u8),
        "last_tick_us" => snap.last_tick_us as i64,
        "checksum" => snap.checksum_short.as_str(),
        "lut_version" => snap.lut_version as i64,
        "labels_version" => snap.labels_version as i64,
        "corps_version" => snap.corps_version as i64,
        "battles_version" => snap.battles_version as i64,
        "production_version" => snap.production_version as i64,
        "tech_version" => snap.tech_version as i64,
        "country_version" => snap.country_version as i64,
        "diplomacy_version" => snap.diplomacy_version as i64,
        "events_version" => snap.events_version as i64,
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

pub(crate) fn selected_location_to_dict(snap: &FrameSnapshot) -> VarDictionary {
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

pub(crate) fn map_labels_to_array(labels: &[MapLabelView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for lbl in labels {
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

pub(crate) fn tech_to_dict(tech: &NationTechView) -> VarDictionary {
    let mut nodes: Array<VarDictionary> = Array::new();
    for n in &tech.nodes {
        nodes.push(&vdict! {
            "id" => i64::from(n.id),
            "key" => n.key.as_str(),
            "effect_key" => n.effect_key.as_str(),
            "branch" => i64::from(n.branch),
            "tier" => i64::from(n.tier),
            "repeatable" => n.repeatable,
            "state" => i64::from(n.state as u8),
            "progress_bp" => i64::from(n.progress_bp),
            "cost_days" => i64::from(n.cost_days),
            "days_remaining" => i64::from(n.days_remaining),
            "completed_level" => i64::from(n.completed_level),
        });
    }
    vdict! {
        "active_tech_id" => tech.active_tech_id.map_or(-1i64, i64::from),
        "research_speed_bp" => i64::from(tech.research_speed_bp),
        "frontier_level" => i64::from(tech.frontier_level),
        "nodes" => &nodes,
    }
}

pub(crate) fn country_to_dict(c: &NationCountryView) -> VarDictionary {
    let mut queue: Array<VarDictionary> = Array::new();
    for item in &c.queue {
        queue.push(&vdict! {
            "state_id" => i64::from(item.state_id.0),
            "state_key" => item.state_key.as_str(),
            "building" => i64::from(item.building as u8),
            "progress_bp" => i64::from(item.progress_bp),
            "days_remaining" => i64::from(item.days_remaining),
        });
    }
    let mut states: Array<VarDictionary> = Array::new();
    for s in &c.states {
        states.push(&vdict! {
            "state_id" => i64::from(s.state_id.0),
            "state_key" => s.state_key.as_str(),
            "capital_loc" => i64::from(s.capital_loc.0),
            "population" => s.population,
            "control_bp" => i64::from(s.control_bp),
            "civ_factories" => i64::from(s.civ_factories),
            "mil_factories" => i64::from(s.mil_factories),
            "infra_level" => i64::from(s.infra_level),
            "capital_fort_level" => i64::from(s.capital_fort_level),
            "monthly_tax" => s.monthly_tax,
            "monthly_material" => s.monthly_material,
        });
    }
    vdict! {
        "nation_id" => i64::from(c.nation_id.0),
        "bloc_key" => c.bloc_key.as_str(),
        "trait_key" => c.trait_key.as_str(),
        "tax_law" => i64::from(c.tax_law),
        "conscription_law" => i64::from(c.conscription_law),
        "economy_law" => i64::from(c.economy_law),
        "construction_speed_bp" => i64::from(c.construction_speed_bp),
        "monthly_money_net" => c.monthly_money_net,
        "monthly_material_net" => c.monthly_material_net,
        "monthly_manpower_net" => c.monthly_manpower_net,
        "queue" => &queue,
        "states" => &states,
    }
}

pub(crate) fn diplomacy_to_dict(d: &NationDiplomacyView) -> VarDictionary {
    let mut blocs: Array<VarDictionary> = Array::new();
    for b in &d.blocs {
        let mut occupied: Array<VarDictionary> = Array::new();
        for o in &b.occupied_states {
            occupied.push(&vdict! {
                "state_id" => i64::from(o.state_id.0),
                "state_key" => o.state_key.as_str(),
                "warscore_cost_bp" => i64::from(o.warscore_cost_bp),
            });
        }
        blocs.push(&vdict! {
            "nation_id" => i64::from(b.nation_id.0),
            "bloc_key" => b.bloc_key.as_str(),
            "trait_key" => b.trait_key.as_str(),
            "relations" => i64::from(b.relations),
            "at_war" => b.at_war,
            "allied" => b.allied,
            "warscore_bp" => i64::from(b.warscore_bp),
            "enemy_capitals_held" => i64::from(b.enemy_capitals_held),
            "enemy_capitals_total" => i64::from(b.enemy_capitals_total),
            "can_capitulate" => b.can_capitulate,
            "occupied_states" => &occupied,
        });
    }
    let mut prices: Array<VarDictionary> = Array::new();
    for p in &d.market_prices {
        prices.push(&vdict! {
            "commodity" => p.commodity.as_key(),
            "unit_amount" => p.unit_amount,
            "buy_cost_money" => p.buy_cost_money,
            "sell_gain_money" => p.sell_gain_money,
        });
    }
    vdict! {
        "nation_id" => i64::from(d.nation_id.0),
        "market_discount_bp" => i64::from(d.market_discount_bp),
        "blocs" => &blocs,
        "market_prices" => &prices,
    }
}

pub(crate) fn saves_to_array(saves: &[SavePreviewView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for s in saves {
        out.push(&vdict! {
            "slot_name" => s.slot_name.as_str(),
            "player_nation" => i64::from(s.player_nation),
            "player_bloc_key" => s.player_bloc_key.as_str(),
            "sim_date" => s.sim_date.as_str(),
            "tick_count" => s.tick_count as i64,
            "checksum_short" => s.checksum_short.as_str(),
            "saved_unix_secs" => s.saved_unix_secs as i64,
            "file_size_bytes" => s.file_size_bytes as i64,
        });
    }
    out
}

pub(crate) fn scenario_blocs_to_array(blocs: &[ScenarioBlocView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for b in blocs {
        out.push(&vdict! {
            "nation_id" => i64::from(b.nation_id),
            "key" => b.key.as_str(),
            "trait_key" => b.trait_key.as_str(),
            "capital_loc" => i64::from(b.capital_loc),
            "capital_key" => b.capital_key.as_str(),
            "color_r" => i64::from(b.color_rgb[0]),
            "color_g" => i64::from(b.color_rgb[1]),
            "color_b" => i64::from(b.color_rgb[2]),
            "state_count" => i64::from(b.state_count),
            "location_count" => i64::from(b.location_count),
            "population" => b.population,
            "mil_factories" => i64::from(b.mil_factories),
            "starting_money" => b.starting_money,
            "lon" => f64::from(b.lon_x100) / 100.0,
            "lat" => f64::from(b.lat_x100) / 100.0,
        });
    }
    out
}
