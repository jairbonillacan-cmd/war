#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Immutable map static data, CSR spatial graph, binary GIS loader, and A* pathfinding.
//! Shared lock-free via `Arc<MapStaticData>` between `kuro-runtime` and any presentation adapter.

pub mod graph;
pub mod loader;
pub mod pathfind;
#[cfg(test)]
mod proptests;
#[cfg(test)]
mod tests_loader;
#[cfg(test)]
mod tests_loader_validation;
#[cfg(test)]
mod tests_pathfind;
#[cfg(test)]
mod tests_pathfind_edge;
#[cfg(test)]
mod tests_world_overlay;
#[cfg(test)]
mod tests_world_png;
pub mod world_overlay;
pub(crate) mod world_png;

pub use graph::{MapGraphCsr, BIT_IMPASSABLE, BIT_RAIL, BIT_RIVER, BIT_STRAIT};
pub use loader::{find_mexico_map_dir, MapLoadError};
pub use pathfind::{PathResult, PathfindWorkspace};
pub use world_overlay::{
    find_world_map_dir, MexicoInsetBounds, WorldCountryMeta, WorldOverlayData,
};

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
    /// Flat `width * height` location ID buffer (`u16::MAX` = no location / ocean).
    pub ids: Vec<u16>,
    /// Parent `StateId` for each location (`len == location_count`).
    pub loc_state: Vec<StateId>,
    /// Static `TerrainId` for each location (`len == location_count`).
    pub loc_terrain: Vec<TerrainId>,
    /// Localization/identifier keys per location (`len == location_count`).
    pub loc_keys: Vec<String>,
    /// Whether each location is its State's capital (`len == location_count`).
    pub loc_is_capital: Vec<bool>,
    /// Location centroid U coordinate in basis points (`0..=10_000`).
    pub loc_centroid_u_bp: Vec<u32>,
    /// Location centroid V coordinate in basis points (`0..=10_000`).
    pub loc_centroid_v_bp: Vec<u32>,
    /// Capital `LocationId` for each State (`len == state_count`).
    pub state_capital: Vec<LocationId>,
    /// Parent `MacroRegionId` for each State (`len == state_count`).
    pub state_macro_region: Vec<MacroRegionId>,
    /// Localization/identifier keys per State (`len == state_count`).
    pub state_keys: Vec<String>,
    /// State centroid U coordinate in basis points (`0..=10_000`).
    pub state_centroid_u_bp: Vec<u32>,
    /// State centroid V coordinate in basis points (`0..=10_000`).
    pub state_centroid_v_bp: Vec<u32>,
    /// Contiguous CSR adjacency graph for pathfinding and supply propagation.
    pub graph: MapGraphCsr,
    /// Optional global Simple World overlay (`data/maps/world_mvp/`) for the 3D Globe <-> Flat Map.
    pub world_overlay: Option<WorldOverlayData>,
}

impl MapStaticData {
    /// Synthetic 10x8 (`80`-location, `32`-state, `8`-macro-region) Mexico placeholder for headless unit tests.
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
        let mut loc_keys = Vec::with_capacity(n);
        let mut loc_is_capital = Vec::with_capacity(n);
        let mut loc_centroid_u_bp = Vec::with_capacity(n);
        let mut loc_centroid_v_bp = Vec::with_capacity(n);
        let mut state_capital = vec![LocationId(0); sc];
        let mut state_has_capital = vec![false; sc];
        let mut state_centroid_u_bp = vec![5_000u32; sc];
        let mut state_centroid_v_bp = vec![5_000u32; sc];

        let w_denom = width.max(1);
        let h_denom = height.max(1);

        for idx in 0..n {
            ids.push(idx as u16);
            let s_id = ((idx * sc) / n.max(1)).min(sc - 1);
            loc_state.push(StateId(s_id as u16));
            loc_keys.push(format!("loc_synth_{idx}"));

            let x = (idx as u32) % w_denom;
            let y = (idx as u32) / w_denom;
            let u_bp = ((u64::from(x) * 10_000) / u64::from(w_denom)) as u32;
            let v_bp = ((u64::from(y) * 10_000) / u64::from(h_denom)) as u32;
            loc_centroid_u_bp.push(u_bp);
            loc_centroid_v_bp.push(v_bp);

            if graph.is_node_impassable(LocationId(idx as u32)) {
                loc_terrain.push(TerrainId(6));
                loc_is_capital.push(false);
            } else {
                loc_terrain.push(TerrainId((idx % 6) as u8));
                if !state_has_capital[s_id] {
                    state_capital[s_id] = LocationId(idx as u32);
                    state_has_capital[s_id] = true;
                    loc_is_capital.push(true);
                    state_centroid_u_bp[s_id] = u_bp;
                    state_centroid_v_bp[s_id] = v_bp;
                } else {
                    loc_is_capital.push(false);
                }
            }
        }

        let mut state_macro_region = Vec::with_capacity(sc);
        let mut state_keys = Vec::with_capacity(sc);
        for s in 0..sc {
            let m = ((s * mc) / sc).min(mc - 1);
            state_macro_region.push(MacroRegionId(m as u8));
            state_keys.push(format!("state_synth_{s}"));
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
            loc_keys,
            loc_is_capital,
            loc_centroid_u_bp,
            loc_centroid_v_bp,
            state_capital,
            state_macro_region,
            state_keys,
            state_centroid_u_bp,
            state_centroid_v_bp,
            graph,
            world_overlay: None,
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

    /// Total unified LUT entry count (`mexico_location_count + world_countries.len()` -> `280`).
    #[inline]
    pub fn total_location_count(&self) -> usize {
        let base = self.location_count as usize;
        match &self.world_overlay {
            Some(overlay) => base.saturating_add(overlay.countries.len()),
            None => base,
        }
    }

    /// O(1) lookup for a foreign country entry when `id >= mexico_location_count`.
    #[inline]
    pub fn world_country(&self, id: LocationId) -> Option<&WorldCountryMeta> {
        let overlay = self.world_overlay.as_ref()?;
        let base = u32::from(overlay.mexico_inset.base_count);
        let idx = id.0.checked_sub(base)? as usize;
        overlay.countries.get(idx)
    }

    /// Unified O(1) geographic picker in fixed-point hundredths of a degree (`lon_x100`, `lat_x100`).
    /// Wraps longitude across the `±180°` antimeridian, checks the high-detail Mexico inset first
    /// (falling back to `MexicoInsetBounds::default()` even without `world_overlay`), and then
    /// falls back to the `4096x2048` global world raster when present.
    #[inline]
    pub fn pick_location_at_lon_lat_x100(
        &self,
        lon_x100: i32,
        lat_x100: i32,
    ) -> Option<LocationId> {
        let lon = (i64::from(lon_x100) + 18_000).rem_euclid(36_000) - 18_000;
        let lat = i64::from(lat_x100.clamp(-9_000, 9_000));

        let b = self
            .world_overlay
            .as_ref()
            .map_or_else(MexicoInsetBounds::default, |ov| ov.mexico_inset);
        if self.width > 0
            && self.height > 0
            && lon >= i64::from(b.lon_min_x100)
            && lon <= i64::from(b.lon_max_x100)
            && lat >= i64::from(b.lat_min_x100)
            && lat <= i64::from(b.lat_max_x100)
        {
            let lon_span = i64::from(b.lon_max_x100) - i64::from(b.lon_min_x100);
            let lat_span = i64::from(b.lat_max_x100) - i64::from(b.lat_min_x100);
            if lon_span > 0 && lat_span > 0 {
                let mx = (((lon - i64::from(b.lon_min_x100)) * i64::from(self.width)) / lon_span)
                    .clamp(0, i64::from(self.width - 1)) as usize;
                let my = (((i64::from(b.lat_max_x100) - lat) * i64::from(self.height)) / lat_span)
                    .clamp(0, i64::from(self.height - 1)) as usize;
                let idx = my.checked_mul(self.width as usize)?.checked_add(mx)?;
                if let Some(&mex_id) = self.ids.get(idx) {
                    if mex_id != NO_LOCATION_ID {
                        return Some(LocationId(u32::from(mex_id)));
                    }
                }
            }
        }

        let overlay = self.world_overlay.as_ref()?;
        if overlay.width == 0 || overlay.height == 0 {
            return None;
        }
        let wx = (((lon + 18_000) * i64::from(overlay.width)) / 36_000)
            .clamp(0, i64::from(overlay.width - 1)) as usize;
        let wy = (((9_000 - lat) * i64::from(overlay.height)) / 18_000)
            .clamp(0, i64::from(overlay.height - 1)) as usize;
        let w_idx = wy.checked_mul(overlay.width as usize)?.checked_add(wx)?;
        let raw_id = *overlay.world_ids_raster.get(w_idx)?;
        if raw_id == NO_LOCATION_ID {
            None
        } else {
            Some(LocationId(u32::from(raw_id)))
        }
    }

    /// Looks up a `StateId` by its declarative `.ron` key (`O(states)` on 32 states).
    pub fn find_state_by_key(&self, key: &str) -> Option<StateId> {
        self.state_keys
            .iter()
            .position(|k| k == key)
            .map(|idx| StateId(idx as u16))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::path::PathBuf;
    use std::time::Instant;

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
    fn compiled_mexico_map_loads_fast_connects_all_32_states_and_picks_real_cities() {
        let map_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data")
            .join("maps")
            .join("mexico");

        let t0 = Instant::now();
        let res = MapStaticData::load_compiled_dir(&map_dir);
        let load_ms = t0.elapsed().as_millis();
        assert!(res.is_ok(), "Failed to load compiled Mexico map: {res:?}");
        #[cfg(debug_assertions)]
        const MAX_LOAD_MS: u128 = 250;
        #[cfg(not(debug_assertions))]
        const MAX_LOAD_MS: u128 = 120;
        assert!(
            load_ms < MAX_LOAD_MS,
            "T-09 Polish Gate exceeded: map loaded in {load_ms} ms (limit < {MAX_LOAD_MS} ms)"
        );

        if let Ok(map) = res {
            assert_eq!(map.state_count, 32);
            assert_eq!(map.location_count, 84);
            assert_eq!(map.macro_region_count, 8);

            // All 32 states have valid non-impassable capitals belonging to their state.
            for (s, &cap) in map.state_capital.iter().enumerate() {
                assert_eq!(map.loc_state[cap.0 as usize], StateId(s as u16));
                assert!(!map.graph.is_node_impassable(cap));
            }

            // 100% BFS connectivity across all 80 playable land locations.
            let mut visited = vec![false; map.location_count as usize];
            let mut q = VecDeque::new();
            visited[0] = true;
            q.push_back(LocationId(0));
            while let Some(u) = q.pop_front() {
                for edge_idx in map.graph.neighbor_range(u) {
                    if (map.graph.edge_flags[edge_idx] & BIT_IMPASSABLE) != 0 {
                        continue;
                    }
                    let v = map.graph.neighbors[edge_idx];
                    let vi = v.0 as usize;
                    if !visited[vi] && !map.graph.is_node_impassable(v) {
                        visited[vi] = true;
                        q.push_back(v);
                    }
                }
            }
            let playable_visited = visited.iter().take(80).filter(|&&v| v).count();
            assert_eq!(
                playable_visited, 80,
                "Playable Mexico graph is not 100% connected"
            );

            // Picking real Mexican city UVs hits their exact expected locations.
            let city_checks = [
                (6_053u32, 7_142u32, "loc_cdmx"),
                (5_684, 3_853, "loc_monterrey"),
                (4_734, 6_489, "loc_guadalajara"),
                (6_991, 7_279, "loc_veracruz"),
                (9_025, 6_332, "loc_merida"),
                (459, 258, "loc_tijuana"),
            ];
            for (u_bp, v_bp, expected_key) in city_checks {
                let picked = map.pick_location_bp(u_bp, v_bp);
                assert!(picked.is_some(), "Expected land pick for {expected_key}");
                if let Some(loc) = picked {
                    assert_eq!(map.loc_keys[loc.0 as usize], expected_key);
                }
            }
            // Open Pacific Ocean returns None.
            assert_eq!(map.pick_location_bp(2_000, 8_000), None);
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
            let res2 = map.graph.find_path(start, goal, |_, _| true);
            assert_eq!(Some(r), res2);
        }

        let impassable_loc = LocationId(15);
        assert!(map.graph.is_node_impassable(impassable_loc));
        assert_eq!(
            map.graph.find_path(start, impassable_loc, |_, _| true),
            None
        );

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
            let mut no_lm = world.graph.clone();
            no_lm.landmark_dist.clear();
            let baseline = no_lm.find_path(start, goal, |_, _| true);
            assert_eq!(baseline.map(|b| b.total_cost), Some(r.total_cost));
        }
    }
}
