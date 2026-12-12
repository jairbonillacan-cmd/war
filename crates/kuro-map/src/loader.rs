//! Fast binary + RON map loader for compiled GIS maps (`data/maps/mexico/`, T-09).
//!
//! Reads `map_meta.ron` + raw little-endian `map_ids.r16ui` and constructs `MapGraphCsr`
//! with precomputed ALT landmarks in `< 20 ms` (well below the `< 80 ms` Polish Gate).

use crate::graph::{MapGraphCsr, BIT_IMPASSABLE, NUM_LANDMARKS};
use crate::MapStaticData;
use kuro_types::{LocationId, MacroRegionId, StateId, TerrainId};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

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

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StateMetaEntry {
    id: StateId,
    key: String,
    macro_region_id: MacroRegionId,
    capital_location_id: LocationId,
    centroid_u_bp: u32,
    centroid_v_bp: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct LocationMetaEntry {
    id: LocationId,
    key: String,
    state_id: StateId,
    terrain_id: TerrainId,
    centroid_u_bp: u32,
    centroid_v_bp: u32,
    x: i32,
    y: i32,
    is_state_capital: bool,
    impassable: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct EdgeMetaEntry {
    a: LocationId,
    b: LocationId,
    cost: u32,
    flags: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MapMetaFile {
    width: u32,
    height: u32,
    macro_region_count: u8,
    states: Vec<StateMetaEntry>,
    locations: Vec<LocationMetaEntry>,
    edges: Vec<EdgeMetaEntry>,
}

/// Resolves the compiled Mexico map directory whether run from repo root or `client-godot/`.
pub fn find_mexico_map_dir() -> Option<PathBuf> {
    [
        PathBuf::from("data").join("maps").join("mexico"),
        PathBuf::from("..").join("data").join("maps").join("mexico"),
    ]
    .into_iter()
    .find(|c| c.join("map_meta.ron").is_file() && c.join("map_ids.r16ui").is_file())
}

impl MapStaticData {
    /// Loads a compiled GIS map directory (`map_meta.ron` + `map_ids.r16ui`).
    pub fn load_compiled_dir(dir: &Path) -> Result<Self, MapLoadError> {
        let meta_path = dir.join("map_meta.ron");
        let ids_path = dir.join("map_ids.r16ui");

        let meta_raw = fs::read_to_string(&meta_path).map_err(|source| MapLoadError::Io {
            path: meta_path.display().to_string(),
            source,
        })?;
        let meta: MapMetaFile = ron::from_str(&meta_raw).map_err(|err| MapLoadError::RonParse {
            path: meta_path.display().to_string(),
            message: format!(
                "line {}, col {}: {}",
                err.span.start.line, err.span.start.col, err.code
            ),
        })?;

        let raw_bytes = fs::read(&ids_path).map_err(|source| MapLoadError::Io {
            path: ids_path.display().to_string(),
            source,
        })?;

        let expected_pixels = (meta.width as usize).saturating_mul(meta.height as usize);
        if raw_bytes.len() != expected_pixels.saturating_mul(2) {
            return Err(MapLoadError::Invalid {
                path: ids_path.display().to_string(),
                message: format!(
                    "expected {} bytes for {}x{} r16ui raster, got {}",
                    expected_pixels * 2,
                    meta.width,
                    meta.height,
                    raw_bytes.len()
                ),
            });
        }

        let mut ids = Vec::with_capacity(expected_pixels);
        for &chunk in raw_bytes.as_chunks::<2>().0 {
            ids.push(u16::from_le_bytes(chunk));
        }

        let loc_count = meta.locations.len();
        let state_count = meta.states.len();
        if loc_count == 0 || state_count == 0 {
            return Err(MapLoadError::Invalid {
                path: meta_path.display().to_string(),
                message: "compiled map must contain at least 1 state and 1 location".to_string(),
            });
        }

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
                return Err(MapLoadError::Invalid {
                    path: meta_path.display().to_string(),
                    message: format!("location id {} out of dense bounds {}", idx, loc_count),
                });
            }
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

        let mut state_capital = vec![LocationId(0); state_count];
        let mut state_macro_region = vec![MacroRegionId(0); state_count];
        let mut state_keys = vec![String::new(); state_count];
        let mut state_centroid_u_bp = vec![0u32; state_count];
        let mut state_centroid_v_bp = vec![0u32; state_count];

        for st in &meta.states {
            let idx = st.id.0 as usize;
            if idx >= state_count {
                return Err(MapLoadError::Invalid {
                    path: meta_path.display().to_string(),
                    message: format!("state id {} out of dense bounds {}", idx, state_count),
                });
            }
            state_capital[idx] = st.capital_location_id;
            state_macro_region[idx] = st.macro_region_id;
            state_keys[idx] = st.key.clone();
            state_centroid_u_bp[idx] = st.centroid_u_bp;
            state_centroid_v_bp[idx] = st.centroid_v_bp;
        }

        let graph = build_csr_from_edges(loc_count, node_x, node_y, node_flags, &meta.edges);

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
        })
    }

    /// Loads compiled `data/maps/mexico/` if available, falling back to the synthetic placeholder.
    pub fn load_mexico_or_synthetic() -> Self {
        if let Some(dir) = find_mexico_map_dir() {
            if let Ok(map) = Self::load_compiled_dir(&dir) {
                return map;
            }
        }
        Self::synthetic_mexico_placeholder()
    }
}

fn build_csr_from_edges(
    node_count: usize,
    node_x: Vec<i32>,
    node_y: Vec<i32>,
    node_flags: Vec<u8>,
    edges: &[EdgeMetaEntry],
) -> MapGraphCsr {
    let mut adj: Vec<Vec<(LocationId, u32, u8)>> = vec![Vec::new(); node_count];
    let mut min_edge_cost = u32::MAX;

    for e in edges {
        let a = e.a.0 as usize;
        let b = e.b.0 as usize;
        if a >= node_count || b >= node_count || a == b {
            continue;
        }
        let cost = e.cost.max(1);
        if (e.flags & BIT_IMPASSABLE) == 0 && cost < min_edge_cost {
            min_edge_cost = cost;
        }
        adj[a].push((e.b, cost, e.flags));
        adj[b].push((e.a, cost, e.flags));
    }

    let mut offsets = Vec::with_capacity(node_count + 1);
    let mut neighbors = Vec::with_capacity(edges.len() * 2);
    let mut edge_cost = Vec::with_capacity(edges.len() * 2);
    let mut edge_flags = Vec::with_capacity(edges.len() * 2);

    for list in &mut adj {
        list.sort_unstable_by_key(|(nb, _, _)| nb.0);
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
    graph
}
