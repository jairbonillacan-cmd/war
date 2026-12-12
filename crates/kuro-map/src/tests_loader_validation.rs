use crate::loader::{LocationMetaEntry, MapMetaFile};
use crate::tests_loader::{mk_edge, mk_loc, mk_state, pixels_to_bytes, valid_minimal_ron};
use crate::{MapLoadError, MapStaticData, NO_LOCATION_ID};

fn assert_invalid_ron(tag: &str, ron: &str, pixels: &[u16], expected_substr: &str) {
    let bytes = pixels_to_bytes(pixels);
    let res = MapStaticData::from_meta_and_ids("test_meta.ron", "test_ids.r16ui", ron, &bytes);
    match res {
        Err(MapLoadError::Invalid { message, .. }) => assert!(
            message.contains(expected_substr),
            "case '{tag}': expected '{expected_substr}' in '{message}'"
        ),
        other => panic!("case '{tag}': expected Err(MapLoadError::Invalid), got {other:?}"),
    }
}

fn assert_invalid_meta(tag: &str, meta: MapMetaFile, bytes: &[u8], expected_substr: &str) {
    match MapStaticData::validate_and_build("m", "i", meta, bytes) {
        Err(MapLoadError::Invalid { message, .. }) => assert!(
            message.contains(expected_substr),
            "case '{tag}': expected '{expected_substr}' in '{message}'"
        ),
        other => panic!("case '{tag}': expected Err(MapLoadError::Invalid), got {other:?}"),
    }
}

#[test]
fn r06_rejects_zero_dimensions_empty_tables_and_count_limits() {
    assert_invalid_ron(
        "zero_width",
        &valid_minimal_ron().replace("width: 2,", "width: 0,"),
        &[],
        "non-zero",
    );
    assert_invalid_ron(
        "zero_height",
        &valid_minimal_ron().replace("height: 2,", "height: 0,"),
        &[],
        "non-zero",
    );
    assert_invalid_ron(
        "zero_macro",
        &valid_minimal_ron().replace("macro_region_count: 1,", "macro_region_count: 0,"),
        &[0, 1, 0, 1],
        "macro_region_count",
    );

    let empty_states = MapMetaFile {
        width: 1,
        height: 1,
        macro_region_count: 1,
        states: Vec::new(),
        locations: vec![mk_loc(0, 0, true, false)],
        edges: Vec::new(),
    };
    assert_invalid_meta("empty_states", empty_states, &[0, 0], "at least 1 state");

    let empty_locs = MapMetaFile {
        width: 1,
        height: 1,
        macro_region_count: 1,
        states: vec![mk_state(0, 0, 0)],
        locations: Vec::new(),
        edges: Vec::new(),
    };
    assert_invalid_meta("empty_locs", empty_locs, &[0xFF, 0xFF], "at least 1 state");

    // Exact boundary: MAX_COMPILED_LOCATIONS (u16::MAX - 1 = 65_534) succeeds; 65_535 fails.
    let max_locs: Vec<LocationMetaEntry> = (0..usize::from(NO_LOCATION_ID - 1))
        .map(|i| mk_loc(i as u32, 0, i == 0, false))
        .collect();
    let max_ok = MapMetaFile {
        width: 1,
        height: 1,
        macro_region_count: 1,
        states: vec![mk_state(0, 0, 0)],
        locations: max_locs.clone(),
        edges: Vec::new(),
    };
    assert!(MapStaticData::validate_and_build("m", "i", max_ok, &[0, 0]).is_ok());

    let mut over_locs = max_locs;
    over_locs.push(mk_loc(u32::from(NO_LOCATION_ID - 1), 0, false, false));
    let too_many_locs = MapMetaFile {
        width: 1,
        height: 1,
        macro_region_count: 1,
        states: vec![mk_state(0, 0, 0)],
        locations: over_locs,
        edges: Vec::new(),
    };
    assert_invalid_meta("too_many_locs", too_many_locs, &[0, 0], "exceeds maximum");

    // state_count == loc_count succeeds; state_count == loc_count + 1 and + 2 fail.
    let eq_states = MapMetaFile {
        width: 1,
        height: 1,
        macro_region_count: 1,
        states: vec![mk_state(0, 0, 0), mk_state(1, 0, 1)],
        locations: vec![mk_loc(0, 0, true, false), mk_loc(1, 1, true, false)],
        edges: Vec::new(),
    };
    assert!(MapStaticData::validate_and_build("m", "i", eq_states, &[0, 0]).is_ok());

    for extra in [2u16, 3u16] {
        let too_many_states = MapMetaFile {
            width: 1,
            height: 1,
            macro_region_count: 1,
            states: (0..extra).map(|s| mk_state(s, 0, 0)).collect(),
            locations: vec![mk_loc(0, 0, true, false)],
            edges: Vec::new(),
        };
        assert_invalid_meta(
            "too_many_states",
            too_many_states,
            &[0, 0],
            "exceeds location count",
        );
    }

    let overflow = MapMetaFile {
        width: u32::MAX,
        height: u32::MAX,
        macro_region_count: 1,
        states: Vec::new(),
        locations: Vec::new(),
        edges: Vec::new(),
    };
    assert_invalid_meta("dim_overflow", overflow, &[], "overflow");
}

#[test]
fn r06_rejects_duplicate_ids_foreign_keys_capitals_raster_and_edges() {
    let base = valid_minimal_ron();
    assert_invalid_ron(
        "oob_loc",
        &base.replace("(id: LocationId(1)", "(id: LocationId(2)"),
        &[0, 1, 0, 1],
        "dense bounds",
    );
    assert_invalid_ron(
        "dup_loc",
        &base.replace("(id: LocationId(1)", "(id: LocationId(0)"),
        &[0, 0, 0, 0],
        "duplicate location",
    );
    assert_invalid_ron(
        "oob_state",
        &base.replace("(id: StateId(0)", "(id: StateId(1)"),
        &[0, 1, 0, 1],
        "dense bounds",
    );
    assert_invalid_ron(
        "loc_state_oob",
        &base.replace("state_id: StateId(0)", "state_id: StateId(1)"),
        &[0, 1, 0, 1],
        "state_id",
    );
    assert_invalid_ron(
        "macro_oob",
        &base.replace(
            "macro_region_id: MacroRegionId(0)",
            "macro_region_id: MacroRegionId(1)",
        ),
        &[0, 1, 0, 1],
        "macro_region_id",
    );
    assert_invalid_ron(
        "cap_oob",
        &base.replace(
            "capital_location_id: LocationId(0)",
            "capital_location_id: LocationId(2)",
        ),
        &[0, 1, 0, 1],
        "capital_location_id",
    );
    assert_invalid_ron(
        "cap_impass",
        &base.replace(
            "is_state_capital: true, impassable: false",
            "is_state_capital: true, impassable: true",
        ),
        &[0, 1, 0, 1],
        "impassable",
    );
    assert_invalid_ron(
        "raster_oob",
        &base,
        &[0, 1, 2, NO_LOCATION_ID],
        "raster pixel",
    );

    let dup_state = MapMetaFile {
        width: 1,
        height: 1,
        macro_region_count: 1,
        states: vec![mk_state(0, 0, 0), mk_state(0, 0, 1)],
        locations: vec![mk_loc(0, 0, true, false), mk_loc(1, 0, false, false)],
        edges: Vec::new(),
    };
    assert_invalid_meta("dup_state", dup_state, &[0, 0], "duplicate state");

    let wrong_owner_cap = MapMetaFile {
        width: 1,
        height: 1,
        macro_region_count: 1,
        states: vec![mk_state(0, 0, 1), mk_state(1, 0, 1)],
        locations: vec![mk_loc(0, 0, false, false), mk_loc(1, 1, true, false)],
        edges: Vec::new(),
    };
    assert_invalid_meta(
        "wrong_owner_cap",
        wrong_owner_cap,
        &[0, 0],
        "belongs to state",
    );

    for (tag, edges, substr) in [
        ("edge_oob_a", vec![mk_edge(2, 1, 100, 0)], "out-of-bounds"),
        ("edge_oob_b", vec![mk_edge(0, 2, 100, 0)], "out-of-bounds"),
        ("edge_self", vec![mk_edge(0, 0, 100, 0)], "self-loop"),
        (
            "edge_dup_same",
            vec![mk_edge(0, 1, 100, 0), mk_edge(0, 1, 90, 0)],
            "duplicate edge",
        ),
        (
            "edge_dup_rev",
            vec![mk_edge(0, 1, 100, 0), mk_edge(1, 0, 90, 0)],
            "duplicate edge",
        ),
    ] {
        let m = MapMetaFile {
            width: 1,
            height: 1,
            macro_region_count: 1,
            states: vec![mk_state(0, 0, 0)],
            locations: vec![mk_loc(0, 0, true, false), mk_loc(1, 0, false, false)],
            edges,
        };
        assert_invalid_meta(tag, m, &[0, 0], substr);
    }
}
