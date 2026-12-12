#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Immutable map static data, CSR spatial graph, and deterministic A* pathfinding for Kuro Engine.
//! Shared lock-free via `Arc<MapStaticData>` between `kuro-runtime` and any presentation adapter.

pub mod graph;
pub mod pathfind;

pub use graph::{MapGraphCsr, BIT_IMPASSABLE, BIT_RAIL, BIT_RIVER, BIT_STRAIT};
pub use pathfind::{PathResult, PathfindWorkspace};

use kuro_types::{LocationId, MacroRegionId, StateId, TerrainId};
use serde::{Deserialize, Serialize};

/// Sentinel ID for water / out-of-bounds pixels in the location ID raster.
pub const NO_LOCATION_ID: u16 = u16::MAX;

/// Immutable map metadata, raster lookup buffer, 4-tier hierarchy, and CSR adjacency graph (ADR-002 / ADR-003).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapStaticData {
    pub width: u32,
    pub height: u32,
    pub location_count: u32,
    pub state_count: u16,
    pub macro_region_count: u8,
    /// Flat `width * height` location ID buffer (`u16::MAX` = no location).
    pub ids: Vec<u16>,
    /// Parent `StateId` for each location (`len == location_count`).
    pub loc_state: Vec<StateId>,
    /// Static `TerrainId` for each location (`len == location_count`).
    pub loc_terrain: Vec<TerrainId>,
    /// Capital `LocationId` for each State (`len == state_count`).
    pub state_capital: Vec<LocationId>,
    /// Parent `MacroRegionId` for each State (`len == state_count`).
    pub state_macro_region: Vec<MacroRegionId>,
    /// Contiguous CSR adjacency graph for pathfinding and supply propagation.
    pub graph: MapGraphCsr,
}

impl MapStaticData {
    /// Synthetic 10x8 (`80`-location, `32`-state, `8`-macro-region) Mexico MVP placeholder.
    pub fn synthetic_mexico_placeholder() -> Self {
        Self::synthetic_grid(10, 8, 32, 8)
    }

    /// Synthetic 150x100 (`15,000`-location, `600`-state, `32`-macro-region) World benchmark map.
    pub fn synthetic_world_benchmark() -> Self {
        Self::synthetic_grid(150, 100, 600, 32)
    }

    /// Builds a deterministic grid map with valid 4-tier hierarchy and CSR graph.
    pub fn synthetic_grid(
        width: u32,
        height: u32,
        state_count: u16,
        macro_region_count: u8,
    ) -> Self {
        let location_count = width.saturating_mul(height);
        let n = location_count as usize;
        let sc = state_count.max(1) as usize;
        let mc = macro_region_count.max(1) as usize;

        let graph = MapGraphCsr::build_synthetic_grid(width, height);
        let mut ids = Vec::with_capacity(n);
        let mut loc_state = Vec::with_capacity(n);
        let mut loc_terrain = Vec::with_capacity(n);
        let mut state_capital = vec![LocationId(0); sc];
        let mut state_has_capital = vec![false; sc];

        for idx in 0..n {
            ids.push(idx as u16);
            let s_id = ((idx * sc) / n.max(1)).min(sc - 1);
            loc_state.push(StateId(s_id as u16));

            if graph.is_node_impassable(LocationId(idx as u32)) {
                loc_terrain.push(TerrainId(6)); // Impassable Ridge
            } else {
                loc_terrain.push(TerrainId((idx % 6) as u8));
                if !state_has_capital[s_id] {
                    state_capital[s_id] = LocationId(idx as u32);
                    state_has_capital[s_id] = true;
                }
            }
        }

        let mut state_macro_region = Vec::with_capacity(sc);
        for s in 0..sc {
            let m = ((s * mc) / sc).min(mc - 1);
            state_macro_region.push(MacroRegionId(m as u8));
        }

        Self {
            width,
            height,
            location_count,
            state_count: sc as u16,
            macro_region_count: mc as u8,
            ids,
            loc_state,
            loc_terrain,
            state_capital,
            state_macro_region,
            graph,
        }
    }

    /// O(1) deterministic location picking using UV coordinates in basis points (`0..=10_000`).
    /// Float-to-fixed conversion happens in the presentation adapter so `kuro-map` stays float-free.
    #[inline]
    pub fn pick_location_bp(&self, u_bp: u32, v_bp: u32) -> Option<LocationId> {
        if self.width == 0 || self.height == 0 || u_bp > 10_000 || v_bp > 10_000 {
            return None;
        }
        let x = ((u64::from(u_bp) * u64::from(self.width)) / 10_001) as u32;
        let y = ((u64::from(v_bp) * u64::from(self.height)) / 10_001) as u32;
        let idx = (y as usize)
            .checked_mul(self.width as usize)?
            .checked_add(x as usize)?;
        let raw_id = *self.ids.get(idx)?;
        if raw_id == NO_LOCATION_ID {
            None
        } else {
            Some(LocationId(u32::from(raw_id)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_location_bp_is_o1_and_bounds_safe() {
        let map = MapStaticData::synthetic_mexico_placeholder();
        assert_eq!(map.pick_location_bp(0, 0), Some(LocationId(0)));
        assert_eq!(map.pick_location_bp(9_999, 9_999), Some(LocationId(79)));
        assert_eq!(map.pick_location_bp(10_001, 5_000), None);
        for (s, &cap) in map.state_capital.iter().enumerate() {
            assert_eq!(map.loc_state[cap.0 as usize], StateId(s as u16));
            assert!(!map.graph.is_node_impassable(cap));
        }
    }

    #[test]
    fn astar_avoids_impassables_and_respects_access_predicate() {
        let map = MapStaticData::synthetic_mexico_placeholder();
        let start = LocationId(0);
        let goal = LocationId(79);
        let res = map.graph.find_path(start, goal, |_, _| true);
        assert!(res.is_some(), "Expected valid path across 10x8 grid");
        if let Some(r) = res {
            assert_eq!(r.path.first().copied(), Some(start));
            assert_eq!(r.path.last().copied(), Some(goal));
            for &loc in &r.path {
                assert!(
                    !map.graph.is_node_impassable(loc),
                    "Path crossed impassable location {}",
                    loc.0
                );
            }
            // Repeated query is bit-identical (deterministic tie-breaking).
            let res2 = map.graph.find_path(start, goal, |_, _| true);
            assert_eq!(Some(r), res2);
        }

        // Direct path to an impassable node MUST return None.
        let impassable_loc = LocationId(15); // x=5, y=1 on 10x8
        assert!(map.graph.is_node_impassable(impassable_loc));
        assert_eq!(
            map.graph.find_path(start, impassable_loc, |_, _| true),
            None
        );

        // Blocking column x=2 completely disconnects start (x=0) from goal (x=9).
        let blocked = map.graph.find_path(start, goal, |loc, _| (loc.0 % 10) != 2);
        assert_eq!(blocked, None);
    }

    #[test]
    fn astar_finds_valid_path_across_15000_node_world() {
        let world = MapStaticData::synthetic_world_benchmark();
        assert_eq!(world.location_count, 15_000);
        assert_eq!(world.state_count, 600);
        let mut ws = PathfindWorkspace::with_capacity(world.location_count as usize);
        let start = LocationId(15 * 150 + 12);
        let goal = LocationId(84 * 150 + 137);
        let res = world
            .graph
            .find_path_with_workspace(&mut ws, start, goal, |_, _| true);
        assert!(
            res.is_some(),
            "Expected connected path across 15,000-node world"
        );
        if let Some(r) = res {
            assert!(r.path.len() >= 190);
            for &loc in &r.path {
                assert!(!world.graph.is_node_impassable(loc));
            }
            // Verify ALT landmark heuristic yields exact optimal cost matching unguided Dijkstra.
            let mut no_lm = world.graph.clone();
            no_lm.landmark_dist.clear();
            let baseline = no_lm.find_path(start, goal, |_, _| true);
            assert_eq!(baseline.map(|b| b.total_cost), Some(r.total_cost));
        }
    }
}
