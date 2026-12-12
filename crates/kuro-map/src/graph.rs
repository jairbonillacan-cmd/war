//! Contiguous Compressed Sparse Row (CSR) spatial adjacency graph for Kuro Engine (`T-06`).

use kuro_types::LocationId;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Range;

/// Number of precomputed ALT landmarks (`4` corners) for tight, admissible A* heuristics.
pub const NUM_LANDMARKS: usize = 4;

/// Edge or node cannot be traversed by any land unit (e.g., Sierra Madre high ridges).
pub const BIT_IMPASSABLE: u8 = 1 << 0;
/// Edge crosses a major river (movement and combat modifier).
pub const BIT_RIVER: u8 = 1 << 1;
/// Edge follows a strategic rail corridor (reduced movement cost and bonus supply reach).
pub const BIT_RAIL: u8 = 1 << 2;
/// Edge crosses a sea strait (reserved for `v0.2` Sea of Cortez crossings).
pub const BIT_STRAIT: u8 = 1 << 3;

/// Cache-friendly CSR adjacency graph shared immutably via `Arc<MapStaticData>`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapGraphCsr {
    pub node_count: u32,
    /// Minimum non-impassable edge cost across the graph (guarantees admissible A* heuristic).
    pub min_edge_cost: u32,
    /// CSR row offsets (`len == node_count + 1`).
    pub offsets: Vec<u32>,
    /// Flat neighbor IDs indexed by `offsets[u]..offsets[u + 1]`.
    pub neighbors: Vec<LocationId>,
    /// Flat movement cost per directed edge (`>= 1`).
    pub edge_cost: Vec<u32>,
    /// Flat edge bitmask (`BIT_IMPASSABLE | BIT_RIVER | BIT_RAIL | BIT_STRAIT`).
    pub edge_flags: Vec<u8>,
    /// Integer X coordinate per node for deterministic A* heuristics.
    pub node_x: Vec<i32>,
    /// Integer Y coordinate per node for deterministic A* heuristics.
    pub node_y: Vec<i32>,
    /// Static node bitmask (`BIT_IMPASSABLE` for impassable barriers).
    pub node_flags: Vec<u8>,
    /// Precomputed shortest-path distances from `NUM_LANDMARKS` fixed nodes (ALT triangle-inequality heuristic).
    pub landmark_dist: Vec<[u32; NUM_LANDMARKS]>,
}

impl MapGraphCsr {
    #[inline]
    pub fn neighbor_range(&self, loc: LocationId) -> Range<usize> {
        let idx = loc.0 as usize;
        if idx + 1 >= self.offsets.len() {
            return 0..0;
        }
        (self.offsets[idx] as usize)..(self.offsets[idx + 1] as usize)
    }

    #[inline]
    pub fn is_node_impassable(&self, loc: LocationId) -> bool {
        self.node_flags
            .get(loc.0 as usize)
            .is_some_and(|&flags| (flags & BIT_IMPASSABLE) != 0)
    }

    #[inline]
    pub fn edge_count(&self) -> usize {
        self.neighbors.len()
    }

    /// Builds a deterministic 4-neighbor CSR grid with impassable mountain barriers,
    /// river crossings, and strategic rail corridors for testing and benchmarking.
    pub fn build_synthetic_grid(width: u32, height: u32) -> Self {
        let node_count = width.saturating_mul(height);
        let n = node_count as usize;
        let mut node_x = Vec::with_capacity(n);
        let mut node_y = Vec::with_capacity(n);
        let mut node_flags = vec![0u8; n];

        for y in 0..height {
            for x in 0..width {
                node_x.push(x as i32);
                node_y.push(y as i32);
                let idx = (y * width + x) as usize;
                if is_synthetic_ridge(x, y, width, height) {
                    node_flags[idx] |= BIT_IMPASSABLE;
                }
            }
        }

        let mut offsets = Vec::with_capacity(n + 1);
        let mut neighbors = Vec::with_capacity(n * 4);
        let mut edge_cost = Vec::with_capacity(n * 4);
        let mut edge_flags = Vec::with_capacity(n * 4);
        let mut min_edge_cost = u32::MAX;

        let rail_row = height / 2;
        let river_col = width / 3;

        for y in 0..height {
            for x in 0..width {
                offsets.push(neighbors.len() as u32);
                let u_idx = (y * width + x) as usize;
                let u_impass = (node_flags[u_idx] & BIT_IMPASSABLE) != 0;

                // Deterministic cardinal neighbor order: Right, Down, Left, Up.
                let candidates = [
                    (x.checked_add(1).filter(|&nx| nx < width), Some(y)),
                    (Some(x), y.checked_add(1).filter(|&ny| ny < height)),
                    (x.checked_sub(1), Some(y)),
                    (Some(x), y.checked_sub(1)),
                ];

                for (nx_opt, ny_opt) in candidates {
                    let (Some(nx), Some(ny)) = (nx_opt, ny_opt) else {
                        continue;
                    };
                    let v_idx = (ny * width + nx) as usize;
                    let v_impass = (node_flags[v_idx] & BIT_IMPASSABLE) != 0;

                    let mut flags: u8 = 0;
                    let mut cost: u32 = 100;

                    if u_impass || v_impass {
                        flags |= BIT_IMPASSABLE;
                        cost = 10_000;
                    } else {
                        if y == rail_row && ny == rail_row {
                            flags |= BIT_RAIL;
                            cost = 85;
                        }
                        if (x == river_col && nx == river_col + 1)
                            || (nx == river_col && x == river_col + 1)
                        {
                            flags |= BIT_RIVER;
                            cost = cost.saturating_add(40);
                        }
                        if cost < min_edge_cost {
                            min_edge_cost = cost;
                        }
                    }

                    neighbors.push(LocationId(v_idx as u32));
                    edge_cost.push(cost);
                    edge_flags.push(flags);
                }
            }
        }
        offsets.push(neighbors.len() as u32);

        if min_edge_cost == u32::MAX {
            min_edge_cost = 100;
        }

        let mut graph = Self {
            node_count,
            min_edge_cost,
            offsets,
            neighbors,
            edge_cost,
            edge_flags,
            node_x,
            node_y,
            node_flags,
            landmark_dist: vec![[u32::MAX; NUM_LANDMARKS]; n],
        };
        graph.precompute_landmarks();
        graph
    }

    /// Precomputes exact base-graph distances from `NUM_LANDMARKS` farthest-point landmarks so A*
    /// gets a tight, mathematically admissible triangle-inequality heuristic on any undirected graph.
    pub fn precompute_landmarks(&mut self) {
        let n = self.node_count as usize;
        if n == 0 {
            return;
        }
        self.landmark_dist.resize(n, [u32::MAX; NUM_LANDMARKS]);
        self.landmark_dist.fill([u32::MAX; NUM_LANDMARKS]);

        // Deterministic NW extreme passable node as the first landmark seed.
        let mut first_seed = None;
        let mut best_nw = i64::MIN;
        for i in 0..n {
            if (self.node_flags[i] & BIT_IMPASSABLE) != 0 {
                continue;
            }
            let score = -i64::from(self.node_x[i]) - i64::from(self.node_y[i]);
            if score > best_nw {
                best_nw = score;
                first_seed = Some(i as u32);
            }
        }
        let Some(first_seed) = first_seed else {
            return;
        };

        let mut is_seed = vec![false; n];
        let mut min_to_landmarks = vec![u32::MAX; n];
        let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();

        for k in 0..NUM_LANDMARKS {
            let seed = if k == 0 {
                first_seed
            } else {
                let mut best_reachable: Option<(u32, u32)> = None;
                let mut fallback_unseeded: Option<u32> = None;
                for i in 0..n {
                    if (self.node_flags[i] & BIT_IMPASSABLE) != 0 || is_seed[i] {
                        continue;
                    }
                    if fallback_unseeded.is_none() {
                        fallback_unseeded = Some(i as u32);
                    }
                    let d = min_to_landmarks[i];
                    if d != u32::MAX && best_reachable.is_none_or(|(best_d, _)| d > best_d) {
                        best_reachable = Some((d, i as u32));
                    }
                }
                match best_reachable.map(|(_, idx)| idx).or(fallback_unseeded) {
                    Some(s) => s,
                    None => break,
                }
            };

            is_seed[seed as usize] = true;
            heap.clear();
            self.landmark_dist[seed as usize][k] = 0;
            heap.push(Reverse((0, seed)));

            while let Some(Reverse((dist_u, u_raw))) = heap.pop() {
                let u = u_raw as usize;
                if dist_u > self.landmark_dist[u][k] {
                    continue;
                }
                let range = self.neighbor_range(LocationId(u_raw));
                for edge_idx in range {
                    if (self.edge_flags[edge_idx] & BIT_IMPASSABLE) != 0 {
                        continue;
                    }
                    let v = self.neighbors[edge_idx].0 as usize;
                    if (self.node_flags[v] & BIT_IMPASSABLE) != 0 {
                        continue;
                    }
                    let next_d = dist_u.saturating_add(self.edge_cost[edge_idx]);
                    if next_d < self.landmark_dist[v][k] {
                        self.landmark_dist[v][k] = next_d;
                        heap.push(Reverse((next_d, v as u32)));
                    }
                }
            }

            for i in 0..n {
                let d = self.landmark_dist[i][k];
                if d < min_to_landmarks[i] {
                    min_to_landmarks[i] = d;
                }
            }
        }
    }
}

/// Deterministic mountain ridge pattern with navigable mountain passes (leaves `(0,0)` and
/// `(w-1,h-1)` connected while forcing A* to detour around impassable cells).
fn is_synthetic_ridge(x: u32, y: u32, width: u32, height: u32) -> bool {
    if width < 6 || height < 6 {
        return false;
    }
    // Never block corners or the central rail pass row.
    if (x == 0 && y == 0) || (x + 1 == width && y + 1 == height) || y == height / 2 {
        return false;
    }
    if width == 10 && height == 8 {
        // 4 Sierra Madre impassable ridges on the 10x8 MVP grid.
        return x == 5 && (y == 1 || y == 2 || y == 5 || y == 6);
    }
    // For larger synthetic worlds (e.g. 150x100), place sparse mountain ridges with passes.
    let ridge_col = width / 2;
    x == ridge_col && y > 2 && y + 3 < height && !y.is_multiple_of(12)
}
