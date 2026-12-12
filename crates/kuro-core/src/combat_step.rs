//! Daily active battle resolution, encirclement surrender (35% capture), and EU5 Auto-Capture step (`T-14`).

use crate::combat::{is_at_war, occupy_location, CombatView, ENCIRCLEMENT_CAPTURE_PCT};
use crate::combat_eval::{evaluate_combat_modifiers, terrain_defense_bp_for};
use crate::corps::CorpsTable;
use crate::tables::{ACTIVE_COMBAT, ACTIVE_OCCUPATION, MAX_BP};
use kuro_data::DataCatalog;
use kuro_map::{MapStaticData, BIT_IMPASSABLE};
use kuro_types::{AlertKind, AlertPriority, LocationId, NationId};

const EQUIPMENT_PER_BRIGADE: i32 = 100;

fn find_retreat_location(
    loc: LocationId,
    owner: NationId,
    loc_controller: &[NationId],
    loc_impassable: &[bool],
    map: &MapStaticData,
) -> Option<LocationId> {
    for edge_idx in map.graph.neighbor_range(loc) {
        if (map.graph.edge_flags[edge_idx] & BIT_IMPASSABLE) != 0 {
            continue;
        }
        let nb = map.graph.neighbors[edge_idx];
        let ni = nb.0 as usize;
        if ni < loc_controller.len() && !loc_impassable[ni] && loc_controller[ni] == owner {
            return Some(nb);
        }
    }
    None
}

pub(crate) fn destroy_corps_slot(corps: &mut CorpsTable, slot: usize) {
    let last = corps.len().saturating_sub(1);
    corps.id.swap_remove(slot);
    corps.owner.swap_remove(slot);
    corps.ordinal.swap_remove(slot);
    corps.location.swap_remove(slot);
    corps.brigades.swap_remove(slot);
    corps.org_bp.swap_remove(slot);
    corps.strength_bp.swap_remove(slot);
    corps.entrench_bp.swap_remove(slot);
    corps.frontline_order.swap_remove(slot);
    corps.path.swap_remove(slot);
    corps.move_progress_bp.swap_remove(slot);
    corps.in_combat.swap_remove(slot);
    corps.is_active.swap_remove(slot);

    corps.active_slots.retain(|&s| s != slot);
    if slot != last {
        for s in &mut corps.active_slots {
            if *s == last {
                *s = slot;
            }
        }
    }
}

/// Steps active battles, encirclement surrenders (35% capture), unopposed occupations, and EU5 10d Auto-Capture.
/// Returns `(battles_processed, lut_dirty, corps_dirty, battles_dirty)`.
pub fn step_combat_and_capture(
    view: &mut CombatView<'_>,
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> (usize, bool, bool, bool) {
    let mut lut_dirty = false;
    let mut corps_dirty = false;
    let mut battles_dirty = false;

    // 1. Flip any unopposed hostile location occupied by a friendly Corps after movement.
    if !view.wars.is_empty() {
        for slot in 0..view.corps.len() {
            if view.corps.in_combat[slot] {
                continue;
            }
            let owner = view.corps.owner[slot];
            let loc = view.corps.location[slot];
            let ctrl = view.loc_controller[loc.0 as usize];
            if is_at_war(view.wars, owner, ctrl) && occupy_location(view, loc, owner, map) {
                lut_dirty = true;
                battles_dirty = true;
            }
        }
    }

    // 2. Resolve active battles (`swap_remove` on conclusion).
    let processed = view.combat.battles.len();
    let mut bi = 0usize;
    while bi < view.combat.battles.len() {
        let loc = view.combat.battles[bi].location;
        let attacker = view.combat.battles[bi].attacker;
        let defender = view.combat.battles[bi].defender;
        let atk_slots: Vec<usize> = view.combat.battles[bi]
            .attacker_corps
            .iter()
            .filter_map(|&c| view.corps.index_of(c))
            .collect();
        let def_slots: Vec<usize> = view.combat.battles[bi]
            .defender_corps
            .iter()
            .filter_map(|&c| view.corps.index_of(c))
            .collect();

        if atk_slots.is_empty() || def_slots.is_empty() {
            for s in atk_slots.into_iter().chain(def_slots) {
                view.corps.in_combat[s] = false;
            }
            view.loc_active_flags[loc.0 as usize] &= !ACTIVE_COMBAT;
            view.combat.battles.swap_remove(bi);
            corps_dirty = true;
            battles_dirty = true;
            continue;
        }

        let mut origins: Vec<LocationId> =
            atk_slots.iter().map(|&s| view.corps.location[s]).collect();
        origins.sort_unstable();
        origins.dedup();
        let atk_sup = atk_slots
            .iter()
            .map(|&s| view.loc_supply_bp[view.corps.location[s].0 as usize])
            .min()
            .unwrap_or(MAX_BP);
        let eval = evaluate_combat_modifiers(
            &atk_slots,
            &def_slots,
            view.corps,
            terrain_defense_bp_for(map, catalog, loc),
            view.loc_fort_level[loc.0 as usize],
            atk_sup,
            view.loc_supply_bp[loc.0 as usize],
            origins.len(),
        );

        let def_org_dmg = ((eval.ratio_bp * 1_600) / 10_000).clamp(400, 3_600) as u16;
        let atk_org_dmg =
            ((10_000u32.saturating_mul(1_400)) / eval.ratio_bp.max(100)).clamp(350, 3_400) as u16;
        let def_str_dmg = (def_org_dmg / 5).max(80);
        let atk_str_dmg = (atk_org_dmg / 5).max(80);

        for &s in &def_slots {
            view.corps.org_bp[s] = view.corps.org_bp[s].saturating_sub(def_org_dmg);
            view.corps.strength_bp[s] = view.corps.strength_bp[s]
                .saturating_sub(def_str_dmg)
                .max(500);
        }
        for &s in &atk_slots {
            view.corps.org_bp[s] = view.corps.org_bp[s].saturating_sub(atk_org_dmg);
            view.corps.strength_bp[s] = view.corps.strength_bp[s]
                .saturating_sub(atk_str_dmg)
                .max(500);
        }

        view.combat.battles[bi].days_elapsed =
            view.combat.battles[bi].days_elapsed.saturating_add(1);
        let shift: i32 = if eval.ratio_bp >= 10_000 {
            ((eval.ratio_bp - 10_000) / 12).clamp(250, 1_500) as i32
        } else {
            -(((10_000 - eval.ratio_bp) / 12).clamp(250, 1_500) as i32)
        };
        view.combat.battles[bi].progress_bp =
            (i32::from(view.combat.battles[bi].progress_bp) + shift).clamp(0, 10_000) as u16;
        corps_dirty = true;
        battles_dirty = true;

        let defenders_broken = def_slots.iter().all(|&s| view.corps.org_bp[s] == 0);
        let attackers_broken = atk_slots.iter().all(|&s| view.corps.org_bp[s] == 0);

        if defenders_broken {
            let retreat =
                find_retreat_location(loc, defender, view.loc_controller, view.loc_impassable, map);
            let def_ids = view.combat.battles[bi].defender_corps.clone();
            let atk_ids = view.combat.battles[bi].attacker_corps.clone();
            let mut captured = 0u16;
            for dcid in def_ids {
                if let Some(ds) = view.corps.index_of(dcid) {
                    if let Some(ret_loc) = retreat {
                        view.corps.location[ds] = ret_loc;
                        view.corps.org_bp[ds] = 1_500;
                        view.corps.entrench_bp[ds] = 0;
                        view.corps.path[ds].clear();
                        view.corps.move_progress_bp[ds] = 0;
                        view.corps.in_combat[ds] = false;
                    } else {
                        let brigs = view.corps.brigades[ds];
                        if let Some(stock) = view.weapon_stockpile.get_mut(attacker.0 as usize) {
                            for f in 0..3 {
                                let cap = (i32::from(brigs[f])
                                    * EQUIPMENT_PER_BRIGADE
                                    * ENCIRCLEMENT_CAPTURE_PCT)
                                    / 100;
                                stock[f][0] = stock[f][0].saturating_add(cap);
                            }
                        }
                        destroy_corps_slot(view.corps, ds);
                        captured = captured.saturating_add(1);
                    }
                }
            }
            if captured > 0 {
                let loc_key = map
                    .loc_keys
                    .get(loc.0 as usize)
                    .cloned()
                    .unwrap_or_else(|| format!("loc_{}", loc.0));
                view.combat.push_alert(
                    AlertKind::PocketSurrendered,
                    AlertPriority::P2Normal,
                    "alert_pocket_surrendered",
                    loc_key,
                    loc,
                    0,
                    10,
                );
            }
            for acid in atk_ids {
                if let Some(aslot) = view.corps.index_of(acid) {
                    view.corps.in_combat[aslot] = false;
                    view.corps.location[aslot] = loc;
                    let _ = view.corps.path[aslot].pop();
                    view.corps.move_progress_bp[aslot] = 0;
                }
            }
            if occupy_location(view, loc, attacker, map) {
                lut_dirty = true;
            }
            view.loc_active_flags[loc.0 as usize] &= !ACTIVE_COMBAT;
            view.combat.battles.swap_remove(bi);
            continue;
        } else if attackers_broken {
            let atk_ids = view.combat.battles[bi].attacker_corps.clone();
            let def_ids = view.combat.battles[bi].defender_corps.clone();
            for acid in atk_ids {
                if let Some(aslot) = view.corps.index_of(acid) {
                    view.corps.in_combat[aslot] = false;
                    view.corps.org_bp[aslot] = 1_200;
                    view.corps.path[aslot].clear();
                    view.corps.move_progress_bp[aslot] = 0;
                }
            }
            for dcid in def_ids {
                if let Some(ds) = view.corps.index_of(dcid) {
                    view.corps.in_combat[ds] = false;
                }
            }
            view.loc_active_flags[loc.0 as usize] &= !ACTIVE_COMBAT;
            view.combat.battles.swap_remove(bi);
            continue;
        }
        bi += 1;
    }

    // 3. Tick EU5 10-day State Capital Auto-Capture timers.
    let mut ti = 0usize;
    while ti < view.combat.capital_timers.len() {
        let timer = view.combat.capital_timers[ti].clone();
        let still_held = view.loc_controller[timer.capital_loc.0 as usize] == timer.occupier;
        let fort_blocks = (0..view.loc_state.len()).any(|li| {
            view.loc_state[li] == timer.state_id
                && view.loc_controller[li] == timer.original_owner
                && view.loc_fort_level[li] >= 1
        });
        if !still_held || fort_blocks {
            view.combat.capital_timers.swap_remove(ti);
            battles_dirty = true;
            continue;
        }
        battles_dirty = true;
        if view.combat.capital_timers[ti].days_remaining > 1 {
            view.combat.capital_timers[ti].days_remaining -= 1;
            let rem = view.combat.capital_timers[ti].days_remaining;
            if let Some(a) = view.combat.alerts.iter_mut().find(|a| {
                a.location == timer.capital_loc
                    && matches!(
                        a.kind,
                        AlertKind::CapitalCapture | AlertKind::CapitalFalling
                    )
            }) {
                a.days_remaining = rem;
                if a.kind == AlertKind::CapitalFalling && rem <= 3 {
                    a.priority = AlertPriority::P0Critical;
                }
            }
            ti += 1;
        } else {
            for li in 0..view.loc_state.len() {
                if view.loc_state[li] != timer.state_id
                    || view.loc_impassable[li]
                    || view.loc_controller[li] != timer.original_owner
                {
                    continue;
                }
                let loc_id = LocationId(li as u32);
                let has_def = (0..view.corps.len()).any(|c| {
                    view.corps.location[c] == loc_id && view.corps.owner[c] == timer.original_owner
                });
                if !has_def {
                    let prev_ctrl = view.loc_controller[li];
                    view.loc_controller[li] = timer.occupier;
                    if let Some(d) = view.supply_dirty_nations.get_mut(prev_ctrl.0 as usize) {
                        *d = true;
                    }
                    if let Some(d) = view.supply_dirty_nations.get_mut(timer.occupier.0 as usize) {
                        *d = true;
                    }
                    if view.loc_active_flags[li] == 0 {
                        view.active_locations.push(loc_id);
                    }
                    view.loc_active_flags[li] |= ACTIVE_OCCUPATION;
                    lut_dirty = true;
                }
            }
            let state_key = map
                .state_keys
                .get(timer.state_id.0 as usize)
                .cloned()
                .unwrap_or_else(|| format!("state_{}", timer.state_id.0));
            view.combat.push_alert(
                AlertKind::StateCaptured,
                AlertPriority::P2Normal,
                "alert_state_captured",
                state_key,
                timer.capital_loc,
                0,
                10,
            );
            view.combat.capital_timers.swap_remove(ti);
        }
    }

    // 4. Expire timed tactical alerts.
    if !view.combat.alerts.is_empty() {
        for a in &mut view.combat.alerts {
            if a.ttl_days > 0 {
                a.ttl_days -= 1;
            }
        }
        let prev = view.combat.alerts.len();
        view.combat.alerts.retain(|a| a.ttl_days > 0);
        if view.combat.alerts.len() != prev {
            battles_dirty = true;
        }
    }

    (processed, lut_dirty, corps_dirty, battles_dirty)
}
