use crate::graph::{MapGraphCsr, BIT_IMPASSABLE, BIT_RAIL};
use crate::{MapStaticData, PathfindWorkspace};
use kuro_types::LocationId;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::path::PathBuf;

/// Exact reference Dijkstra (h = 0) from `start` over `graph` filtered by `can_enter`.
/// Returns `dist[v] == u32::MAX` when `v` is unreachable.
pub(crate) fn reference_dijkstra<F>(
    graph: &MapGraphCsr,
    start: LocationId,
    can_enter: F,
) -> Vec<u32>
where
    F: Fn(LocationId, u8) -> bool,
{
    let n = graph.node_count as usize;
    let mut dist = vec![u32::MAX; n];
    let s = start.0 as usize;
    if s >= n || graph.is_node_impassable(start) {
        return dist;
    }

    let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    dist[s] = 0;
    heap.push(Reverse((0, start.0)));

    while let Some(Reverse((d, u_raw))) = heap.pop() {
        let u = u_raw as usize;
        if d > dist[u] {
            continue;
        }
        for edge_idx in graph.neighbor_range(LocationId(u_raw)) {
            let flags = graph.edge_flags[edge_idx];
            if (flags & BIT_IMPASSABLE) != 0 {
                continue;
            }
            let next = graph.neighbors[edge_idx];
            let v = next.0 as usize;
            if graph.is_node_impassable(next) || !can_enter(next, flags) {
                continue;
            }
            let nd = d.saturating_add(graph.edge_cost[edge_idx]);
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, next.0)));
            }
        }
    }
    dist
}

/// Verifies that a returned `PathResult` is a valid walk in `graph` whose edge costs sum to `total_cost`.
pub(crate) fn assert_valid_path<F>(
    graph: &MapGraphCsr,
    start: LocationId,
    goal: LocationId,
    can_enter: F,
    path: &[LocationId],
    total_cost: u32,
) where
    F: Fn(LocationId, u8) -> bool,
{
    assert_eq!(path.first().copied(), Some(start));
    assert_eq!(path.last().copied(), Some(goal));
    assert!(!graph.is_node_impassable(start));
    assert!(!graph.is_node_impassable(goal));

    let mut sum = 0u32;
    for pair in path.windows(2) {
        let u = pair[0];
        let v = pair[1];
        assert!(!graph.is_node_impassable(v));
        let mut best_step = None;
        for edge_idx in graph.neighbor_range(u) {
            let flags = graph.edge_flags[edge_idx];
            if graph.neighbors[edge_idx] == v
                && (flags & BIT_IMPASSABLE) == 0
                && can_enter(v, flags)
            {
                let c = graph.edge_cost[edge_idx];
                best_step = Some(best_step.map_or(c, |prev: u32| prev.min(c)));
            }
        }
        let Some(step_cost) = best_step else {
            panic!("invalid step {:?} -> {:?} in path", u, v);
        };
        sum = sum.saturating_add(step_cost);
    }
    assert_eq!(sum, total_cost);
}

pub(crate) fn compiled_mexico_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data")
        .join("maps")
        .join("mexico")
}

#[test]
fn r01_astar_matches_exact_dijkstra_on_all_compiled_mexico_playable_pairs() {
    let Ok(map) = MapStaticData::load_compiled_dir(&compiled_mexico_dir()) else {
        panic!("compiled Mexico map failed to load");
    };
    let playable: Vec<LocationId> = (0..map.location_count)
        .map(LocationId)
        .filter(|&loc| !map.graph.is_node_impassable(loc))
        .collect();
    assert!(!playable.is_empty());

    let mut ws = PathfindWorkspace::with_capacity(map.location_count as usize);
    let mut suboptimal = 0usize;
    let mut worst_excess = 0u32;

    for &start in &playable {
        let exact = reference_dijkstra(&map.graph, start, |_, _| true);
        for &goal in &playable {
            let expected = exact[goal.0 as usize];
            let res = map
                .graph
                .find_path_with_workspace(&mut ws, start, goal, |_, _| true);
            if expected == u32::MAX {
                assert!(
                    res.is_none(),
                    "expected None for unreachable {start:?}->{goal:?}"
                );
            } else {
                let Some(found) = res else {
                    panic!("expected path for {start:?}->{goal:?} (dijkstra cost {expected})");
                };
                assert_valid_path(
                    &map.graph,
                    start,
                    goal,
                    |_, _| true,
                    &found.path,
                    found.total_cost,
                );
                if found.total_cost != expected {
                    suboptimal += 1;
                    worst_excess = worst_excess.max(found.total_cost.saturating_sub(expected));
                }
            }
        }
    }

    assert_eq!(
        suboptimal, 0,
        "R-01: {suboptimal} suboptimal ordered pairs on compiled Mexico (worst excess +{worst_excess})"
    );
}

#[test]
fn r01_astar_matches_exact_dijkstra_on_synthetic_world_benchmark_sample() {
    let world = MapStaticData::synthetic_world_benchmark();
    let sample_coords: [(u32, u32); 8] = [
        (0, 0),
        (149, 99),
        (12, 15),
        (137, 84),
        (74, 50),
        (76, 50),
        (25, 88),
        (120, 10),
    ];
    let nodes: Vec<LocationId> = sample_coords
        .into_iter()
        .map(|(x, y)| LocationId(y * world.width + x))
        .filter(|&loc| !world.graph.is_node_impassable(loc))
        .collect();
    assert!(nodes.len() >= 6);

    let mut ws = PathfindWorkspace::with_capacity(world.location_count as usize);
    for &start in &nodes {
        let exact = reference_dijkstra(&world.graph, start, |_, _| true);
        for &goal in &nodes {
            let expected = exact[goal.0 as usize];
            let res = world
                .graph
                .find_path_with_workspace(&mut ws, start, goal, |_, _| true);
            assert_ne!(expected, u32::MAX);
            let Some(found) = res else {
                panic!("expected path on 15k world {start:?}->{goal:?}");
            };
            assert_valid_path(
                &world.graph,
                start,
                goal,
                |_, _| true,
                &found.path,
                found.total_cost,
            );
            assert_eq!(
                found.total_cost, expected,
                "15k world cost mismatch for {start:?}->{goal:?}"
            );
        }
    }
}

#[test]
fn r05_rail_only_predicate_finds_path_on_synthetic_grid_and_compiled_mexico() {
    let synth = MapStaticData::synthetic_mexico_placeholder();
    let rail_row = synth.height / 2;
    let rail_start = LocationId(rail_row * synth.width);
    let rail_goal = LocationId(rail_row * synth.width + (synth.width - 1));
    let rail_only = |_: LocationId, flags: u8| (flags & BIT_RAIL) != 0;

    let synth_exact = reference_dijkstra(&synth.graph, rail_start, rail_only)[rail_goal.0 as usize];
    assert_ne!(synth_exact, u32::MAX);
    let Some(synth_path) = synth.graph.find_path(rail_start, rail_goal, rail_only) else {
        panic!("R-05: rail-only predicate failed on synthetic rail corridor");
    };
    assert_valid_path(
        &synth.graph,
        rail_start,
        rail_goal,
        rail_only,
        &synth_path.path,
        synth_path.total_cost,
    );
    assert_eq!(synth_path.total_cost, synth_exact);

    let Ok(mexico) = MapStaticData::load_compiled_dir(&compiled_mexico_dir()) else {
        panic!("compiled Mexico map failed to load");
    };
    let mut rail_pairs_tested = 0usize;
    let mut multi_hop_tested = 0usize;
    for s_idx in 0..mexico.location_count {
        let start = LocationId(s_idx);
        if mexico.graph.is_node_impassable(start) {
            continue;
        }
        let exact = reference_dijkstra(&mexico.graph, start, rail_only);
        for g_idx in 0..mexico.location_count {
            if g_idx == s_idx || exact[g_idx as usize] == u32::MAX {
                continue;
            }
            let goal = LocationId(g_idx);
            let Some(found) = mexico.graph.find_path(start, goal, rail_only) else {
                panic!("R-05: rail-only predicate returned None for {start:?}->{goal:?}");
            };
            assert_valid_path(
                &mexico.graph,
                start,
                goal,
                rail_only,
                &found.path,
                found.total_cost,
            );
            assert_eq!(found.total_cost, exact[g_idx as usize]);
            rail_pairs_tested += 1;
            if found.path.len() >= 3 {
                multi_hop_tested += 1;
            }
        }
    }
    assert!(
        rail_pairs_tested > 0 && multi_hop_tested > 0,
        "expected rail-connected multi-hop pairs in compiled Mexico"
    );
}
