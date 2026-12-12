use crate::graph::BIT_IMPASSABLE;
use crate::loader::{
    find_compiled_dir_in, EdgeMetaEntry, LocationMetaEntry, MapMetaFile, StateMetaEntry,
};
use crate::{find_mexico_map_dir, MapLoadError, MapStaticData, NO_LOCATION_ID};
use kuro_types::{LocationId, MacroRegionId, StateId, TerrainId};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) struct TempMapDir {
    path: PathBuf,
}

impl TempMapDir {
    pub(crate) fn new(tag: &str) -> Self {
        let id = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("kuro_map_test_{pid}_{id}_{tag}"));
        let _ = fs::remove_dir_all(&path);
        if let Err(err) = fs::create_dir_all(&path) {
            panic!("failed to create temp test dir {}: {err}", path.display());
        }
        Self { path }
    }

    pub(crate) fn write_files(&self, meta_ron: Option<&str>, ids: Option<&[u16]>) {
        if let Some(meta) = meta_ron {
            if let Err(err) = fs::write(self.path.join("map_meta.ron"), meta) {
                panic!("failed to write map_meta.ron: {err}");
            }
        }
        if let Some(pixels) = ids {
            if let Err(err) = fs::write(self.path.join("map_ids.r16ui"), pixels_to_bytes(pixels)) {
                panic!("failed to write map_ids.r16ui: {err}");
            }
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempMapDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub(crate) fn pixels_to_bytes(pixels: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(pixels.len() * 2);
    for &px in pixels {
        bytes.extend_from_slice(&px.to_le_bytes());
    }
    bytes
}

pub(crate) fn mk_state(id: u16, macro_id: u8, cap: u32) -> StateMetaEntry {
    StateMetaEntry {
        id: StateId(id),
        key: format!("state_{id}"),
        macro_region_id: MacroRegionId(macro_id),
        capital_location_id: LocationId(cap),
        centroid_u_bp: 2500,
        centroid_v_bp: 2500,
    }
}

pub(crate) fn mk_loc(id: u32, state_id: u16, cap: bool, impassable: bool) -> LocationMetaEntry {
    LocationMetaEntry {
        id: LocationId(id),
        key: format!("loc_{id}"),
        state_id: StateId(state_id),
        terrain_id: TerrainId(0),
        centroid_u_bp: 2500,
        centroid_v_bp: 2500,
        x: id as i32,
        y: id as i32,
        is_state_capital: cap,
        impassable,
    }
}

pub(crate) fn mk_edge(a: u32, b: u32, cost: u32, flags: u8) -> EdgeMetaEntry {
    EdgeMetaEntry {
        a: LocationId(a),
        b: LocationId(b),
        cost,
        flags,
    }
}

pub(crate) fn valid_minimal_ron() -> String {
    r#"(
    width: 2, height: 2, macro_region_count: 1,
    states: [(id: StateId(0), key: "state_a", macro_region_id: MacroRegionId(0), capital_location_id: LocationId(0), centroid_u_bp: 2500, centroid_v_bp: 2500)],
    locations: [
        (id: LocationId(0), key: "loc_0", state_id: StateId(0), terrain_id: TerrainId(0), centroid_u_bp: 2500, centroid_v_bp: 2500, x: 0, y: 0, is_state_capital: true, impassable: false),
        (id: LocationId(1), key: "loc_1", state_id: StateId(0), terrain_id: TerrainId(1), centroid_u_bp: 7500, centroid_v_bp: 7500, x: 1, y: 1, is_state_capital: false, impassable: false),
    ],
    edges: [(a: LocationId(0), b: LocationId(1), cost: 120, flags: 0)],
)"#
    .to_string()
}

#[test]
fn r19_missing_files_bad_ron_wrong_raster_size_and_dir_discovery() {
    let dir_no_meta = TempMapDir::new("missing_meta");
    dir_no_meta.write_files(None, Some(&[0, 1, 0, 1]));
    assert!(matches!(
        MapStaticData::load_compiled_dir(dir_no_meta.path()),
        Err(MapLoadError::Io { .. })
    ));

    let dir_no_ids = TempMapDir::new("missing_ids");
    dir_no_ids.write_files(Some(&valid_minimal_ron()), None);
    assert!(matches!(
        MapStaticData::load_compiled_dir(dir_no_ids.path()),
        Err(MapLoadError::Io { .. })
    ));

    // Candidate directory discovery requires BOTH map_meta.ron AND map_ids.r16ui.
    let dir_ok = TempMapDir::new("both_files");
    dir_ok.write_files(Some(&valid_minimal_ron()), Some(&[0, 1, 0, NO_LOCATION_ID]));
    let candidates = [
        dir_no_meta.path().to_path_buf(),
        dir_no_ids.path().to_path_buf(),
        dir_ok.path().to_path_buf(),
    ];
    assert_eq!(
        find_compiled_dir_in(&candidates),
        Some(dir_ok.path().to_path_buf())
    );
    assert_eq!(find_compiled_dir_in(&candidates[..2]), None);

    let dir_bad_ron = TempMapDir::new("bad_ron");
    dir_bad_ron.write_files(Some("(width: not_a_number"), Some(&[0, 1, 0, 1]));
    assert!(matches!(
        MapStaticData::load_compiled_dir(dir_bad_ron.path()),
        Err(MapLoadError::RonParse { .. })
    ));

    for (tag, bytes) in [
        ("short", pixels_to_bytes(&[0, 1, 0])),
        ("long", pixels_to_bytes(&[0, 1, 0, 1, 0])),
        ("odd", vec![0, 0, 1, 0, 0, 0, 1]),
    ] {
        let res =
            MapStaticData::from_meta_and_ids("m.ron", "i.r16ui", &valid_minimal_ron(), &bytes);
        assert!(
            matches!(res, Err(MapLoadError::Invalid { .. })),
            "size case '{tag}' must fail"
        );
    }

    // Repo-relative Mexico lookup succeeds from crates/kuro-map via ../../data/maps/mexico.
    let Some(mexico_dir) = find_mexico_map_dir() else {
        panic!("find_mexico_map_dir must locate data/maps/mexico during cargo test");
    };
    assert!(mexico_dir.join("map_meta.ron").is_file());
    let Ok((resolved, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("load_mexico_compiled must succeed");
    };
    assert_eq!(resolved, mexico_dir);
    assert_eq!(map.location_count, 84);
}

#[test]
fn r06_impassable_edges_autoset_flag_exclude_min_cost_and_valid_load_preserves_fields() {
    let mut loc0 = mk_loc(0, 0, true, false);
    loc0.terrain_id = TerrainId(2);
    loc0.x = 50;
    loc0.y = 60;
    let mut loc1 = mk_loc(1, 0, false, false);
    loc1.terrain_id = TerrainId(3);
    loc1.centroid_u_bp = 7500;
    loc1.x = 30;
    loc1.y = 40;
    let mut loc2 = mk_loc(2, 0, false, true);
    loc2.terrain_id = TerrainId(6);
    loc2.centroid_u_bp = 5000;
    loc2.centroid_v_bp = 7500;
    loc2.x = 10;
    loc2.y = 20;
    let mut st0 = mk_state(0, 1, 0);
    st0.centroid_u_bp = 1234;
    st0.centroid_v_bp = 5678;

    let meta = MapMetaFile {
        width: 2,
        height: 2,
        macro_region_count: 2,
        states: vec![st0],
        locations: vec![loc2, loc1, loc0],
        edges: vec![
            mk_edge(0, 1, 250, 0),
            mk_edge(1, 2, 5, 0),
            mk_edge(2, 0, 0, 0),
        ],
    };
    let Ok(map) = MapStaticData::validate_and_build(
        "m",
        "i",
        meta,
        &pixels_to_bytes(&[0, 1, 2, NO_LOCATION_ID]),
    ) else {
        panic!("expected valid map");
    };
    assert_eq!(map.width, 2);
    assert_eq!(map.height, 2);
    assert_eq!(map.location_count, 3);
    assert_eq!(map.state_count, 1);
    assert_eq!(map.macro_region_count, 2);
    assert_eq!(map.ids, vec![0, 1, 2, NO_LOCATION_ID]);
    assert_eq!(map.loc_keys, vec!["loc_0", "loc_1", "loc_2"]);
    assert_eq!(
        map.loc_terrain,
        vec![TerrainId(2), TerrainId(3), TerrainId(6)]
    );
    assert_eq!(map.loc_is_capital, vec![true, false, false]);
    assert_eq!(map.loc_centroid_u_bp, vec![2500, 7500, 5000]);
    assert_eq!(map.loc_centroid_v_bp, vec![2500, 2500, 7500]);
    assert_eq!(map.state_keys, vec!["state_0"]);
    assert_eq!(map.state_macro_region, vec![MacroRegionId(1)]);
    assert_eq!(map.state_capital, vec![LocationId(0)]);
    assert_eq!(map.state_centroid_u_bp, vec![1234]);
    assert_eq!(map.state_centroid_v_bp, vec![5678]);
    assert_eq!(map.graph.node_x, vec![50, 30, 10]);
    assert_eq!(map.graph.node_y, vec![60, 40, 20]);
    assert_eq!(map.graph.min_edge_cost, 250);

    let mut impass_edges = 0usize;
    for u in 0..map.location_count {
        for e in map.graph.neighbor_range(LocationId(u)) {
            let v = map.graph.neighbors[e].0;
            assert!(map.graph.edge_cost[e] >= 1);
            if u == 2 || v == 2 {
                impass_edges += 1;
                assert_ne!(map.graph.edge_flags[e] & BIT_IMPASSABLE, 0);
            } else {
                assert_eq!(map.graph.edge_flags[e] & BIT_IMPASSABLE, 0);
            }
        }
    }
    assert_eq!(impass_edges, 4);

    // No edges -> default min_edge_cost 100; zero-cost edge -> clamped to 1.
    let no_edges = valid_minimal_ron().replace(
        "(a: LocationId(0), b: LocationId(1), cost: 120, flags: 0)",
        "",
    );
    let Ok(m_empty) = MapStaticData::from_meta_and_ids(
        "m",
        "i",
        &no_edges,
        &pixels_to_bytes(&[0, 1, NO_LOCATION_ID, 0]),
    ) else {
        panic!("expected valid edge-less map");
    };
    assert_eq!(m_empty.graph.min_edge_cost, 100);

    let zero_cost = valid_minimal_ron().replace("cost: 120,", "cost: 0,");
    let Ok(m_zero) =
        MapStaticData::from_meta_and_ids("m", "i", &zero_cost, &pixels_to_bytes(&[0, 1, 0, 1]))
    else {
        panic!("expected valid zero-cost map");
    };
    assert_eq!(m_zero.graph.min_edge_cost, 1);

    let dir = TempMapDir::new("valid_disk_load");
    dir.write_files(Some(&valid_minimal_ron()), Some(&[0, 1, 0, NO_LOCATION_ID]));
    let Ok(disk_map) = MapStaticData::load_compiled_dir(dir.path()) else {
        panic!("expected valid disk load");
    };
    assert_eq!(disk_map.location_count, 2);
    assert_eq!(disk_map.graph.min_edge_cost, 120);
}
