use crate::graph::{MapGraphCsr, BIT_IMPASSABLE, BIT_RAIL, BIT_RIVER, BIT_STRAIT, NUM_LANDMARKS};
use crate::tests_pathfind::{assert_valid_path, compiled_mexico_dir, reference_dijkstra};
use crate::{MapStaticData, PathfindWorkspace, NO_LOCATION_ID};
use kuro_types::{LocationId, MacroRegionId, StateId, TerrainId};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::sync::OnceLock;

fn build_random_undirected_graph(
    n: usize,
    coords: &[(i32, i32)],
    impassable: &[bool],
    raw_edges: &[(usize, usize, u32, u8)],
) -> MapGraphCsr {
    let mut node_x = Vec::with_capacity(n);
    let mut node_y = Vec::with_capacity(n);
    let mut node_flags = Vec::with_capacity(n);
    for i in 0..n {
        let (x, y) = coords.get(i).copied().unwrap_or((0, 0));
        node_x.push(x);
        node_y.push(y);
        node_flags.push(if impassable.get(i).copied().unwrap_or(false) {
            BIT_IMPASSABLE
        } else {
            0
        });
    }

    let mut dedup: BTreeMap<(usize, usize), (u32, u8)> = BTreeMap::new();
    for &(ra, rb, cost, raw_flags) in raw_edges {
        let a = ra % n;
        let b = rb % n;
        if a == b {
            continue;
        }
        let key = if a < b { (a, b) } else { (b, a) };
        let mut flags = raw_flags & (BIT_RIVER | BIT_RAIL | BIT_STRAIT);
        if (raw_flags & 0xF0) == 0xF0 {
            flags |= BIT_IMPASSABLE;
        }
        if (node_flags[a] & BIT_IMPASSABLE) != 0 || (node_flags[b] & BIT_IMPASSABLE) != 0 {
            flags |= BIT_IMPASSABLE;
        }
        dedup.entry(key).or_insert((cost.max(1), flags));
    }

    let mut adj: Vec<Vec<(LocationId, u32, u8)>> = vec![Vec::new(); n];
    let mut min_edge_cost = u32::MAX;
    for (&(a, b), &(cost, flags)) in &dedup {
        if (flags & BIT_IMPASSABLE) == 0 && cost < min_edge_cost {
            min_edge_cost = cost;
        }
        adj[a].push((LocationId(b as u32), cost, flags));
        adj[b].push((LocationId(a as u32), cost, flags));
    }

    let mut offsets = Vec::with_capacity(n + 1);
    let mut neighbors = Vec::with_capacity(dedup.len() * 2);
    let mut edge_cost = Vec::with_capacity(dedup.len() * 2);
    let mut edge_flags = Vec::with_capacity(dedup.len() * 2);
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
        node_count: n as u32,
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

fn compiled_mexico_cached() -> &'static MapStaticData {
    static MEXICO: OnceLock<MapStaticData> = OnceLock::new();
    MEXICO.get_or_init(
        || match MapStaticData::load_compiled_dir(&compiled_mexico_dir()) {
            Ok(m) => m,
            Err(err) => panic!("failed to load compiled Mexico for proptest: {err}"),
        },
    )
}

fn compiled_mexico_with_world_cached() -> &'static MapStaticData {
    static MEXICO_WORLD: OnceLock<MapStaticData> = OnceLock::new();
    MEXICO_WORLD.get_or_init(|| match MapStaticData::load_mexico_compiled() {
        Ok((_dir, m)) => m,
        Err(err) => panic!("failed to load compiled Mexico+World for proptest: {err}"),
    })
}

fn make_raster_map(width: u32, height: u32, loc_count: u16, ids: Vec<u16>) -> MapStaticData {
    let lc = usize::from(loc_count.max(1));
    MapStaticData {
        width,
        height,
        location_count: lc as u32,
        state_count: 1,
        macro_region_count: 1,
        ids,
        loc_state: vec![StateId(0); lc],
        loc_terrain: vec![TerrainId(0); lc],
        loc_keys: vec![String::new(); lc],
        loc_is_capital: vec![false; lc],
        loc_centroid_u_bp: vec![0; lc],
        loc_centroid_v_bp: vec![0; lc],
        state_capital: vec![LocationId(0)],
        state_macro_region: vec![MacroRegionId(0)],
        state_keys: vec![String::new()],
        state_centroid_u_bp: vec![0],
        state_centroid_v_bp: vec![0],
        graph: MapGraphCsr::build_synthetic_grid(1, 1),
        world_overlay: None,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn prop_astar_matches_dijkstra_valid_and_deterministic_on_random_graphs(
        n in 1usize..=20,
        coords in prop::collection::vec((-1000i32..=1000i32, -1000i32..=1000i32), 20),
        impassable in prop::collection::vec(prop::bool::weighted(0.2), 20),
        raw_edges in prop::collection::vec((0usize..20, 0usize..20, 1u32..=1000u32, any::<u8>()), 0..=60),
        queries in prop::collection::vec((0usize..20, 0usize..20), 1..=8),
        pred_mode in 0u8..=3,
        banned_raw in 0usize..20,
    ) {
        let graph = build_random_undirected_graph(n, &coords, &impassable, &raw_edges);
        let banned = (banned_raw % n) as u32;
        let pred = move |loc: LocationId, flags: u8| match pred_mode {
            0 => true,
            1 => (flags & BIT_RAIL) != 0,
            2 => (flags & BIT_RIVER) == 0,
            _ => loc.0 != banned,
        };

        let mut reused_ws = PathfindWorkspace::default();
        for (qs, qg) in queries {
            let start = LocationId((qs % n) as u32);
            let goal = LocationId((qg % n) as u32);

            let exact = reference_dijkstra(&graph, start, pred);
            let r1 = graph.find_path(start, goal, pred);
            let r2 = graph.find_path(start, goal, pred);
            let r_ws = graph.find_path_with_workspace(&mut reused_ws, start, goal, pred);

            prop_assert_eq!(&r1, &r2);
            prop_assert_eq!(&r1, &r_ws);

            let expected = exact[goal.0 as usize];
            if expected == u32::MAX || graph.is_node_impassable(goal) {
                prop_assert!(r1.is_none());
            } else {
                let Some(found) = r1 else {
                    prop_assert!(false, "expected path for reachable pair {:?}->{:?}", start, goal);
                    unreachable!();
                };
                prop_assert_eq!(found.total_cost, expected);
                assert_valid_path(&graph, start, goal, pred, &found.path, found.total_cost);
            }
        }
    }

    #[test]
    fn prop_pick_location_bp_bounds_safety_and_monotone_mapping(
        width in 1u32..=32,
        height in 1u32..=32,
        u1 in 0u32..=10_000,
        u2 in 0u32..=10_000,
        v1 in 0u32..=10_000,
        v2 in 0u32..=10_000,
        oob_coord in prop_oneof![Just(10_001u32), Just(u32::MAX), 10_001u32..=u32::MAX],
    ) {
        let total = (width * height) as usize;
        let ids: Vec<u16> = (0..total).map(|i| i as u16).collect();
        let map = make_raster_map(width, height, total as u16, ids);

        // Edge coordinates never panic and stay within [0, location_count).
        for &(eu, ev) in &[
            (0u32, 0u32),
            (10_000, 0),
            (0, 10_000),
            (10_000, 10_000),
            (u1, v1),
            (u2, v2),
        ] {
            let picked = map.pick_location_bp(eu, ev);
            let Some(LocationId(id)) = picked else {
                prop_assert!(false, "full land raster must return Some for ({eu}, {ev})");
                unreachable!();
            };
            prop_assert!(id < map.location_count);
        }

        // Out-of-range coordinates always return None without panic.
        prop_assert_eq!(map.pick_location_bp(oob_coord, v1), None);
        prop_assert_eq!(map.pick_location_bp(u1, oob_coord), None);
        prop_assert_eq!(map.pick_location_bp(10_001, 10_001), None);
        prop_assert_eq!(map.pick_location_bp(u32::MAX, u32::MAX), None);

        // Monotonicity along U (fixed V) and along V (fixed U).
        let (ulo, uhi) = if u1 <= u2 { (u1, u2) } else { (u2, u1) };
        let (vlo, vhi) = if v1 <= v2 { (v1, v2) } else { (v2, v1) };

        if let (Some(a), Some(b)) = (map.pick_location_bp(ulo, vlo), map.pick_location_bp(uhi, vlo)) {
            prop_assert_eq!(a.0 / width, b.0 / width);
            prop_assert!(a.0 % width <= b.0 % width);
        }
        if let (Some(a), Some(b)) = (map.pick_location_bp(ulo, vlo), map.pick_location_bp(ulo, vhi)) {
            prop_assert_eq!(a.0 % width, b.0 % width);
            prop_assert!(a.0 / width <= b.0 / width);
        }

        // Zero-dimension maps always return None.
        let empty_w = make_raster_map(0, height, 1, Vec::new());
        let empty_h = make_raster_map(width, 0, 1, Vec::new());
        prop_assert_eq!(empty_w.pick_location_bp(u1, v1), None);
        prop_assert_eq!(empty_h.pick_location_bp(u1, v1), None);
    }

    #[test]
    fn prop_pick_location_bp_on_compiled_mexico_never_panics_and_respects_bounds(
        u in prop_oneof![0u32..=10_000, Just(0u32), Just(10_000u32), Just(10_001u32), Just(u32::MAX)],
        v in prop_oneof![0u32..=10_000, Just(0u32), Just(10_000u32), Just(10_001u32), Just(u32::MAX)],
    ) {
        let mexico = compiled_mexico_cached();
        let res = mexico.pick_location_bp(u, v);
        if u > 10_000 || v > 10_000 {
            prop_assert_eq!(res, None);
        } else if let Some(LocationId(id)) = res {
            prop_assert!(id < mexico.location_count);
            prop_assert_ne!(id, u32::from(NO_LOCATION_ID));
        }
    }

    #[test]
    fn prop_pick_location_at_lon_lat_x100_wraps_cleanly_with_and_without_world_overlay(
        lon in prop_oneof![
            -18_000i32..=18_000,
            -11_850i32..=-8_650,
            -72_000i32..=72_000,
            Just(i32::MIN),
            Just(i32::MAX),
            Just(-18_000),
            Just(18_000),
        ],
        lat in prop_oneof![
            -9_000i32..=9_000,
            1_400i32..=3_300,
            Just(i32::MIN),
            Just(i32::MAX),
            Just(-9_000),
            Just(9_000),
        ],
    ) {
        let mex_only = compiled_mexico_cached();
        let full = compiled_mexico_with_world_cached();

        let p_mex = mex_only.pick_location_at_lon_lat_x100(lon, lat);
        let p_full = full.pick_location_at_lon_lat_x100(lon, lat);

        if let Some(LocationId(id)) = p_mex {
            prop_assert!(id < mex_only.location_count);
            prop_assert_ne!(id, u32::from(NO_LOCATION_ID));
            // Any Mexico hit without world_overlay must produce the exact same Mexico ID with world_overlay.
            prop_assert_eq!(p_full, Some(LocationId(id)));
        }
        if let Some(LocationId(id)) = p_full {
            prop_assert!((id as usize) < full.total_location_count());
            prop_assert_ne!(id, u32::from(NO_LOCATION_ID));
        }
        // 360-degree periodicity holds for both maps whenever lon + 36_000 does not overflow i32.
        if let Some(wrapped_lon) = lon.checked_add(36_000) {
            prop_assert_eq!(p_mex, mex_only.pick_location_at_lon_lat_x100(wrapped_lon, lat));
            prop_assert_eq!(p_full, full.pick_location_at_lon_lat_x100(wrapped_lon, lat));
        }
    }
}
