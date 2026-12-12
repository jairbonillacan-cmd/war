//! Deterministic integer A* pathfinding over `MapGraphCsr` (`T-06`).
//!
//! Zero `HashMap` usage, zero floating-point arithmetic, packed 16-byte `NodeState` entries
//! for cache locality, and admissible ALT landmark heuristics for `< 0.2 ms` 15k-node queries.

use crate::graph::{MapGraphCsr, BIT_IMPASSABLE, NUM_LANDMARKS};
use kuro_types::LocationId;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Result of a deterministic shortest-path query on `MapGraphCsr`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PathResult {
    pub path: Vec<LocationId>,
    pub total_cost: u32,
}

#[derive(Copy, Clone, Debug, Default)]
struct NodeState {
    seen_gen: u32,
    closed_gen: u32,
    g_score: u32,
    came_from: u32,
}

/// Reusable scratch buffers for zero-allocation A* queries using generation stamping.
#[derive(Clone, Debug, Default)]
pub struct PathfindWorkspace {
    generation: u32,
    nodes: Vec<NodeState>,
    open: BinaryHeap<Reverse<(u32, u32, u32)>>,
}

impl PathfindWorkspace {
    pub fn with_capacity(node_count: usize) -> Self {
        Self {
            generation: 0,
            nodes: vec![NodeState::default(); node_count],
            open: BinaryHeap::with_capacity(node_count.min(1024)),
        }
    }

    fn prepare(&mut self, node_count: usize) -> u32 {
        if self.nodes.len() < node_count {
            self.nodes.resize(node_count, NodeState::default());
        }
        self.open.clear();
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.nodes.fill(NodeState::default());
            self.generation = 1;
        }
        self.generation
    }
}

impl MapGraphCsr {
    /// Finds a deterministic shortest path allocating a one-shot workspace.
    pub fn find_path<F>(
        &self,
        start: LocationId,
        goal: LocationId,
        can_enter: F,
    ) -> Option<PathResult>
    where
        F: Fn(LocationId, u8) -> bool,
    {
        let mut ws = PathfindWorkspace::with_capacity(self.node_count as usize);
        self.find_path_with_workspace(&mut ws, start, goal, can_enter)
    }

    /// Finds a deterministic shortest path using a reusable `PathfindWorkspace`.
    /// Impassable edges and nodes (`BIT_IMPASSABLE`) are ALWAYS blocked regardless of `can_enter`.
    pub fn find_path_with_workspace<F>(
        &self,
        ws: &mut PathfindWorkspace,
        start: LocationId,
        goal: LocationId,
        can_enter: F,
    ) -> Option<PathResult>
    where
        F: Fn(LocationId, u8) -> bool,
    {
        let n = self.node_count as usize;
        let s = start.0 as usize;
        let g = goal.0 as usize;
        if s >= n || g >= n {
            return None;
        }
        if self.is_node_impassable(start) || self.is_node_impassable(goal) {
            return None;
        }
        if s == g {
            return Some(PathResult {
                path: vec![start],
                total_cost: 0,
            });
        }
        if !can_enter(goal, 0) {
            return None;
        }

        let gen = ws.prepare(n);
        let goal_x = self.node_x[g];
        let goal_y = self.node_y[g];
        let goal_lm = self
            .landmark_dist
            .get(g)
            .copied()
            .unwrap_or([u32::MAX; NUM_LANDMARKS]);

        let h_start = self.admissible_heuristic(s, goal_x, goal_y, goal_lm);

        ws.nodes[s] = NodeState {
            seen_gen: gen,
            closed_gen: 0,
            g_score: 0,
            came_from: u32::MAX,
        };
        ws.open.push(Reverse((h_start, h_start, start.0)));

        while let Some(Reverse((_f, _h, u_raw))) = ws.open.pop() {
            let u = u_raw as usize;
            if ws.nodes[u].closed_gen == gen {
                continue;
            }
            ws.nodes[u].closed_gen = gen;

            if u == g {
                let total_cost = ws.nodes[g].g_score;
                let mut rev_path = Vec::new();
                let mut cur = g as u32;
                while cur != u32::MAX {
                    rev_path.push(LocationId(cur));
                    if cur == start.0 {
                        break;
                    }
                    cur = ws.nodes[cur as usize].came_from;
                }
                rev_path.reverse();
                return Some(PathResult {
                    path: rev_path,
                    total_cost,
                });
            }

            let base_g = ws.nodes[u].g_score;
            let range = self.neighbor_range(LocationId(u_raw));
            for edge_idx in range {
                let flags = self.edge_flags[edge_idx];
                if (flags & BIT_IMPASSABLE) != 0 {
                    continue;
                }
                let next = self.neighbors[edge_idx];
                let v = next.0 as usize;
                let node_v = &mut ws.nodes[v];
                if node_v.closed_gen == gen || (self.node_flags[v] & BIT_IMPASSABLE) != 0 {
                    continue;
                }
                if !can_enter(next, flags) {
                    continue;
                }

                let tentative_g = base_g.saturating_add(self.edge_cost[edge_idx]);
                if node_v.seen_gen != gen || tentative_g < node_v.g_score {
                    node_v.seen_gen = gen;
                    node_v.g_score = tentative_g;
                    node_v.came_from = u_raw;
                    let h = self.admissible_heuristic(v, goal_x, goal_y, goal_lm);
                    let f = tentative_g.saturating_add(h);
                    ws.open.push(Reverse((f, h, next.0)));
                }
            }
        }

        None
    }

    #[inline]
    fn admissible_heuristic(
        &self,
        node_idx: usize,
        goal_x: i32,
        goal_y: i32,
        goal_lm: [u32; NUM_LANDMARKS],
    ) -> u32 {
        let dx = self.node_x[node_idx].abs_diff(goal_x);
        let dy = self.node_y[node_idx].abs_diff(goal_y);
        let mut h = dx.saturating_add(dy).saturating_mul(self.min_edge_cost);

        if let Some(node_lm) = self.landmark_dist.get(node_idx) {
            for k in 0..NUM_LANDMARKS {
                let du = node_lm[k];
                let dg = goal_lm[k];
                if du != u32::MAX && dg != u32::MAX {
                    let diff = du.abs_diff(dg);
                    if diff > h {
                        h = diff;
                    }
                }
            }
        }
        h
    }
}
