//! Single-source pure combat modifier evaluation & presentation view builders (`T-14`, ADR-005).
//!
//! Both Hover Combat Forecast and Active Battle resolution call `evaluate_combat_modifiers()`
//! directly so players see the exact math with zero discrepancy.

use crate::combat::{is_at_war, ActiveCombatTable};
use crate::corps::CorpsTable;
use crate::lut::faction_key;
use crate::map_views::mexico_uv_bp_to_lon_lat_x100;
use crate::tables::MAX_BP;
use crate::weapons::DEFAULT_BRIGADE_STATS;
use kuro_data::DataCatalog;
use kuro_map::{MapStaticData, MexicoInsetBounds};
use kuro_types::{
    ActiveBattleView, CombatForecastView, CombatModifierEntry, CorpsId, ForecastVerdict,
    LocationId, NationId, TacticalAlertView, TerrainId,
};

/// Per-level fortification defensive bonus (`1_500 bp = 15%` per fort level, max 3 -> `45%`).
const FORT_DEFENSE_PER_LEVEL_BP: i32 = 1_500;
/// Flanking attack bonus per extra distinct attack axis (`1_500 bp = +15%`, capped at `+30%`).
const FLANKING_BONUS_PER_AXIS_BP: i32 = 1_500;

/// Single-source combat calculation result shared by Hover Forecast and Active Battle resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CombatEvaluation {
    pub attacker_power: i32,
    pub defender_power: i32,
    pub ratio_bp: u32,
    pub verdict: ForecastVerdict,
    pub top_modifiers: Vec<CombatModifierEntry>,
}

/// Returns terrain defense bonus in bp from `DataCatalog` (`0` if plains/default).
pub fn terrain_defense_bp_for(map: &MapStaticData, catalog: &DataCatalog, loc: LocationId) -> i32 {
    let tid = map
        .loc_terrain
        .get(loc.0 as usize)
        .copied()
        .unwrap_or(TerrainId(0));
    catalog
        .terrains
        .iter()
        .find(|t| t.id == tid)
        .map_or(0, |t| t.defense_bonus_bp)
}

/// Pure single-source combat evaluation using default Gen I brigade stats (`ADR-005`).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_combat_modifiers(
    attacker_slots: &[usize],
    defender_slots: &[usize],
    corps: &CorpsTable,
    terrain_defense_bp: i32,
    fort_level: u8,
    attacker_supply_bp: u16,
    defender_supply_bp: u16,
    flanking_axes: usize,
) -> CombatEvaluation {
    evaluate_combat_modifiers_with_stats(
        attacker_slots,
        defender_slots,
        corps,
        DEFAULT_BRIGADE_STATS,
        DEFAULT_BRIGADE_STATS,
        terrain_defense_bp,
        fort_level,
        attacker_supply_bp,
        defender_supply_bp,
        flanking_axes,
    )
}

/// Pure single-source combat evaluation incorporating each nation's custom designed weapon stats (`T-16`).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_combat_modifiers_with_stats(
    attacker_slots: &[usize],
    defender_slots: &[usize],
    corps: &CorpsTable,
    atk_stats: [[i32; 2]; 3],
    def_stats: [[i32; 2]; 3],
    terrain_defense_bp: i32,
    fort_level: u8,
    attacker_supply_bp: u16,
    defender_supply_bp: u16,
    flanking_axes: usize,
) -> CombatEvaluation {
    let mut raw_atk: i64 = 0;
    for &slot in attacker_slots {
        let b = corps.brigades[slot];
        let base = i64::from(b[0]) * i64::from(atk_stats[0][0])
            + i64::from(b[1]) * i64::from(atk_stats[1][0])
            + i64::from(b[2]) * i64::from(atk_stats[2][0]);
        let eff = (i64::from(corps.strength_bp[slot])
            * (5_000 + i64::from(corps.org_bp[slot]) / 2))
            / 10_000_000;
        raw_atk = raw_atk.saturating_add((base * eff.max(1)) / 10);
    }
    raw_atk = raw_atk.max(1);

    let mut raw_def: i64 = 0;
    let mut max_entrench_bp: i32 = 0;
    for &slot in defender_slots {
        let b = corps.brigades[slot];
        let base = i64::from(b[0]) * i64::from(def_stats[0][1])
            + i64::from(b[1]) * i64::from(def_stats[1][1])
            + i64::from(b[2]) * i64::from(def_stats[2][1]);
        let eff = (i64::from(corps.strength_bp[slot])
            * (5_000 + i64::from(corps.org_bp[slot]) / 2))
            / 10_000_000;
        raw_def = raw_def.saturating_add((base * eff.max(1)) / 10);
        max_entrench_bp = max_entrench_bp.max(i32::from(corps.entrench_bp[slot]));
    }
    if defender_slots.is_empty() {
        raw_def = 12;
    } else {
        raw_def = raw_def.max(1);
    }

    let mut mods: Vec<CombatModifierEntry> = Vec::with_capacity(6);
    let mut atk_mult_bp: i64 = 10_000;
    let mut def_mult_bp: i64 = 10_000;

    if terrain_defense_bp > 0 {
        def_mult_bp = def_mult_bp.saturating_add(i64::from(terrain_defense_bp));
        mods.push(CombatModifierEntry {
            label_key: "ui_mod_terrain".to_string(),
            value_bp: -terrain_defense_bp,
        });
    }
    let fort_bp = i32::from(fort_level) * FORT_DEFENSE_PER_LEVEL_BP;
    if fort_bp > 0 {
        def_mult_bp = def_mult_bp.saturating_add(i64::from(fort_bp));
        mods.push(CombatModifierEntry {
            label_key: "ui_mod_fort".to_string(),
            value_bp: -fort_bp,
        });
    }
    if max_entrench_bp > 0 {
        def_mult_bp = def_mult_bp.saturating_add(i64::from(max_entrench_bp));
        mods.push(CombatModifierEntry {
            label_key: "ui_mod_entrench".to_string(),
            value_bp: -max_entrench_bp,
        });
    }
    if flanking_axes >= 2 {
        let bonus =
            ((flanking_axes.saturating_sub(1) as i32) * FLANKING_BONUS_PER_AXIS_BP).min(3_000);
        atk_mult_bp = atk_mult_bp.saturating_add(i64::from(bonus));
        mods.push(CombatModifierEntry {
            label_key: "ui_mod_flanking".to_string(),
            value_bp: bonus,
        });
    }
    if attacker_supply_bp < 5_000 {
        let pen = -((5_000 - i32::from(attacker_supply_bp)) * 3_000 / 5_000);
        atk_mult_bp = (atk_mult_bp + i64::from(pen)).max(4_000);
        if pen != 0 {
            mods.push(CombatModifierEntry {
                label_key: "ui_mod_low_supply".to_string(),
                value_bp: pen,
            });
        }
    }
    if !defender_slots.is_empty() && defender_supply_bp < 5_000 {
        let bonus = (5_000 - i32::from(defender_supply_bp)) * 3_000 / 5_000;
        def_mult_bp = (def_mult_bp - i64::from(bonus)).max(4_000);
        if bonus != 0 {
            mods.push(CombatModifierEntry {
                label_key: "ui_mod_enemy_supply".to_string(),
                value_bp: bonus,
            });
        }
    }

    let eff_atk = ((raw_atk * atk_mult_bp) / 10_000).max(1);
    let eff_def = ((raw_def * def_mult_bp) / 10_000).max(1);
    let ratio_bp = ((eff_atk * 10_000) / eff_def).clamp(100, 99_900) as u32;

    mods.sort_by(|a, b| {
        b.value_bp
            .abs()
            .cmp(&a.value_bp.abs())
            .then_with(|| a.label_key.cmp(&b.label_key))
    });
    mods.truncate(3);

    CombatEvaluation {
        attacker_power: eff_atk.min(i64::from(i32::MAX)) as i32,
        defender_power: eff_def.min(i64::from(i32::MAX)) as i32,
        ratio_bp,
        verdict: ForecastVerdict::from_ratio_bp(ratio_bp),
        top_modifiers: mods,
    }
}

/// Builds Hover Combat Forecast payload when player Corps are selected and hover a hostile neighbor.
#[allow(clippy::too_many_arguments)]
pub fn build_combat_forecast(
    corps: &CorpsTable,
    wars: &[(NationId, NationId)],
    loc_controller: &[NationId],
    loc_supply_bp: &[u16],
    loc_fort_level: &[u8],
    loc_impassable: &[bool],
    selected_corps: &[CorpsId],
    hovered_loc: Option<LocationId>,
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> Option<CombatForecastView> {
    let target = hovered_loc?;
    let tidx = target.0 as usize;
    if selected_corps.is_empty() || tidx >= loc_controller.len() || loc_impassable[tidx] {
        return None;
    }
    let atk_slots: Vec<usize> = selected_corps
        .iter()
        .filter_map(|&cid| corps.index_of(cid))
        .collect();
    let first_slot = *atk_slots.first()?;
    let atk_nation = corps.owner[first_slot];
    let def_nation = loc_controller[tidx];
    if !is_at_war(wars, atk_nation, def_nation) {
        return None;
    }
    let adjacent = atk_slots.iter().any(|&s| {
        let orig = corps.location[s];
        map.graph
            .neighbor_range(orig)
            .any(|e| map.graph.neighbors[e] == target)
    });
    if !adjacent {
        return None;
    }

    let def_slots: Vec<usize> = (0..corps.len())
        .filter(|&d| corps.location[d] == target && is_at_war(wars, atk_nation, corps.owner[d]))
        .collect();
    let mut origins: Vec<LocationId> = atk_slots.iter().map(|&s| corps.location[s]).collect();
    origins.sort_unstable();
    origins.dedup();
    let atk_sup = atk_slots
        .iter()
        .map(|&s| loc_supply_bp[corps.location[s].0 as usize])
        .min()
        .unwrap_or(MAX_BP);

    let eval = evaluate_combat_modifiers(
        &atk_slots,
        &def_slots,
        corps,
        terrain_defense_bp_for(map, catalog, target),
        loc_fort_level[tidx],
        atk_sup,
        loc_supply_bp[tidx],
        origins.len(),
    );

    let atk_loc = corps.location[first_slot];
    Some(CombatForecastView {
        attacker_corps_id: corps.id[first_slot],
        attacker_ordinal: corps.ordinal[first_slot],
        attacker_owner_key: faction_key(catalog, atk_nation),
        attacker_loc_key: map
            .loc_keys
            .get(atk_loc.0 as usize)
            .cloned()
            .unwrap_or_default(),
        target_loc: target,
        target_loc_key: map.loc_keys.get(tidx).cloned().unwrap_or_default(),
        defender_owner_key: faction_key(catalog, def_nation),
        verdict: eval.verdict,
        ratio_bp: eval.ratio_bp,
        attacker_power: eval.attacker_power,
        defender_power: eval.defender_power,
        attacker_supply_bp: atk_sup,
        top_modifiers: eval.top_modifiers,
    })
}

/// Builds immutable `ActiveBattleView` and `TacticalAlertView` vectors for `FrameSnapshot`.
pub fn build_battle_and_alert_views(
    combat: &ActiveCombatTable,
    corps: &CorpsTable,
    loc_supply_bp: &[u16],
    loc_fort_level: &[u8],
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> (Vec<ActiveBattleView>, Vec<TacticalAlertView>) {
    let inset = map
        .world_overlay
        .as_ref()
        .map_or_else(MexicoInsetBounds::default, |ov| ov.mexico_inset);
    let loc_geo = |loc: LocationId| -> (i32, i32) {
        let idx = loc.0 as usize;
        mexico_uv_bp_to_lon_lat_x100(
            map.loc_centroid_u_bp.get(idx).copied().unwrap_or(5_000),
            map.loc_centroid_v_bp.get(idx).copied().unwrap_or(5_000),
            inset,
        )
    };

    let mut battles = Vec::with_capacity(combat.battles.len());
    for b in &combat.battles {
        let atk_slots: Vec<usize> = b
            .attacker_corps
            .iter()
            .filter_map(|&c| corps.index_of(c))
            .collect();
        let def_slots: Vec<usize> = b
            .defender_corps
            .iter()
            .filter_map(|&c| corps.index_of(c))
            .collect();
        let mut origins: Vec<LocationId> = atk_slots.iter().map(|&s| corps.location[s]).collect();
        origins.sort_unstable();
        origins.dedup();
        let atk_sup = atk_slots
            .iter()
            .map(|&s| loc_supply_bp[corps.location[s].0 as usize])
            .min()
            .unwrap_or(MAX_BP);
        let eval = evaluate_combat_modifiers(
            &atk_slots,
            &def_slots,
            corps,
            terrain_defense_bp_for(map, catalog, b.location),
            loc_fort_level[b.location.0 as usize],
            atk_sup,
            loc_supply_bp[b.location.0 as usize],
            origins.len(),
        );
        let avg_org = |slots: &[usize]| -> u16 {
            if slots.is_empty() {
                0
            } else {
                (slots
                    .iter()
                    .map(|&s| u32::from(corps.org_bp[s]))
                    .sum::<u32>()
                    / slots.len() as u32) as u16
            }
        };
        let (lon_x100, lat_x100) = loc_geo(b.location);
        battles.push(ActiveBattleView {
            battle_id: b.battle_id,
            location: b.location,
            location_key: map
                .loc_keys
                .get(b.location.0 as usize)
                .cloned()
                .unwrap_or_default(),
            attacker: b.attacker,
            defender: b.defender,
            attacker_key: faction_key(catalog, b.attacker),
            defender_key: faction_key(catalog, b.defender),
            attacker_corps_count: atk_slots.len() as u16,
            defender_corps_count: def_slots.len() as u16,
            progress_bp: b.progress_bp,
            verdict: eval.verdict,
            ratio_bp: eval.ratio_bp,
            attacker_org_bp: avg_org(&atk_slots),
            defender_org_bp: avg_org(&def_slots),
            top_modifiers: eval.top_modifiers,
            lon_x100,
            lat_x100,
            days_elapsed: b.days_elapsed,
        });
    }

    let mut alerts = Vec::with_capacity(combat.alerts.len());
    for a in &combat.alerts {
        let (lon_x100, lat_x100) = loc_geo(a.location);
        alerts.push(TacticalAlertView {
            id: a.id,
            kind: a.kind,
            priority: a.priority,
            title_key: a.title_key.clone(),
            arg_key: a.arg_key.clone(),
            location: a.location,
            lon_x100,
            lat_x100,
            days_remaining: a.days_remaining,
            count: a.count,
        });
    }
    (battles, alerts)
}
