//! LUT contract tests (R-02 / G-01): Row 1 alpha is the only occupation signal.

use super::*;
use kuro_types::MapMode;
use std::path::PathBuf;

const MODES: [MapMode; 3] = [MapMode::Political, MapMode::Terrain, MapMode::Supply];

fn load_mexico() -> Option<(MapStaticData, DataCatalog)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let map = MapStaticData::load_compiled_dir(&root.join("data/maps/mexico")).ok()?;
    let catalog = DataCatalog::load_from_dir(&root.join("data")).ok()?;
    Some((map, catalog))
}

fn row(lut: &[u8], n: usize, r: usize, i: usize) -> [u8; 4] {
    let p = (r * n + i) * 4;
    [lut[p], lut[p + 1], lut[p + 2], lut[p + 3]]
}

/// Asserts the full Row 1 contract for every location of one LUT.
#[test]
fn lut_row1_alpha_zero_at_peace_in_all_modes_on_compiled_mexico() {
    let Some((map, catalog)) = load_mexico() else {
        panic!("compiled Mexico map and data catalog must load");
    };
    let world = WorldState::new_from_scenario(&map, &catalog);
    assert!(
        (0..84).any(|i| map.graph.is_node_impassable(LocationId(i))),
        "fixture must contain impassable locations"
    );
    for mode in MODES {
        let lut = build_color_lut_rgba8(&world, &map, &catalog, mode, None, None);
        for i in 0..world.locations.len() {
            let r1 = row(&lut, world.locations.len(), 1, i);
            assert_eq!(r1[3], 0, "peace: mode {mode:?} loc {i} Row 1 alpha");
        }
        assert_row1_contract_with_catalog(&world, &map, &catalog, &lut, mode);
    }
}

#[test]
fn lut_row1_alpha_255_only_for_occupied_playable_location_in_political_mode() {
    let Some((map, catalog)) = load_mexico() else {
        panic!("compiled Mexico map and data catalog must load");
    };
    let mut world = WorldState::new_from_scenario(&map, &catalog);
    let occupied = LocationId(6);
    assert!(!map.graph.is_node_impassable(occupied));
    let owner = world.locations.owner[6];
    let occupier = NationId((owner.0 + 1) % world.nations.len() as u16);
    world.locations.controller[6] = occupier;

    // Also occupy an impassable location: it must never show stripes.
    let impassable =
        (0..world.locations.len()).find(|&i| map.graph.is_node_impassable(LocationId(i as u32)));
    if let Some(i) = impassable {
        world.locations.controller[i] = occupier;
    }

    for mode in MODES {
        let lut = build_color_lut_rgba8(&world, &map, &catalog, mode, None, None);
        let n = world.locations.len();
        let striped: Vec<usize> = (0..n).filter(|&i| row(&lut, n, 1, i)[3] == 255).collect();
        if mode == MapMode::Political {
            assert_eq!(
                striped,
                vec![6],
                "only the occupied playable location stripes"
            );
            let r1 = row(&lut, n, 1, 6);
            assert_eq!(
                [r1[0], r1[1], r1[2]],
                lut::faction_color_rgb(&catalog, occupier)
            );
        } else {
            assert!(
                striped.is_empty(),
                "mode {mode:?} must not stripe: {striped:?}"
            );
        }
        assert_row1_contract_with_catalog(&world, &map, &catalog, &lut, mode);
    }
}

#[test]
fn lut_row2_masks_are_exact_0_or_255() {
    let Some((map, catalog)) = load_mexico() else {
        panic!("compiled Mexico map and data catalog must load");
    };
    let world = WorldState::new_from_scenario(&map, &catalog);
    // Pick a location whose state has at least 2 locations so same_state is exercised.
    let sel_idx = (0..world.locations.len())
        .find(|&i| {
            let sid = world.locations.state_id[i];
            world
                .locations
                .state_id
                .iter()
                .filter(|&&s| s == sid)
                .count()
                > 1
        })
        .unwrap_or(0);
    let hover_idx = usize::from(sel_idx == 0);
    let sel = LocationId(sel_idx as u32);
    let lut = build_color_lut_rgba8(
        &world,
        &map,
        &catalog,
        MapMode::Political,
        Some(sel),
        Some(LocationId(hover_idx as u32)),
    );
    let n = world.locations.len();
    let sel_state = world.locations.state_id[sel_idx];
    let mut same_state_seen = 0;
    for (i, &state_id) in world.locations.state_id.iter().enumerate() {
        let r2 = row(&lut, n, 2, i);
        for b in r2 {
            assert!(b == 0 || b == 255, "loc {i}: Row 2 byte {b} not binary");
        }
        assert_eq!(r2[0] == 255, i == sel_idx, "selected mask loc {i}");
        assert_eq!(r2[1] == 255, i == hover_idx, "hovered mask loc {i}");
        let same = i != sel_idx && state_id == sel_state;
        assert_eq!(r2[2] == 255, same, "same-state mask loc {i}");
        same_state_seen += usize::from(same);
        let imp = map.graph.is_node_impassable(LocationId(i as u32));
        assert_eq!(r2[3] == 255, imp, "impassable mask loc {i}");
    }
    assert!(
        same_state_seen > 0,
        "fixture must exercise the same-state mask"
    );
}

#[test]
fn lut_exact_colors_supply_thresholds_impassable_darkening_labels_and_inspector() {
    let mut map = MapStaticData::synthetic_mexico_placeholder();
    // Ensure we cover all 7 terrain IDs (0..=6) on known locations.
    for (t, slot) in map.loc_terrain.iter_mut().enumerate().take(7) {
        *slot = kuro_types::TerrainId(t as u8);
    }
    let catalog = DataCatalog::default();
    let mut world = WorldState::new_phase0_demo(&map);
    let n = world.locations.len();

    // Political mode: playable matches faction_color_rgb; impassable is darkened to 68%.
    let imp_idx = (0..n)
        .find(|&i| map.graph.is_node_impassable(LocationId(i as u32)))
        .unwrap_or(15);
    let pol = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Political, None, None);
    let base_imp_rgb = lut::faction_color_rgb(&catalog, world.locations.owner[imp_idx]);
    let expected_dark = [
        (u16::from(base_imp_rgb[0]) * 68 / 100) as u8,
        (u16::from(base_imp_rgb[1]) * 68 / 100) as u8,
        (u16::from(base_imp_rgb[2]) * 68 / 100) as u8,
    ];
    assert_eq!(&row(&pol, n, 0, imp_idx)[..3], &expected_dark);

    // Fallback faction colors cover all 8 distinct slots.
    let fallback_colors: Vec<[u8; 3]> = (0..8u16)
        .map(|id| lut::faction_color_rgb(&catalog, NationId(id)))
        .collect();
    for a in 0..8 {
        for b in (a + 1)..8 {
            assert_ne!(fallback_colors[a], fallback_colors[b]);
        }
    }

    // Terrain mode covers all 7 terrain colors distinctly.
    let ter = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Terrain, None, None);
    let expected_ter: [[u8; 3]; 7] = [
        [188, 198, 132],
        [176, 152, 108],
        [78, 132, 82],
        [38, 106, 68],
        [178, 166, 158],
        [132, 118, 108],
        [82, 76, 78],
    ];
    for (t, exp) in expected_ter.iter().enumerate() {
        assert_eq!(&row(&ter, n, 0, t)[..3], exp, "terrain {t} color");
    }

    // Supply mode boundary values (exact tokens.json CVD-safe stops + impassable slate gray).
    let supply_cases: [(u16, [u8; 3]); 9] = [
        (9_200, [59, 142, 196]),
        (9_199, [61, 184, 122]),
        (7_500, [61, 184, 122]),
        (7_499, [224, 163, 54]),
        (5_000, [224, 163, 54]),
        (4_999, [209, 96, 46]),
        (2_500, [209, 96, 46]),
        (2_499, [184, 50, 46]),
        (0, [184, 50, 46]),
    ];
    let playable: Vec<usize> = (0..n)
        .filter(|&i| !map.graph.is_node_impassable(LocationId(i as u32)))
        .take(supply_cases.len())
        .collect();
    for (&loc_i, &(bp, _)) in playable.iter().zip(supply_cases.iter()) {
        world.locations.supply_bp[loc_i] = bp;
    }
    let sup = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Supply, None, None);
    for (&loc_i, &(bp, exp)) in playable.iter().zip(supply_cases.iter()) {
        assert_eq!(&row(&sup, n, 0, loc_i)[..3], &exp, "supply bp {bp}");
    }
    assert_eq!(&row(&sup, n, 0, imp_idx)[..3], &[72, 76, 86]);

    // Map labels exclude impassables and nations with 0 playable locations.
    let mut single_owner = world.clone();
    single_owner.locations.owner.fill(NationId(0));
    single_owner.locations.owner[imp_idx] = NationId(1); // impassable only -> must not produce label
    let labels = build_map_labels(&single_owner, &map, &catalog);
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].nation_id, NationId(0));
    assert_eq!(labels[0].text_key, "bloc_0");
    assert_eq!(labels[0].location_count as usize, n - 4); // 10x8 grid has 4 impassable ridges
    let (mut exp_sum_u, mut exp_sum_v, mut exp_cnt) = (0u64, 0u64, 0u64);
    for i in 0..n {
        if !map.graph.is_node_impassable(LocationId(i as u32)) {
            exp_sum_u += u64::from(map.loc_centroid_u_bp[i]);
            exp_sum_v += u64::from(map.loc_centroid_v_bp[i]);
            exp_cnt += 1;
        }
    }
    assert_eq!(labels[0].u_bp, (exp_sum_u / exp_cnt) as u32);
    assert_eq!(labels[0].v_bp, (exp_sum_v / exp_cnt) as u32);

    // Selected location view handles OOB None and valid fallback fields.
    assert!(build_selected_location_view(&world, &map, &catalog, LocationId(n as u32)).is_none());
    let view = build_selected_location_view(&world, &map, &catalog, LocationId(0));
    assert!(view.is_some());
    if let Some(v) = view {
        assert_eq!(v.location_id, LocationId(0));
        assert_eq!(v.terrain_key, "terrain_plains");
        assert_eq!(v.defense_bonus_bp, 0);
        assert_eq!(v.owner_key, format!("bloc_{}", v.owner_nation.0));
        assert_eq!(v.owner_trait_key, format!("trait_{}", v.owner_nation.0));
        assert_eq!(v.supply_bp, world.locations.supply_bp[0]);
        assert_eq!(v.control_bp, world.states.control_bp[v.state_id.0 as usize]);
    }
}

#[test]
fn lut_catalog_faction_lookup_and_terrain_view_match_exact_ids() {
    let Some((map, catalog)) = load_mexico() else {
        panic!("compiled Mexico map and data catalog must load");
    };
    let world = WorldState::new_from_scenario(&map, &catalog);
    let scen = &catalog.scenarios[0];
    for f in &scen.factions {
        assert_eq!(lut::faction_color_rgb(&catalog, f.nation_id), f.color_rgb);
    }

    // LocationId(0) = Monterrey (bloc_northeast, NationId(0)); LocationId(6) = CDMX (bloc_central_highlands, NationId(1)).
    let v0 = build_selected_location_view(&world, &map, &catalog, LocationId(0));
    let v6 = build_selected_location_view(&world, &map, &catalog, LocationId(6));
    assert!(v0.is_some() && v6.is_some());
    if let (Some(mty), Some(cdmx)) = (v0, v6) {
        assert_eq!(mty.owner_trait_key, "trait_northeast");
        assert_eq!(cdmx.owner_trait_key, "trait_central_highlands");
        let expected_terrain = catalog
            .terrains
            .iter()
            .find(|t| t.id == map.loc_terrain[6])
            .map(|t| (format!("terrain_{}", t.key), t.defense_bonus_bp));
        assert_eq!(
            expected_terrain,
            Some((cdmx.terrain_key, cdmx.defense_bonus_bp))
        );
    }
}

fn assert_row1_contract_with_catalog(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    lut: &[u8],
    mode: MapMode,
) {
    let n = world.locations.len();
    assert_eq!(lut.len(), n * 12);
    for i in 0..n {
        let r0 = row(lut, n, 0, i);
        let r1 = row(lut, n, 1, i);
        assert_eq!(r0[3], 255, "Row 0 alpha is always opaque");
        let impassable = map.graph.is_node_impassable(LocationId(i as u32));
        let occupied = world.locations.owner[i] != world.locations.controller[i];
        if mode == MapMode::Political && !impassable && occupied {
            assert_eq!(r1[3], 255, "mode {mode:?} loc {i}: occupation alpha");
            let ctrl = lut::faction_color_rgb(catalog, world.locations.controller[i]);
            assert_eq!([r1[0], r1[1], r1[2]], ctrl, "loc {i}: controller rgb");
        } else {
            assert_eq!(r1[3], 0, "mode {mode:?} loc {i}: alpha must be 0");
            assert_eq!(
                &r1[..3],
                &r0[..3],
                "mode {mode:?} loc {i}: Row 1 rgb == Row 0"
            );
        }
    }
}
