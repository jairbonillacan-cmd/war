//! Incremental dirty-region Rail/Hub Supply Dijkstra & Map Mode 3 overlay builders (`T-15`).
//!
//! Architecture invariants (ADR-002, ADR-013):
//! - Zero floats, zero `HashMap`, strict Split Borrow View (`SupplyDijkstraView`).
//! - Runs ONLY for nations marked dirty (`supply_dirty_nations[n] == true`); peaceful worlds
//!   execute zero Dijkstra work and zero heap allocations per day.

use crate::combat::{is_at_war, ActiveCombatTable};
use crate::corps::CorpsTable;
use crate::map_views::mexico_uv_bp_to_lon_lat_x100;
use crate::tables::{ACTIVE_SUPPLY, MAX_BP};
use kuro_map::{MapStaticData, MexicoInsetBounds, BIT_IMPASSABLE, BIT_RAIL};
use kuro_types::{
    AlertKind, AlertPriority, LocationId, NationId, RailSegmentView, SupplyHubView, TerrainId,
};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Sentinel value in `LocationHot::supply_target_bp` meaning no map-graph Dijkstra target was computed yet.
pub const SUPPLY_TARGET_UNSET: u16 = u16::MAX;
/// Supply floor (`12%`) for cut-off / starving pockets unreachable from their capital hub (Dark Crimson).
pub const CUTOFF_SUPPLY_BP: u16 = 1_200;
/// Critical low-supply alert threshold (`< 25%`, Dark Crimson tier in `tokens.json`).
pub const CRITICAL_SUPPLY_ALERT_BP: u16 = 2_500;
/// Connected rail hub relay cap (`93%` -> Optimal Steel-Blue `#3B8EC4`).
const RAIL_HUB_RELAY_DIST: u32 = 700;
/// Max distance from capital at which an Urban/State-Capital tile acts as a Rail Relay Hub.
const RAIL_HUB_MAX_INPUT_DIST: u32 = 2_600;
/// Occupation penalty applied to non-core enemy-held territory (`-5%`).
const OCCUPIED_SUPPLY_PENALTY_BP: u16 = 500;
const URBAN_TERRAIN_ID: u8 = 4;

/// Disjoint zero-cost Split Borrow View for incremental supply Dijkstra (`ADR-013`).
pub struct SupplyDijkstraView<'a> {
    pub loc_owner: &'a [NationId],
    pub loc_controller: &'a [NationId],
    pub loc_infra: &'a [u8],
    pub loc_impassable: &'a [bool],
    pub loc_supply_bp: &'a [u16],
    pub loc_supply_target_bp: &'a mut [u16],
    pub loc_active_flags: &'a mut [u8],
    pub active_locations: &'a mut Vec<LocationId>,
    pub nation_capital: &'a [LocationId],
    pub nation_supply_range_bp: &'a [u16],
    pub supply_dirty_nations: &'a mut [bool],
}

#[inline]
fn edge_supply_decay_bp(edge_cost: u32, edge_flags: u8, dest_infra: u8, range_bp: u16) -> u32 {
    let raw_decay = if (edge_flags & BIT_RAIL) != 0 {
        500u32
            .saturating_sub(u32::from(dest_infra).saturating_mul(40))
            .max(250)
    } else {
        let terrain_base = if edge_cost <= 115 {
            1_200u32
        } else if edge_cost <= 135 {
            1_550u32
        } else {
            1_900u32
        };
        terrain_base
            .saturating_sub(u32::from(dest_infra).saturating_mul(70))
            .max(800)
    };
    let denom = u32::from(range_bp.max(5_000));
    ((raw_decay.saturating_mul(10_000)) / denom).max(200)
}

/// Computes deterministic multi-source supply targets for a single nation `nation`.
fn compute_nation_supply_targets(
    nation: NationId,
    view: &mut SupplyDijkstraView<'_>,
    map: &MapStaticData,
    dist: &mut [u32],
    heap: &mut BinaryHeap<Reverse<(u32, u32)>>,
) -> bool {
    let n_locs = view.loc_controller.len();
    dist.fill(u32::MAX);
    heap.clear();

    let n_idx = nation.0 as usize;
    let cap_loc = view.nation_capital.get(n_idx).copied();
    let range_bp = view
        .nation_supply_range_bp
        .get(n_idx)
        .copied()
        .unwrap_or(MAX_BP);

    let mut seeded = false;
    if let Some(cap) = cap_loc {
        let ci = cap.0 as usize;
        if ci < n_locs && !view.loc_impassable[ci] && view.loc_controller[ci] == nation {
            dist[ci] = 0;
            heap.push(Reverse((0, cap.0)));
            seeded = true;
        }
    }

    // Emergency fallback HQ if the National Capital was occupied by enemies.
    if !seeded {
        let fallback_cap = (0..n_locs).find(|&i| {
            !view.loc_impassable[i]
                && view.loc_controller[i] == nation
                && map.loc_is_capital.get(i).copied().unwrap_or(false)
        });
        if let Some(ci) = fallback_cap {
            dist[ci] = 2_000;
            heap.push(Reverse((2_000, ci as u32)));
        } else if let Some(any_i) =
            (0..n_locs).find(|&i| !view.loc_impassable[i] && view.loc_controller[i] == nation)
        {
            dist[any_i] = 4_000;
            heap.push(Reverse((4_000, any_i as u32)));
        }
    }

    while let Some(Reverse((d_u, u_raw))) = heap.pop() {
        let ui = u_raw as usize;
        if d_u > dist[ui] {
            continue;
        }
        let u_loc = LocationId(u_raw);
        for edge_idx in map.graph.neighbor_range(u_loc) {
            let e_flags = map.graph.edge_flags[edge_idx];
            if (e_flags & BIT_IMPASSABLE) != 0 {
                continue;
            }
            let v_loc = map.graph.neighbors[edge_idx];
            let vi = v_loc.0 as usize;
            if vi >= n_locs || view.loc_impassable[vi] || view.loc_controller[vi] != nation {
                continue;
            }
            let decay = edge_supply_decay_bp(
                map.graph.edge_cost[edge_idx],
                e_flags,
                view.loc_infra[vi],
                range_bp,
            );
            let mut next_d = d_u.saturating_add(decay);
            let is_relay_hub = (e_flags & BIT_RAIL) != 0
                && (map.loc_is_capital.get(vi).copied().unwrap_or(false)
                    || map
                        .loc_terrain
                        .get(vi)
                        .is_some_and(|&t| t == TerrainId(URBAN_TERRAIN_ID)));
            if is_relay_hub && next_d <= RAIL_HUB_MAX_INPUT_DIST {
                next_d = next_d.min(RAIL_HUB_RELAY_DIST);
            }
            if next_d < dist[vi] {
                dist[vi] = next_d;
                heap.push(Reverse((next_d, v_loc.0)));
            }
        }
    }

    let mut any_changed = false;
    for i in 0..n_locs {
        if view.loc_impassable[i] || view.loc_controller[i] != nation {
            continue;
        }
        let d = dist[i];
        let mut target = if d == u32::MAX {
            CUTOFF_SUPPLY_BP
        } else {
            MAX_BP
                .saturating_sub(d.min(u32::from(MAX_BP - CUTOFF_SUPPLY_BP)) as u16)
                .max(CUTOFF_SUPPLY_BP)
        };
        if view.loc_owner[i] != nation {
            target = target
                .saturating_sub(OCCUPIED_SUPPLY_PENALTY_BP)
                .max(CUTOFF_SUPPLY_BP);
        }
        if view.loc_supply_target_bp[i] != target {
            view.loc_supply_target_bp[i] = target;
            any_changed = true;
        }
        if view.loc_supply_bp[i] != target {
            let was_sleeping = view.loc_active_flags[i] == 0;
            view.loc_active_flags[i] |= ACTIVE_SUPPLY;
            if was_sleeping {
                view.active_locations.push(LocationId(i as u32));
            }
        }
    }
    any_changed
}

/// Runs incremental dirty-region Supply Dijkstra strictly for nations marked dirty.
/// Returns `true` if any supply target changed.
pub fn recompute_dirty_supply_networks(
    view: &mut SupplyDijkstraView<'_>,
    map: &MapStaticData,
) -> bool {
    if !view.supply_dirty_nations.iter().any(|&d| d) {
        return false;
    }
    let n_locs = view.loc_controller.len();
    let mut dist = vec![u32::MAX; n_locs];
    let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::with_capacity(n_locs);
    let mut changed = false;

    for n_idx in 0..view.supply_dirty_nations.len() {
        if !view.supply_dirty_nations[n_idx] {
            continue;
        }
        view.supply_dirty_nations[n_idx] = false;
        changed |=
            compute_nation_supply_targets(NationId(n_idx as u16), view, map, &mut dist, &mut heap);
    }
    changed
}

/// Emits Tier-3 `Encirclement` tactical alerts when any Corps at war sits in `< 25%` supply.
pub fn check_low_supply_corps_alerts(
    corps: &CorpsTable,
    wars: &[(NationId, NationId)],
    loc_supply_bp: &[u16],
    combat: &mut ActiveCombatTable,
    map: &MapStaticData,
) -> bool {
    if wars.is_empty() || corps.is_empty() {
        return false;
    }
    let mut dirty = false;
    for slot in 0..corps.len() {
        let owner = corps.owner[slot];
        if !wars.iter().any(|&(a, b)| a == owner || b == owner) {
            continue;
        }
        let loc = corps.location[slot];
        let sup = loc_supply_bp.get(loc.0 as usize).copied().unwrap_or(MAX_BP);
        if sup < CRITICAL_SUPPLY_ALERT_BP {
            let loc_key = map
                .loc_keys
                .get(loc.0 as usize)
                .cloned()
                .unwrap_or_else(|| format!("loc_{}", loc.0));
            let prio = if owner == NationId(0) {
                AlertPriority::P0Critical
            } else {
                AlertPriority::P1High
            };
            combat.push_alert(
                AlertKind::Encirclement,
                prio,
                "alert_encirclement",
                loc_key,
                loc,
                0,
                4,
            );
            dirty = true;
        }
    }
    dirty
}

/// Builds Map Mode 3 (Supply) rail corridor lines & hub markers for `FrameSnapshot` (cached by `lut_version`).
pub fn build_supply_overlay(
    loc_controller: &[NationId],
    loc_impassable: &[bool],
    loc_supply_bp: &[u16],
    nation_capital: &[LocationId],
    wars: &[(NationId, NationId)],
    map: &MapStaticData,
) -> (Vec<RailSegmentView>, Vec<SupplyHubView>) {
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
    let mut rails = Vec::new();
    let mut has_rail_node = vec![false; n_locs];

    for ui in 0..n_locs {
        if loc_impassable[ui] {
            continue;
        }
        let u = LocationId(ui as u32);
        for edge_idx in map.graph.neighbor_range(u) {
            if (map.graph.edge_flags[edge_idx] & BIT_RAIL) == 0 {
                continue;
            }
            let v = map.graph.neighbors[edge_idx];
            let vi = v.0 as usize;
            if vi >= n_locs || loc_impassable[vi] {
                continue;
            }
            has_rail_node[ui] = true;
            has_rail_node[vi] = true;
            if ui < vi {
                let (lon_a, lat_a) = loc_geo(u);
                let (lon_b, lat_b) = loc_geo(v);
                let ca = loc_controller[ui];
                let cb = loc_controller[vi];
                let intact = !is_at_war(wars, ca, cb)
                    && loc_supply_bp[ui] >= 5_000
                    && loc_supply_bp[vi] >= 5_000;
                rails.push(RailSegmentView {
                    loc_a: u,
                    loc_b: v,
                    lon_a_x100: lon_a,
                    lat_a_x100: lat_a,
                    lon_b_x100: lon_b,
                    lat_b_x100: lat_b,
                    intact,
                });
            }
        }
    }

    let mut hubs = Vec::new();
    for i in 0..n_locs {
        if loc_impassable[i] {
            continue;
        }
        let loc = LocationId(i as u32);
        let is_nat_cap = nation_capital.contains(&loc);
        let is_rail_relay = has_rail_node[i]
            && (map.loc_is_capital.get(i).copied().unwrap_or(false)
                || map
                    .loc_terrain
                    .get(i)
                    .is_some_and(|&t| t == TerrainId(URBAN_TERRAIN_ID)));
        if is_nat_cap || is_rail_relay {
            let (lon, lat) = loc_geo(loc);
            hubs.push(SupplyHubView {
                location: loc,
                owner: loc_controller[i],
                lon_x100: lon,
                lat_x100: lat,
                is_national_capital: is_nat_cap,
                supply_bp: loc_supply_bp[i],
            });
        }
    }

    (rails, hubs)
}
