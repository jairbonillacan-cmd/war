//! Assisted Frontline (`Defend` / `Attack`) & war border ribbon builder (`T-15`).
//!
//! Architecture invariants (ADR-005, ADR-013):
//! - Zero floats, zero `HashMap`, strict Split Borrow View (`FrontlineView`).
//! - Uses the exact single-source `evaluate_combat_modifiers()` for `Attack` decisions.
//! - Zero work at peace or when all Corps are on `Manual` posture.

use crate::combat::is_at_war;
use crate::combat_eval::{evaluate_combat_modifiers, terrain_defense_bp_for};
use crate::corps::{order_move_corps, CorpsTable};
use crate::map_views::mexico_uv_bp_to_lon_lat_x100;
use crate::tables::MAX_BP;
use kuro_data::DataCatalog;
use kuro_map::{MapStaticData, MexicoInsetBounds, BIT_IMPASSABLE};
use kuro_types::{CorpsId, FrontlineOrder, FrontlineSegmentView, LocationId, NationId};

/// Minimum organization (`35%`) before an Assisted Frontline Corps will march or engage.
const MIN_FRONTLINE_ORG_BP: u16 = 3_500;
/// Minimum organization (`50%`) required for an `Attack` Corps to launch an offensive.
const MIN_ATTACK_ORG_BP: u16 = 5_000;
/// Minimum combat ratio (`1.00x`) required for an `Attack` Corps to push a defended hostile tile.
const MIN_ATTACK_RATIO_BP: u32 = 10_000;

/// Disjoint Split Borrow View for daily Assisted Frontline order dispatch (`ADR-013`).
pub struct FrontlineView<'a> {
    pub wars: &'a [(NationId, NationId)],
    pub loc_controller: &'a [NationId],
    pub loc_supply_bp: &'a [u16],
    pub loc_fort_level: &'a [u8],
    pub loc_impassable: &'a [bool],
    pub state_capital: &'a [LocationId],
    pub corps: &'a mut CorpsTable,
}

/// Sets the Assisted Frontline posture (`Manual` / `Defend` / `Attack`) for a single Corps.
pub fn set_frontline_order(
    corps: &mut CorpsTable,
    corps_id: CorpsId,
    order: FrontlineOrder,
) -> bool {
    let Some(slot) = corps.index_of(corps_id) else {
        return false;
    };
    if corps.frontline_order[slot] == order {
        return false;
    }
    corps.frontline_order[slot] = order;
    true
}

#[inline]
fn is_friendly_border(
    loc: LocationId,
    owner: NationId,
    wars: &[(NationId, NationId)],
    loc_controller: &[NationId],
    loc_impassable: &[bool],
    map: &MapStaticData,
) -> bool {
    let idx = loc.0 as usize;
    if idx >= loc_controller.len() || loc_impassable[idx] || loc_controller[idx] != owner {
        return false;
    }
    map.graph.neighbor_range(loc).any(|e| {
        if (map.graph.edge_flags[e] & BIT_IMPASSABLE) != 0 {
            return false;
        }
        let nb = map.graph.neighbors[e];
        let ni = nb.0 as usize;
        ni < loc_controller.len()
            && !loc_impassable[ni]
            && is_at_war(wars, owner, loc_controller[ni])
    })
}

#[inline]
fn manhattan_dist(map: &MapStaticData, a: LocationId, b: LocationId) -> i64 {
    let ai = a.0 as usize;
    let bi = b.0 as usize;
    let dx = (i64::from(map.graph.node_x.get(ai).copied().unwrap_or(0))
        - i64::from(map.graph.node_x.get(bi).copied().unwrap_or(0)))
    .abs();
    let dy = (i64::from(map.graph.node_y.get(ai).copied().unwrap_or(0))
        - i64::from(map.graph.node_y.get(bi).copied().unwrap_or(0)))
    .abs();
    dx.saturating_add(dy)
}

/// Steps daily Assisted Frontline automation (`Defend` / `Attack`) for idle Corps at war.
/// Returns the number of movement orders dispatched.
pub fn step_assisted_frontline(
    view: &mut FrontlineView<'_>,
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> usize {
    if view.wars.is_empty()
        || !view
            .corps
            .frontline_order
            .iter()
            .any(|&o| o != FrontlineOrder::Manual)
    {
        return 0;
    }

    let n_locs = view.loc_controller.len();
    let n_corps = view.corps.len();
    let mut dispatched = 0usize;

    // Count friendly Corps already occupying or heading to each location to prevent dogpiling.
    let mut assigned_counts = vec![0u16; n_locs];
    for c in 0..n_corps {
        let dest = view.corps.path[c]
            .first()
            .map_or(view.corps.location[c], |h| h.0);
        if let Some(slot) = assigned_counts.get_mut(dest.0 as usize) {
            *slot = slot.saturating_add(1);
        }
    }

    for slot in 0..n_corps {
        let order = view.corps.frontline_order[slot];
        if order == FrontlineOrder::Manual
            || view.corps.in_combat[slot]
            || !view.corps.path[slot].is_empty()
            || view.corps.org_bp[slot] < MIN_FRONTLINE_ORG_BP
        {
            continue;
        }
        let owner = view.corps.owner[slot];
        if !view.wars.iter().any(|&(a, b)| a == owner || b == owner) {
            continue;
        }
        let cur_loc = view.corps.location[slot];
        let on_border = is_friendly_border(
            cur_loc,
            owner,
            view.wars,
            view.loc_controller,
            view.loc_impassable,
            map,
        );

        // 1. `Attack` posture on a border tile: push the best favorable adjacent hostile location.
        if order == FrontlineOrder::Attack
            && on_border
            && view.corps.org_bp[slot] >= MIN_ATTACK_ORG_BP
        {
            let mut best_target: Option<(u32, LocationId)> = None;
            let atk_sup = view
                .loc_supply_bp
                .get(cur_loc.0 as usize)
                .copied()
                .unwrap_or(MAX_BP);

            for e in map.graph.neighbor_range(cur_loc) {
                if (map.graph.edge_flags[e] & BIT_IMPASSABLE) != 0 {
                    continue;
                }
                let nb = map.graph.neighbors[e];
                let ni = nb.0 as usize;
                if ni >= n_locs
                    || view.loc_impassable[ni]
                    || !is_at_war(view.wars, owner, view.loc_controller[ni])
                {
                    continue;
                }
                let def_slots: Vec<usize> = (0..n_corps)
                    .filter(|&d| {
                        view.corps.location[d] == nb
                            && is_at_war(view.wars, owner, view.corps.owner[d])
                    })
                    .collect();
                let eval = evaluate_combat_modifiers(
                    &[slot],
                    &def_slots,
                    view.corps,
                    terrain_defense_bp_for(map, catalog, nb),
                    view.loc_fort_level[ni],
                    atk_sup,
                    view.loc_supply_bp[ni],
                    1,
                );
                if def_slots.is_empty() || eval.ratio_bp >= MIN_ATTACK_RATIO_BP {
                    let mut score = eval.ratio_bp;
                    if def_slots.is_empty() {
                        score = score.saturating_add(20_000);
                    }
                    if view.state_capital.contains(&nb) {
                        score = score.saturating_add(5_000);
                    }
                    let better = match best_target {
                        None => true,
                        Some((best_s, best_l)) => {
                            score > best_s || (score == best_s && nb < best_l)
                        }
                    };
                    if better {
                        best_target = Some((score, nb));
                    }
                }
            }

            if let Some((_, target)) = best_target {
                let cid = view.corps.id[slot];
                if order_move_corps(view.corps, view.loc_impassable, map, cid, target, false)
                    .is_ok()
                {
                    assigned_counts[target.0 as usize] =
                        assigned_counts[target.0 as usize].saturating_add(1);
                    dispatched += 1;
                    continue;
                }
            }
        }

        // 2. Already on border (`Defend`, or `Attack` waiting for a better opening): hold & entrench.
        if on_border {
            continue;
        }

        // 3. Behind the lines: march to the nearest friendly border tile (preferring unguarded ones).
        let mut best_border: Option<(u16, i64, LocationId)> = None;
        for (li, &cnt) in assigned_counts.iter().enumerate().take(n_locs) {
            let cand = LocationId(li as u32);
            if !is_friendly_border(
                cand,
                owner,
                view.wars,
                view.loc_controller,
                view.loc_impassable,
                map,
            ) {
                continue;
            }
            let dist = manhattan_dist(map, cur_loc, cand);
            let better = match best_border {
                None => true,
                Some((bc, bd, bl)) => (cnt, dist, cand) < (bc, bd, bl),
            };
            if better {
                best_border = Some((cnt, dist, cand));
            }
        }
        if let Some((_, _, target)) = best_border {
            let cid = view.corps.id[slot];
            if order_move_corps(view.corps, view.loc_impassable, map, cid, target, false).is_ok() {
                assigned_counts[target.0 as usize] =
                    assigned_counts[target.0 as usize].saturating_add(1);
                dispatched += 1;
            }
        }
    }
    dispatched
}

/// Builds contested war-border segments between adjacent warring locations for Godot ribbon rendering.
pub fn build_frontline_segments(
    loc_controller: &[NationId],
    loc_impassable: &[bool],
    wars: &[(NationId, NationId)],
    map: &MapStaticData,
) -> Vec<FrontlineSegmentView> {
    if wars.is_empty() {
        return Vec::new();
    }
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

    let n_locs = loc_controller.len().min(map.location_count as usize);
    let mut out = Vec::new();
    for ui in 0..n_locs {
        if loc_impassable[ui] {
            continue;
        }
        let u = LocationId(ui as u32);
        let cu = loc_controller[ui];
        for e in map.graph.neighbor_range(u) {
            if (map.graph.edge_flags[e] & BIT_IMPASSABLE) != 0 {
                continue;
            }
            let v = map.graph.neighbors[e];
            let vi = v.0 as usize;
            if vi <= ui || vi >= n_locs || loc_impassable[vi] {
                continue;
            }
            let cv = loc_controller[vi];
            if is_at_war(wars, cu, cv) {
                let (lon_a, lat_a) = loc_geo(u);
                let (lon_b, lat_b) = loc_geo(v);
                out.push(FrontlineSegmentView {
                    loc_a: u,
                    loc_b: v,
                    nation_a: cu,
                    nation_b: cv,
                    lon_a_x100: lon_a,
                    lat_a_x100: lat_a,
                    lon_b_x100: lon_b,
                    lat_b_x100: lat_b,
                });
            }
        }
    }
    out
}
