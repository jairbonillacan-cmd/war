//! Thin Godot `VarDictionary` serializers for Corps, Combat Forecast, Active Battles, and Alert Pills.

use godot::prelude::*;
use kuro_types::{
    ActiveBattleView, CombatForecastView, CombatModifierEntry, CorpsSnapshotView,
    FrontlineSegmentView, NationProductionView, RailSegmentView, SupplyHubView, TacticalAlertView,
};

fn modifiers_to_array(mods: &[CombatModifierEntry]) -> Array<VarDictionary> {
    let mut arr = Array::new();
    for m in mods {
        arr.push(&vdict! {
            "label_key" => m.label_key.as_str(),
            "value_bp" => i64::from(m.value_bp),
        });
    }
    arr
}

pub(crate) fn corps_to_array(corps: &[CorpsSnapshotView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for c in corps {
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

pub(crate) fn battles_to_array(battles: &[ActiveBattleView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for b in battles {
        let mods = modifiers_to_array(&b.top_modifiers);
        out.push(&vdict! {
            "battle_id" => i64::from(b.battle_id),
            "location" => i64::from(b.location.0),
            "location_key" => b.location_key.as_str(),
            "attacker" => i64::from(b.attacker.0),
            "defender" => i64::from(b.defender.0),
            "attacker_key" => b.attacker_key.as_str(),
            "defender_key" => b.defender_key.as_str(),
            "attacker_corps_count" => i64::from(b.attacker_corps_count),
            "defender_corps_count" => i64::from(b.defender_corps_count),
            "progress_bp" => i64::from(b.progress_bp),
            "verdict" => i64::from(b.verdict as u8),
            "ratio_bp" => i64::from(b.ratio_bp),
            "attacker_org_bp" => i64::from(b.attacker_org_bp),
            "defender_org_bp" => i64::from(b.defender_org_bp),
            "top_modifiers" => &mods,
            "lon" => f64::from(b.lon_x100) / 100.0,
            "lat" => f64::from(b.lat_x100) / 100.0,
            "days_elapsed" => i64::from(b.days_elapsed),
        });
    }
    out
}

pub(crate) fn alerts_to_array(alerts: &[TacticalAlertView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for a in alerts {
        out.push(&vdict! {
            "id" => i64::from(a.id),
            "kind" => i64::from(a.kind as u8),
            "priority" => i64::from(a.priority as u8),
            "title_key" => a.title_key.as_str(),
            "arg_key" => a.arg_key.as_str(),
            "location" => i64::from(a.location.0),
            "lon" => f64::from(a.lon_x100) / 100.0,
            "lat" => f64::from(a.lat_x100) / 100.0,
            "days_remaining" => i64::from(a.days_remaining),
            "count" => i64::from(a.count),
        });
    }
    out
}

pub(crate) fn forecast_to_dict(fc: Option<&CombatForecastView>) -> VarDictionary {
    let Some(f) = fc else {
        return VarDictionary::new();
    };
    let mods = modifiers_to_array(&f.top_modifiers);
    vdict! {
        "attacker_corps_id" => i64::from(f.attacker_corps_id.0),
        "attacker_ordinal" => i64::from(f.attacker_ordinal),
        "attacker_owner_key" => f.attacker_owner_key.as_str(),
        "attacker_loc_key" => f.attacker_loc_key.as_str(),
        "target_loc" => i64::from(f.target_loc.0),
        "target_loc_key" => f.target_loc_key.as_str(),
        "defender_owner_key" => f.defender_owner_key.as_str(),
        "verdict" => i64::from(f.verdict as u8),
        "ratio_bp" => i64::from(f.ratio_bp),
        "attacker_power" => i64::from(f.attacker_power),
        "defender_power" => i64::from(f.defender_power),
        "attacker_supply_bp" => i64::from(f.attacker_supply_bp),
        "top_modifiers" => &mods,
    }
}

pub(crate) fn frontlines_to_array(segs: &[FrontlineSegmentView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for s in segs {
        out.push(&vdict! {
            "loc_a" => i64::from(s.loc_a.0),
            "loc_b" => i64::from(s.loc_b.0),
            "nation_a" => i64::from(s.nation_a.0),
            "nation_b" => i64::from(s.nation_b.0),
            "lon_a" => f64::from(s.lon_a_x100) / 100.0,
            "lat_a" => f64::from(s.lat_a_x100) / 100.0,
            "lon_b" => f64::from(s.lon_b_x100) / 100.0,
            "lat_b" => f64::from(s.lat_b_x100) / 100.0,
        });
    }
    out
}

pub(crate) fn rails_to_array(rails: &[RailSegmentView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for r in rails {
        out.push(&vdict! {
            "loc_a" => i64::from(r.loc_a.0),
            "loc_b" => i64::from(r.loc_b.0),
            "lon_a" => f64::from(r.lon_a_x100) / 100.0,
            "lat_a" => f64::from(r.lat_a_x100) / 100.0,
            "lon_b" => f64::from(r.lon_b_x100) / 100.0,
            "lat_b" => f64::from(r.lat_b_x100) / 100.0,
            "intact" => r.intact,
        });
    }
    out
}

pub(crate) fn supply_hubs_to_array(hubs: &[SupplyHubView]) -> Array<VarDictionary> {
    let mut out = Array::new();
    for h in hubs {
        out.push(&vdict! {
            "location" => i64::from(h.location.0),
            "owner" => i64::from(h.owner.0),
            "lon" => f64::from(h.lon_x100) / 100.0,
            "lat" => f64::from(h.lat_x100) / 100.0,
            "is_national_capital" => h.is_national_capital,
            "supply_bp" => i64::from(h.supply_bp),
        });
    }
    out
}

pub(crate) fn production_to_dict(prod: &NationProductionView) -> VarDictionary {
    let mut models: Array<VarDictionary> = Array::new();
    for m in &prod.models {
        models.push(&vdict! {
            "family" => i64::from(m.family as u8),
            "generation" => i64::from(m.generation),
            "name" => m.name.as_str(),
            "attack_pts" => i64::from(m.attack_pts),
            "defense_pts" => i64::from(m.defense_pts),
            "mass_prod_pts" => i64::from(m.mass_prod_pts),
            "max_dp" => i64::from(m.max_dp),
            "effective_attack" => i64::from(m.effective_attack),
            "effective_defense" => i64::from(m.effective_defense),
            "unit_cost_bp" => i64::from(m.unit_cost_bp),
        });
    }
    let mut lines: Array<VarDictionary> = Array::new();
    for l in &prod.lines {
        lines.push(&vdict! {
            "family" => i64::from(l.family as u8),
            "assigned_factories" => i64::from(l.assigned_factories),
            "efficiency_bp" => i64::from(l.efficiency_bp),
            "daily_output_x100" => i64::from(l.daily_output_x100),
            "stockpile_current" => i64::from(l.stockpile_current),
            "stockpile_prev" => i64::from(l.stockpile_prev),
            "stockpile_reserve" => i64::from(l.stockpile_reserve),
        });
    }
    vdict! {
        "total_mil_factories" => i64::from(prod.total_mil_factories),
        "assigned_mil_factories" => i64::from(prod.assigned_mil_factories),
        "free_mil_factories" => i64::from(prod.free_mil_factories),
        "mil_output_bp" => i64::from(prod.mil_output_bp),
        "models" => &models,
        "lines" => &lines,
    }
}
