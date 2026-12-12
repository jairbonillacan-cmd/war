//! Fast binary + RON map loader for compiled GIS maps (`data/maps/mexico/`, T-09).
//!
//! Reads `map_meta.ron` + raw little-endian `map_ids.r16ui` and constructs `MapGraphCsr`
//! with precomputed ALT landmarks in `< 20 ms` (well below the `< 80 ms` Polish Gate).

use crate::graph::{MapGraphCsr, BIT_IMPASSABLE, NUM_LANDMARKS};
use crate::{MapStaticData, NO_LOCATION_ID};
use kuro_types::{LocationId, MacroRegionId, StateId, TerrainId};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

const MAX_COMPILED_LOCATIONS: usize = (NO_LOCATION_ID - 1) as usize;

#[derive(Debug, Error)]
pub enum MapLoadError {
    #[error("Failed to read map asset '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to parse map metadata '{path}': {message}")]
    RonParse { path: String, message: String },
    #[error("Invalid compiled map '{path}': {message}")]
    Invalid { path: String, message: String },
}

fn invalid(path: &str, message: impl Into<String>) -> MapLoadError {
    MapLoadError::Invalid {
        path: path.to_string(),
        message: message.into(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct StateMetaEntry {
    pub(crate) id: StateId,
    pub(crate) key: String,
    pub(crate) macro_region_id: MacroRegionId,
    pub(crate) capital_location_id: LocationId,
    pub(crate) centroid_u_bp: u32,
    pub(crate) centroid_v_bp: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct LocationMetaEntry {
    pub(crate) id: LocationId,
    pub(crate) key: String,
    pub(crate) state_id: StateId,
    pub(crate) terrain_id: TerrainId,
    pub(crate) centroid_u_bp: u32,
    pub(crate) centroid_v_bp: u32,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) is_state_capital: bool,
    pub(crate) impassable: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct EdgeMetaEntry {
    pub(crate) a: LocationId,
    pub(crate) b: LocationId,
    pub(crate) cost: u32,
    pub(crate) flags: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct MapMetaFile {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) macro_region_count: u8,
    pub(crate) states: Vec<StateMetaEntry>,
    pub(crate) locations: Vec<LocationMetaEntry>,
    pub(crate) edges: Vec<EdgeMetaEntry>,
}

/// Resolves the compiled Mexico map directory whether run from repo root, `client-godot/`, or `crates/<crate>/`.
pub fn find_mexico_map_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("data").join("maps").join("mexico"),
        PathBuf::from("..").join("data").join("maps").join("mexico"),
        PathBuf::from("..")
            .join("..")
            .join("data")
            .join("maps")
            .join("mexico"),
    ];
    find_compiled_dir_in(&candidates)
}

pub(crate) fn find_compiled_dir_in(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .find(|c| c.join("map_meta.ron").is_file() && c.join("map_ids.r16ui").is_file())
        .cloned()
}

impl MapStaticData {
    /// Loads a compiled GIS map directory (`map_meta.ron` + `map_ids.r16ui`).
    pub fn load_compiled_dir(dir: &Path) -> Result<Self, MapLoadError> {
        let meta_path = dir.join("map_meta.ron");
        let ids_path = dir.join("map_ids.r16ui");
        let meta_path_str = meta_path.display().to_string();
        let ids_path_str = ids_path.display().to_string();

        let meta_raw = fs::read_to_string(&meta_path).map_err(|source| MapLoadError::Io {
            path: meta_path_str.clone(),
            source,
        })?;
        let raw_bytes = fs::read(&ids_path).map_err(|source| MapLoadError::Io {
            path: ids_path_str.clone(),
            source,
        })?;

        Self::from_meta_and_ids(&meta_path_str, &ids_path_str, &meta_raw, &raw_bytes)
    }

    pub(crate) fn from_meta_and_ids(
        meta_path: &str,
        ids_path: &str,
        meta_raw: &str,
        raw_bytes: &[u8],
    ) -> Result<Self, MapLoadError> {
        let meta: MapMetaFile = ron::from_str(meta_raw).map_err(|err| MapLoadError::RonParse {
            path: meta_path.to_string(),
            message: format!(
                "line {}, col {}: {}",
                err.span.start.line, err.span.start.col, err.code
            ),
        })?;
        Self::validate_and_build(meta_path, ids_path, meta, raw_bytes)
    }

    pub(crate) fn validate_and_build(
        meta_path: &str,
        ids_path: &str,
        meta: MapMetaFile,
        raw_bytes: &[u8],
    ) -> Result<Self, MapLoadError> {
        if meta.width == 0 || meta.height == 0 {
            return Err(invalid(
                meta_path,
                "compiled map width and height must be non-zero",
            ));
        }
        let expected_pixels = (meta.width as usize)
            .checked_mul(meta.height as usize)
            .ok_or_else(|| invalid(meta_path, "map dimensions overflow pixel count"))?;
        let expected_bytes = expected_pixels
            .checked_mul(2)
            .ok_or_else(|| invalid(ids_path, "map raster byte size overflow"))?;
        if raw_bytes.len() != expected_bytes {
            return Err(invalid(
                ids_path,
                format!(
                    "expected {expected_bytes} bytes for {}x{} r16ui raster, got {}",
                    meta.width,
                    meta.height,
                    raw_bytes.len()
                ),
            ));
        }

        let loc_count = meta.locations.len();
        let state_count = meta.states.len();
        if loc_count == 0 || state_count == 0 {
            return Err(invalid(
                meta_path,
                "compiled map must contain at least 1 state and 1 location",
            ));
        }
        if loc_count > MAX_COMPILED_LOCATIONS {
            return Err(invalid(
                meta_path,
                format!("location count {loc_count} exceeds maximum {MAX_COMPILED_LOCATIONS}"),
            ));
        }
        if state_count > loc_count {
            return Err(invalid(
                meta_path,
                format!("state count {state_count} exceeds location count {loc_count}"),
            ));
        }
        if meta.macro_region_count == 0 {
            return Err(invalid(
                meta_path,
                "compiled map must have macro_region_count >= 1",
            ));
        }

        let mut ids = Vec::with_capacity(expected_pixels);
        for (px_idx, &chunk) in raw_bytes.as_chunks::<2>().0.iter().enumerate() {
            let raw_id = u16::from_le_bytes(chunk);
            if raw_id != NO_LOCATION_ID && usize::from(raw_id) >= loc_count {
                return Err(invalid(
                    ids_path,
                    format!(
                        "raster pixel {px_idx} has out-of-bounds location id {raw_id} (loc_count={loc_count})"
                    ),
                ));
            }
            ids.push(raw_id);
        }

        let mut loc_seen = vec![false; loc_count];
        let mut loc_state = vec![StateId(0); loc_count];
        let mut loc_terrain = vec![TerrainId(0); loc_count];
        let mut loc_keys = vec![String::new(); loc_count];
        let mut loc_is_capital = vec![false; loc_count];
        let mut loc_centroid_u_bp = vec![0u32; loc_count];
        let mut loc_centroid_v_bp = vec![0u32; loc_count];
        let mut node_x = vec![0i32; loc_count];
        let mut node_y = vec![0i32; loc_count];
        let mut node_flags = vec![0u8; loc_count];

        for loc in &meta.locations {
            let idx = loc.id.0 as usize;
            if idx >= loc_count {
                return Err(invalid(
                    meta_path,
                    format!("location id {idx} out of dense bounds {loc_count}"),
                ));
            }
            if loc_seen[idx] {
                return Err(invalid(meta_path, format!("duplicate location id {idx}")));
            }
            if usize::from(loc.state_id.0) >= state_count {
                return Err(invalid(
                    meta_path,
                    format!(
                        "location {idx} references out-of-bounds state_id {} (state_count={state_count})",
                        loc.state_id.0
                    ),
                ));
            }
            loc_seen[idx] = true;
            loc_state[idx] = loc.state_id;
            loc_terrain[idx] = loc.terrain_id;
            loc_keys[idx] = loc.key.clone();
            loc_is_capital[idx] = loc.is_state_capital;
            loc_centroid_u_bp[idx] = loc.centroid_u_bp;
            loc_centroid_v_bp[idx] = loc.centroid_v_bp;
            node_x[idx] = loc.x;
            node_y[idx] = loc.y;
            if loc.impassable {
                node_flags[idx] |= BIT_IMPASSABLE;
            }
        }

        let mut state_seen = vec![false; state_count];
        let mut state_capital = vec![LocationId(0); state_count];
        let mut state_macro_region = vec![MacroRegionId(0); state_count];
        let mut state_keys = vec![String::new(); state_count];
        let mut state_centroid_u_bp = vec![0u32; state_count];
        let mut state_centroid_v_bp = vec![0u32; state_count];

        for st in &meta.states {
            let idx = st.id.0 as usize;
            if idx >= state_count {
                return Err(invalid(
                    meta_path,
                    format!("state id {idx} out of dense bounds {state_count}"),
                ));
            }
            if state_seen[idx] {
                return Err(invalid(meta_path, format!("duplicate state id {idx}")));
            }
            if st.macro_region_id.0 >= meta.macro_region_count {
                return Err(invalid(
                    meta_path,
                    format!(
                        "state {idx} references out-of-bounds macro_region_id {} (macro_region_count={})",
                        st.macro_region_id.0, meta.macro_region_count
                    ),
                ));
            }
            let cap_idx = st.capital_location_id.0 as usize;
            if cap_idx >= loc_count {
                return Err(invalid(
                    meta_path,
                    format!("state {idx} capital_location_id {cap_idx} out of bounds {loc_count}"),
                ));
            }
            if loc_state[cap_idx] != st.id {
                return Err(invalid(
                    meta_path,
                    format!(
                        "state {idx} capital_location_id {cap_idx} belongs to state {}",
                        loc_state[cap_idx].0
                    ),
                ));
            }
            if (node_flags[cap_idx] & BIT_IMPASSABLE) != 0 {
                return Err(invalid(
                    meta_path,
                    format!("state {idx} capital_location_id {cap_idx} is impassable"),
                ));
            }
            state_seen[idx] = true;
            state_capital[idx] = st.capital_location_id;
            state_macro_region[idx] = st.macro_region_id;
            state_keys[idx] = st.key.clone();
            state_centroid_u_bp[idx] = st.centroid_u_bp;
            state_centroid_v_bp[idx] = st.centroid_v_bp;
        }

        let graph = build_csr_from_edges(
            meta_path,
            loc_count,
            node_x,
            node_y,
            node_flags,
            &meta.edges,
        )?;

        Ok(Self {
            width: meta.width,
            height: meta.height,
            location_count: loc_count as u32,
            state_count: state_count as u16,
            macro_region_count: meta.macro_region_count,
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
        })
    }

    /// Loads compiled `data/maps/mexico/` atomically with its resolved directory and attaches
    /// sibling `../world_mvp/` when present.
    pub fn load_mexico_compiled() -> Result<(PathBuf, Self), MapLoadError> {
        let dir = find_mexico_map_dir().ok_or_else(|| {
            invalid(
                "data/maps/mexico",
                "compiled map directory not found (map_meta.ron + map_ids.r16ui)",
            )
        })?;
        let mut map = Self::load_compiled_dir(&dir)?;
        map.world_overlay =
            crate::world_overlay::load_sibling_world_overlay(&dir, map.location_count)?;
        Ok((dir, map))
    }
}

fn build_csr_from_edges(
    meta_path: &str,
    node_count: usize,
    node_x: Vec<i32>,
    node_y: Vec<i32>,
    node_flags: Vec<u8>,
    edges: &[EdgeMetaEntry],
) -> Result<MapGraphCsr, MapLoadError> {
    let mut adj: Vec<Vec<(LocationId, u32, u8)>> = vec![Vec::new(); node_count];
    let mut min_edge_cost = u32::MAX;

    for e in edges {
        let a = e.a.0 as usize;
        let b = e.b.0 as usize;
        if a >= node_count || b >= node_count {
            return Err(invalid(
                meta_path,
                format!(
                    "edge ({a}, {b}) references out-of-bounds location (loc_count={node_count})"
                ),
            ));
        }
        if a == b {
            return Err(invalid(
                meta_path,
                format!("self-loop edge on location {a}"),
            ));
        }
        let cost = e.cost.max(1);
        let mut flags = e.flags;
        if (node_flags[a] & BIT_IMPASSABLE) != 0 || (node_flags[b] & BIT_IMPASSABLE) != 0 {
            flags |= BIT_IMPASSABLE;
        }
        if (flags & BIT_IMPASSABLE) == 0 {
            min_edge_cost = min_edge_cost.min(cost);
        }
        adj[a].push((e.b, cost, flags));
        adj[b].push((e.a, cost, flags));
    }

    let mut offsets = Vec::with_capacity(node_count + 1);
    let mut neighbors = Vec::with_capacity(edges.len() * 2);
    let mut edge_cost = Vec::with_capacity(edges.len() * 2);
    let mut edge_flags = Vec::with_capacity(edges.len() * 2);

    for (u, list) in adj.iter_mut().enumerate() {
        list.sort_unstable_by_key(|(nb, _, _)| nb.0);
        if let Some(dup) = list.windows(2).find(|w| w[0].0 == w[1].0) {
            return Err(invalid(
                meta_path,
                format!("duplicate edge between locations {u} and {}", dup[0].0 .0),
            ));
        }
        offsets.push(neighbors.len() as u32);
        for &(nb, cost, flags) in list.iter() {
            neighbors.push(nb);
            edge_cost.push(cost);
            edge_flags.push(flags);
        }
    }
    offsets.push(neighbors.len() as u32);

    if min_edge_cost == u32::MAX {
        min_edge_cost = 100;
    }

    let mut graph = MapGraphCsr {
        node_count: node_count as u32,
        min_edge_cost,
        offsets,
        neighbors,
        edge_cost,
        edge_flags,
        node_x,
        node_y,
        node_flags,
        landmark_dist: vec![[u32::MAX; NUM_LANDMARKS]; node_count],
    };
    graph.precompute_landmarks();
    Ok(graph)
}
