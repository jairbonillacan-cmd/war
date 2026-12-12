use crate::graph::{MapGraphCsr, BIT_IMPASSABLE, BIT_RAIL, NUM_LANDMARKS};
use crate::tests_pathfind::compiled_mexico_dir;
use crate::{MapStaticData, PathfindWorkspace};
use kuro_types::LocationId;

#[test]
fn pathfind_edge_cases_workspace_reuse_wraparound_and_impassable_flags() {
    let synth = MapStaticData::synthetic_mexico_placeholder();
    let n = synth.location_count;

    // Out-of-bounds start or goal returns None.
    assert_eq!(
        synth
            .graph
            .find_path(LocationId(n), LocationId(0), |_, _| true),
        None
    );
    assert_eq!(
        synth
            .graph
            .find_path(LocationId(0), LocationId(n), |_, _| true),
        None
    );

    // Impassable start (both distinct and start == goal) returns None.
    let imp = LocationId(15);
    assert!(synth.graph.is_node_impassable(imp));
    assert_eq!(synth.graph.find_path(imp, LocationId(0), |_, _| true), None);
    assert_eq!(synth.graph.find_path(imp, imp, |_, _| true), None);

    // Passable start == goal returns single-node zero-cost path even if predicate rejects flags=0.
    let Some(same_res) = synth
        .graph
        .find_path(LocationId(0), LocationId(0), |_, f| (f & BIT_RAIL) != 0)
    else {
        panic!("expected zero-cost path for start == goal");
    };
    assert_eq!(same_res.path, vec![LocationId(0)]);
    assert_eq!(same_res.total_cost, 0);

    // Default (0-capacity) workspace grows automatically and handles consecutive reuse.
    let mut ws = PathfindWorkspace::default();
    let p1 =
        synth
            .graph
            .find_path_with_workspace(&mut ws, LocationId(0), LocationId(79), |_, _| true);
    let p2 =
        synth
            .graph
            .find_path_with_workspace(&mut ws, LocationId(79), LocationId(0), |_, _| true);
    assert!(p1.is_some() && p2.is_some());
    if let (Some(r1), Some(r2)) = (&p1, &p2) {
        assert_eq!(r1.total_cost, r2.total_cost);
    }

    // Pre-allocated workspace capacity and generation wraparound (u32::MAX -> 0 -> fill -> 1).
    let mut wrap_ws = PathfindWorkspace::with_capacity(n as usize);
    assert_eq!(wrap_ws.allocated_nodes(), n as usize);
    let before = synth.graph.find_path_with_workspace(
        &mut wrap_ws,
        LocationId(0),
        LocationId(79),
        |_, _| true,
    );
    wrap_ws.set_generation_for_test(u32::MAX);
    let after = synth.graph.find_path_with_workspace(
        &mut wrap_ws,
        LocationId(0),
        LocationId(79),
        |_, _| true,
    );
    assert_eq!(before, after);

    // Manual graph: BIT_IMPASSABLE edge vs passable edge touching BIT_IMPASSABLE node.
    let mut g = MapGraphCsr {
        node_count: 4,
        min_edge_cost: 10,
        offsets: vec![0, 3, 5, 8, 10],
        neighbors: vec![
            LocationId(1),
            LocationId(2),
            LocationId(3),
            LocationId(0),
            LocationId(2),
            LocationId(0),
            LocationId(1),
            LocationId(3),
            LocationId(0),
            LocationId(2),
        ],
        edge_cost: vec![10, 1, 50, 10, 10, 1, 10, 50, 50, 50],
        edge_flags: vec![0, BIT_IMPASSABLE, 0, 0, 0, BIT_IMPASSABLE, 0, 0, 0, 0],
        node_x: vec![0, 1, 2, 1],
        node_y: vec![0, 0, 0, 1],
        node_flags: vec![0, BIT_IMPASSABLE, 0, 0],
        landmark_dist: vec![[u32::MAX; NUM_LANDMARKS]; 4],
    };
    g.precompute_landmarks();
    let Some(detour_res) = g.find_path(LocationId(0), LocationId(2), |_, _| true) else {
        panic!("expected detour path 0 -> 3 -> 2");
    };
    assert_eq!(
        detour_res.path,
        vec![LocationId(0), LocationId(3), LocationId(2)]
    );
    assert_eq!(detour_res.total_cost, 100);
    // Starting on an impassable node with a passable outgoing edge must still return None.
    assert_eq!(g.find_path(LocationId(1), LocationId(2), |_, _| true), None);

    // Equal-cost diamond merging at node 3 before goal 4 (h=0 so both 1 and 2 expand before 3 closes):
    // must deterministically retain the lower-ID path [0, 1, 3, 4].
    let diamond = MapGraphCsr {
        node_count: 5,
        min_edge_cost: 10,
        offsets: vec![0, 2, 4, 6, 9, 10],
        neighbors: vec![
            LocationId(1),
            LocationId(2),
            LocationId(0),
            LocationId(3),
            LocationId(0),
            LocationId(3),
            LocationId(1),
            LocationId(2),
            LocationId(4),
            LocationId(3),
        ],
        edge_cost: vec![10; 10],
        edge_flags: vec![0; 10],
        node_x: vec![0, 1, 1, 2, 3],
        node_y: vec![0, 0, 1, 0, 0],
        node_flags: vec![0; 5],
        landmark_dist: Vec::new(),
    };
    let Some(tie_res) = diamond.find_path(LocationId(0), LocationId(4), |_, _| true) else {
        panic!("expected diamond shortest path");
    };
    assert_eq!(
        tie_res.path,
        vec![LocationId(0), LocationId(1), LocationId(3), LocationId(4)]
    );
    assert_eq!(tie_res.total_cost, 30);
}

#[test]
fn admissible_heuristic_uses_pure_alt_max_and_skips_unreachable_sentinels() {
    let mut g = MapGraphCsr {
        node_count: 2,
        min_edge_cost: 999,
        offsets: vec![0, 1, 2],
        neighbors: vec![LocationId(1), LocationId(0)],
        edge_cost: vec![100, 100],
        edge_flags: vec![0, 0],
        node_x: vec![0, 500],
        node_y: vec![0, 500],
        node_flags: vec![0, 0],
        landmark_dist: vec![[u32::MAX, 10, 80, 40], [25, 30, 10, u32::MAX]],
    };

    // Landmark 0 has du=MAX (skipped), 1 gives |10-30|=20, 2 gives |80-10|=70, 3 has dg=MAX (skipped).
    let goal_lm = g.landmark_dist[1];
    assert_eq!(g.admissible_heuristic(0, goal_lm), 70);
    assert_eq!(g.admissible_heuristic(1, goal_lm), 0);

    // Empty landmark table degrades cleanly to 0 (pure Dijkstra).
    g.landmark_dist.clear();
    assert_eq!(g.admissible_heuristic(0, [u32::MAX; NUM_LANDMARKS]), 0);

    // Compiled Mexico has 4 distinct farthest-point landmarks with positive lower bounds.
    let Ok(mexico) = MapStaticData::load_compiled_dir(&compiled_mexico_dir()) else {
        panic!("compiled Mexico failed to load");
    };
    let mut zero_count = [0usize; NUM_LANDMARKS];
    for row in &mexico.graph.landmark_dist {
        for (k, &d) in row.iter().enumerate() {
            if d == 0 {
                zero_count[k] += 1;
            }
        }
    }
    assert_eq!(zero_count, [1; NUM_LANDMARKS]);
    let positive_h = (1..mexico.location_count as usize)
        .filter(|&u| !mexico.graph.is_node_impassable(LocationId(u as u32)))
        .filter(|&u| {
            mexico
                .graph
                .admissible_heuristic(u, mexico.graph.landmark_dist[0])
                > 0
        })
        .count();
    assert!(
        positive_h >= 70,
        "ALT heuristic should give tight positive bounds on Mexico"
    );
}
