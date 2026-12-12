//! Operational Corps SoA table, Split Borrow movement subsystem, and scenario seeding (`T-13`).
//!
//! Design invariants (ADR-002, ADR-005, ADR-013):
//! - Zero floats, zero `HashMap`, zero per-tick heap allocations during movement (`path` stored reversed
//!   so advancing a hop is `Vec::pop()` in O(1) without shifting or reallocating).
//! - Stationary, fully-entrenched Corps sleep in `active_corps` and perform ZERO daily work.

use crate::lut::{faction_color_rgb, faction_key};
use crate::map_views::mexico_uv_bp_to_lon_lat_x100;
use crate::tables::MAX_BP;
use kuro_data::DataCatalog;
use kuro_map::{MapStaticData, MexicoInsetBounds, BIT_IMPASSABLE, BIT_RAIL};
use kuro_types::{CorpsId, CorpsSnapshotView, FrontlineOrder, LocationId, NationId};
use serde::{Deserialize, Serialize};

/// Maximum entrenchment bonus in basis points (`2_500 bp = +25%` defense).
pub const MAX_ENTRENCH_BP: u16 = 2_500;
/// Daily entrenchment buildup for stationary Corps (`250 bp/day` = 10 days to max).
pub const DAILY_ENTRENCH_BP: u16 = 250;
/// Base daily movement progress in basis points on cost-100 plains (~3 days/hop).
pub const BASE_MOVE_SPEED_BP: u32 = 3_400;
/// Rail corridor movement speed bonus (`+35%` on `BIT_RAIL` edges).
const RAIL_SPEED_MULT_BP: u32 = 13_500;
/// Minimum brigade count per Operational Corps (`ADR-005` v0.1).
pub const MIN_BRIGADES: u8 = 3;
/// Maximum brigade count per Operational Corps (`ADR-005` v0.1).
pub const MAX_BRIGADES: u8 = 5;

/// SoA storage for all active Operational Corps on the map.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CorpsTable {
    pub next_id: u32,
    pub id: Vec<CorpsId>,
    pub owner: Vec<NationId>,
    pub ordinal: Vec<u16>,
    pub location: Vec<LocationId>,
    /// Brigade composition `[infantry, artillery, armor]` (sum `3..=5`).
    pub brigades: Vec<[u8; 3]>,
    pub org_bp: Vec<u16>,
    pub strength_bp: Vec<u16>,
    pub entrench_bp: Vec<u16>,
    pub frontline_order: Vec<FrontlineOrder>,
    /// Remaining route hops stored REVERSED (`path.last()` is the immediate next hop).
    /// Each entry packs `(next_location, effective_hop_cost)` so daily ticks need zero map lookup.
    pub path: Vec<Vec<(LocationId, u16)>>,
    pub move_progress_bp: Vec<u16>,
    pub in_combat: Vec<bool>,
    /// Factorio sleep list: dense slot indices currently moving or building entrenchment.
    pub active_slots: Vec<usize>,
    pub is_active: Vec<bool>,
}

impl CorpsTable {
    #[inline]
    pub fn len(&self) -> usize {
        self.id.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.id.is_empty()
    }

    /// Finds the dense slot index for a `CorpsId` (`O(N)` over ~16-64 Corps in MVP).
    #[inline]
    pub fn index_of(&self, corps_id: CorpsId) -> Option<usize> {
        self.id.iter().position(|&c| c == corps_id)
    }

    /// Wakes a Corps slot into the daily active list if not already awake.
    pub fn wake_slot(&mut self, slot: usize) {
        if slot < self.is_active.len() && !self.is_active[slot] {
            self.is_active[slot] = true;
            self.active_slots.push(slot);
        }
    }

    /// Spawns a validated Operational Corps (`3..=5` brigades) and returns its `CorpsId`.
    pub fn spawn(
        &mut self,
        owner: NationId,
        location: LocationId,
        brigades: [u8; 3],
        entrench_bp: u16,
    ) -> Option<CorpsId> {
        let total = brigades[0]
            .saturating_add(brigades[1])
            .saturating_add(brigades[2]);
        if !(MIN_BRIGADES..=MAX_BRIGADES).contains(&total) {
            return None;
        }
        let cid = CorpsId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        let ordinal = self
            .owner
            .iter()
            .filter(|&&n| n == owner)
            .count()
            .saturating_add(1) as u16;
        let clamped_ent = entrench_bp.min(MAX_ENTRENCH_BP);
        let slot = self.id.len();

        self.id.push(cid);
        self.owner.push(owner);
        self.ordinal.push(ordinal);
        self.location.push(location);
        self.brigades.push(brigades);
        self.org_bp.push(MAX_BP);
        self.strength_bp.push(MAX_BP);
        self.entrench_bp.push(clamped_ent);
        self.frontline_order.push(FrontlineOrder::Manual);
        self.path.push(Vec::new());
        self.move_progress_bp.push(0);
        self.in_combat.push(false);
        self.is_active.push(false);
        if clamped_ent < MAX_ENTRENCH_BP {
            self.wake_slot(slot);
        }
        Some(cid)
    }
}

/// Disjoint Split Borrow View for daily Operational Corps movement & entrenchment (`ADR-013`).
pub struct CorpsMovementView<'a> {
    pub loc_supply_bp: &'a [u16],
    pub corps: &'a mut CorpsTable,
}

/// Advances all active (moving or entrenching) Corps by 1 deterministic day with ZERO heap allocs.
/// Returns the number of Corps slots processed.
pub fn step_corps_movement(view: &mut CorpsMovementView<'_>) -> usize {
    let count = view.corps.active_slots.len();
    if count == 0 {
        return 0;
    }

    let mut write_idx = 0usize;
    for read_idx in 0..count {
        let slot = view.corps.active_slots[read_idx];
        let keep_awake = if view.corps.in_combat[slot] {
            true
        } else if let Some(&(next_loc, hop_cost)) = view.corps.path[slot].last() {
            // Reset entrenchment immediately upon marching.
            view.corps.entrench_bp[slot] = 0;

            let loc_idx = view.corps.location[slot].0 as usize;
            let supply_bp = u32::from(view.loc_supply_bp.get(loc_idx).copied().unwrap_or(MAX_BP));
            // Supply scaling: 100% supply -> 1.0x speed, 0% supply -> 0.50x speed.
            let supply_mult_bp = 5_000u32.saturating_add(supply_bp / 2);
            let denom = u32::from(hop_cost.max(25));
            let base_step = (BASE_MOVE_SPEED_BP.saturating_mul(100)) / denom;
            let daily_step = ((base_step.saturating_mul(supply_mult_bp)) / 10_000).max(500);

            let total_prog =
                u32::from(view.corps.move_progress_bp[slot]).saturating_add(daily_step);
            if total_prog >= u32::from(MAX_BP) {
                view.corps.location[slot] = next_loc;
                let _ = view.corps.path[slot].pop();
                if view.corps.path[slot].is_empty() {
                    view.corps.move_progress_bp[slot] = 0;
                } else {
                    let rem = total_prog.saturating_sub(u32::from(MAX_BP));
                    view.corps.move_progress_bp[slot] = rem.min(u32::from(MAX_BP - 1)) as u16;
                }
            } else {
                view.corps.move_progress_bp[slot] = total_prog as u16;
            }
            true
        } else if view.corps.entrench_bp[slot] < MAX_ENTRENCH_BP {
            view.corps.entrench_bp[slot] = view.corps.entrench_bp[slot]
                .saturating_add(DAILY_ENTRENCH_BP)
                .min(MAX_ENTRENCH_BP);
            view.corps.entrench_bp[slot] < MAX_ENTRENCH_BP
        } else {
            false
        };

        if keep_awake {
            view.corps.active_slots[write_idx] = slot;
            write_idx += 1;
        } else {
            view.corps.is_active[slot] = false;
        }
    }
    view.corps.active_slots.truncate(write_idx);
    count
}

/// Computes effective movement cost for a directed CSR edge (`BIT_RAIL` grants speed bonus).
fn edge_move_cost(map: &MapStaticData, from: LocationId, to: LocationId) -> u16 {
    for edge_idx in map.graph.neighbor_range(from) {
        if map.graph.neighbors[edge_idx] == to {
            let raw = map.graph.edge_cost[edge_idx].max(25);
            let flags = map.graph.edge_flags[edge_idx];
            if (flags & BIT_RAIL) != 0 {
                return ((raw * 10_000) / RAIL_SPEED_MULT_BP).max(25) as u16;
            }
            return raw.min(u32::from(u16::MAX)) as u16;
        }
    }
    100
}

/// Issues or Shift-queues a deterministic A* movement order for `corps_id` toward `target`.
pub fn order_move_corps(
    corps: &mut CorpsTable,
    loc_impassable: &[bool],
    map: &MapStaticData,
    corps_id: CorpsId,
    target: LocationId,
    append_queue: bool,
) -> Result<usize, String> {
    let slot = corps
        .index_of(corps_id)
        .ok_or_else(|| format!("unknown corps_id {}", corps_id.0))?;
    let target_idx = target.0 as usize;
    if target_idx >= loc_impassable.len() || target_idx >= map.location_count as usize {
        return Err(format!(
            "target location {} out of playable bounds",
            target.0
        ));
    }
    if loc_impassable[target_idx] || map.graph.is_node_impassable(target) {
        return Err(format!("target location {} is impassable", target.0));
    }

    let start = if append_queue && !corps.path[slot].is_empty() {
        corps.path[slot][0].0
    } else {
        corps.location[slot]
    };

    if start == target {
        if !append_queue {
            corps.path[slot].clear();
            corps.move_progress_bp[slot] = 0;
        }
        return Ok(0);
    }

    let path_res = map
        .graph
        .find_path(start, target, |loc, flags| {
            let idx = loc.0 as usize;
            (flags & BIT_IMPASSABLE) == 0 && idx < loc_impassable.len() && !loc_impassable[idx]
        })
        .ok_or_else(|| format!("no passable route from {} to {}", start.0, target.0))?;

    // Build hop pairs `(next_loc, cost)` in reverse order (immediate next hop at `.last()`).
    let mut rev_hops: Vec<(LocationId, u16)> =
        Vec::with_capacity(path_res.path.len().saturating_sub(1));
    for win in path_res.path.windows(2).rev() {
        let cost = edge_move_cost(map, win[0], win[1]);
        rev_hops.push((win[1], cost));
    }
    let added_hops = rev_hops.len();
    if added_hops == 0 {
        return Ok(0);
    }

    if append_queue && !corps.path[slot].is_empty() {
        // Prepend the new tail leg at index 0 because `.last()` is the immediate next hop.
        rev_hops.extend_from_slice(&corps.path[slot]);
        corps.path[slot] = rev_hops;
    } else {
        let same_first_hop = corps.path[slot].last().map(|h| h.0) == rev_hops.last().map(|h| h.0);
        corps.path[slot] = rev_hops;
        if !same_first_hop {
            corps.move_progress_bp[slot] = 0;
        }
        corps.entrench_bp[slot] = 0;
    }
    corps.wake_slot(slot);
    Ok(added_hops)
}

/// Halts an Operational Corps immediately, clearing its route and allowing entrenchment to resume.
pub fn halt_corps(corps: &mut CorpsTable, corps_id: CorpsId) -> bool {
    let Some(slot) = corps.index_of(corps_id) else {
        return false;
    };
    let changed = !corps.path[slot].is_empty() || corps.move_progress_bp[slot] != 0;
    corps.path[slot].clear();
    corps.move_progress_bp[slot] = 0;
    if corps.entrench_bp[slot] < MAX_ENTRENCH_BP {
        corps.wake_slot(slot);
    }
    changed
}

/// Seeds 2 starting Operational Corps per Mexican Regional Bloc (`16` Corps total) on scenario init.
pub fn seed_scenario_corps(
    corps: &mut CorpsTable,
    state_owner: &[NationId],
    loc_owner: &[NationId],
    loc_impassable: &[bool],
    map: &MapStaticData,
    catalog: &DataCatalog,
) {
    let Some(scenario) = catalog.scenarios.first() else {
        return;
    };
    for faction in &scenario.factions {
        let cap_state = faction.capital_state.0 as usize;
        let cap_loc = map.state_capital.get(cap_state).copied().filter(|loc| {
            let idx = loc.0 as usize;
            idx < loc_impassable.len() && !loc_impassable[idx]
        });

        if let Some(primary) = cap_loc {
            // 1st Bloc Corps: heavy armored/artillery vanguard at Regional Capital.
            let _ = corps.spawn(faction.nation_id, primary, [3, 1, 1], MAX_ENTRENCH_BP);

            // 2nd Bloc Corps: secondary state capital (or distinct owned playable location).
            let secondary = state_owner
                .iter()
                .enumerate()
                .filter(|&(s, &o)| o == faction.nation_id && s != cap_state)
                .filter_map(|(s, _)| map.state_capital.get(s).copied())
                .find(|&loc| {
                    let idx = loc.0 as usize;
                    loc != primary && idx < loc_impassable.len() && !loc_impassable[idx]
                })
                .or_else(|| {
                    loc_owner
                        .iter()
                        .enumerate()
                        .find(|&(i, &o)| {
                            o == faction.nation_id
                                && LocationId(i as u32) != primary
                                && !loc_impassable[i]
                        })
                        .map(|(i, _)| LocationId(i as u32))
                })
                .unwrap_or(primary);

            let _ = corps.spawn(faction.nation_id, secondary, [3, 1, 0], MAX_ENTRENCH_BP);
        }
    }
}

/// Builds immutable presentation views for all Operational Corps (cached by `corps_version`).
pub fn build_corps_views(
    corps: &CorpsTable,
    loc_supply_bp: &[u16],
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> Vec<CorpsSnapshotView> {
    let inset_bounds = map
        .world_overlay
        .as_ref()
        .map_or_else(MexicoInsetBounds::default, |ov| ov.mexico_inset);

    let loc_geo = |loc: LocationId| -> (i32, i32) {
        let idx = loc.0 as usize;
        let u = map.loc_centroid_u_bp.get(idx).copied().unwrap_or(5_000);
        let v = map.loc_centroid_v_bp.get(idx).copied().unwrap_or(5_000);
        mexico_uv_bp_to_lon_lat_x100(u, v, inset_bounds)
    };

    let mut out = Vec::with_capacity(corps.len());
    for i in 0..corps.len() {
        let loc = corps.location[i];
        let (lon_x100, lat_x100) = loc_geo(loc);
        let next_location = corps.path[i].last().map(|h| h.0);
        let target_location = corps.path[i].first().map(|h| h.0);
        let (next_lon_x100, next_lat_x100) = next_location.map_or((lon_x100, lat_x100), loc_geo);

        let mut route_geo_x100 = Vec::with_capacity(corps.path[i].len());
        for &(hop_loc, _) in corps.path[i].iter().rev() {
            let (hlon, hlat) = loc_geo(hop_loc);
            route_geo_x100.push([hlon, hlat]);
        }

        let owner = corps.owner[i];
        out.push(CorpsSnapshotView {
            corps_id: corps.id[i],
            owner,
            owner_key: faction_key(catalog, owner),
            ordinal: corps.ordinal[i],
            location: loc,
            next_location,
            target_location,
            move_progress_bp: corps.move_progress_bp[i],
            route_geo_x100,
            brigades: corps.brigades[i],
            org_bp: corps.org_bp[i],
            strength_bp: corps.strength_bp[i],
            entrench_bp: corps.entrench_bp[i],
            supply_bp: loc_supply_bp.get(loc.0 as usize).copied().unwrap_or(MAX_BP),
            frontline_order: corps.frontline_order[i],
            lon_x100,
            lat_x100,
            next_lon_x100,
            next_lat_x100,
            color_rgb: faction_color_rgb(catalog, owner),
            is_moving: next_location.is_some(),
            in_combat: corps.in_combat[i],
        });
    }
    out
}
