//! Unified 280-entry LUT, 3-tier geographic labels, and foreign country inspector tests.

use super::*;
use kuro_types::{MapMode, TerrainId};
use std::path::PathBuf;

fn load_mexico_with_world() -> (MapStaticData, DataCatalog) {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("load_mexico_compiled must load Mexico + world_mvp");
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let Ok(catalog) = DataCatalog::load_from_dir(&root.join("data")) else {
        panic!("DataCatalog::load_from_dir must load repo data/");
    };
    (map, catalog)
}

fn row(lut: &[u8], total_n: usize, r: usize, col: usize) -> [u8; 4] {
    let p = (r * total_n + col) * 4;
    [lut[p], lut[p + 1], lut[p + 2], lut[p + 3]]
}

#[test]
fn unified_280_lut_covers_mexico_and_196_foreign_countries_across_all_modes() {
    let (map, catalog) = load_mexico_with_world();
    let world = WorldState::new_from_scenario(&map, &catalog);

    // Simulation tables stay strictly scoped to the 84 Mexican tactical locations.
    assert_eq!(world.locations.len(), 84);
    assert_eq!(map.total_location_count(), 280);

    let usa_id = LocationId(269);
    let ata_id = LocationId(91);
    let Some(usa) = map.world_country(usa_id) else {
        panic!("expected USA at LocationId(269)");
    };
    assert_eq!(usa.iso_a3, "USA");
    let Some(ata) = map.world_country(ata_id) else {
        panic!("expected ATA at LocationId(91)");
    };
    assert_eq!(ata.iso_a3, "ATA");
    assert_eq!(ata.terrain_id, 6);

    // Political mode: USA selected, Antarctica hovered.
    let lut_pol = build_color_lut_rgba8(
        &world,
        &map,
        &catalog,
        MapMode::Political,
        Some(usa_id),
        Some(ata_id),
    );
    assert_eq!(lut_pol.len(), 280 * 3 * 4);
    assert_eq!(&row(&lut_pol, 280, 0, 269)[..3], &usa.color_rgb);
    assert_eq!(row(&lut_pol, 280, 0, 269)[3], 255);
    assert_eq!(row(&lut_pol, 280, 1, 269)[3], 0); // foreign never striped
    assert_eq!(row(&lut_pol, 280, 2, 269), [255, 0, 0, 0]); // selected
    assert_eq!(row(&lut_pol, 280, 2, 91), [0, 255, 0, 0]); // hovered Antarctica (clean polar ice, no hachures)
                                                           // Selecting a foreign country must NOT light up same_state (B channel) on any Mexican location.
    for mex_i in 0..84 {
        assert_eq!(row(&lut_pol, 280, 2, mex_i)[2], 0);
    }

    // Terrain mode: Antarctica gets muted ice [204, 214, 224]; USA gets Forest [78, 132, 82].
    let lut_ter = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Terrain, None, None);
    assert_eq!(lut_ter.len(), 280 * 3 * 4);
    assert_eq!(&row(&lut_ter, 280, 0, 91)[..3], &[204, 214, 224]);
    assert_eq!(&row(&lut_ter, 280, 0, 269)[..3], &[78, 132, 82]);

    // Supply mode: all 196 foreign nations get muted slate [66, 78, 94] and Row 1 alpha == 0.
    let lut_sup = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Supply, None, None);
    assert_eq!(lut_sup.len(), 280 * 3 * 4);
    for col in 84..280 {
        assert_eq!(&row(&lut_sup, 280, 0, col)[..3], &[66, 78, 94]);
        assert_eq!(row(&lut_sup, 280, 1, col)[3], 0);
    }
}

#[test]
fn three_tier_map_labels_have_valid_geo_coords_and_100_percent_localization_coverage() {
    let (map, catalog) = load_mexico_with_world();
    let world = WorldState::new_from_scenario(&map, &catalog);
    let labels = build_map_labels(&world, &map, &catalog);

    let tier0: Vec<&kuro_types::MapLabelView> = labels.iter().filter(|l| l.tier == 0).collect();
    let tier1: Vec<&kuro_types::MapLabelView> = labels.iter().filter(|l| l.tier == 1).collect();
    let tier2: Vec<&kuro_types::MapLabelView> = labels.iter().filter(|l| l.tier == 2).collect();

    assert_eq!(tier0.len(), 26, "expected 26 curated major world nations");
    assert_eq!(tier1.len(), 8, "expected 8 Mexican regional blocs");
    assert_eq!(tier2.len(), 32, "expected 32 Mexican state capitals");
    assert_eq!(labels.len(), 66);

    // Every emitted label key must exist in BOTH EN and ES localization tables.
    let en = catalog.localization_for("en");
    let es = catalog.localization_for("es");
    for lbl in &labels {
        assert!(
            en.contains_key(&lbl.text_key),
            "tier {} label '{}' missing from EN localization",
            lbl.tier,
            lbl.text_key
        );
        assert!(
            es.contains_key(&lbl.text_key),
            "tier {} label '{}' missing from ES localization",
            lbl.tier,
            lbl.text_key
        );
        assert!(lbl.lon_x100 >= -18_000 && lbl.lon_x100 <= 18_000);
        assert!(lbl.lat_x100 >= -9_000 && lbl.lat_x100 <= 9_000);
    }

    // Tier 1 & Tier 2 coordinates stay strictly inside Mexico geographic bounds.
    for lbl in tier1.iter().chain(tier2.iter()) {
        assert!(
            lbl.lon_x100 >= -11_850 && lbl.lon_x100 <= -8_650,
            "Mexico label '{}' lon {} outside inset",
            lbl.text_key,
            lbl.lon_x100
        );
        assert!(
            lbl.lat_x100 >= 1_400 && lbl.lat_x100 <= 3_300,
            "Mexico label '{}' lat {} outside inset",
            lbl.text_key,
            lbl.lat_x100
        );
    }

    // Major powers scale font weight (`location_count`) by territory area (Russia > Italy).
    let rus = tier0.iter().find(|l| l.text_key == "country_russia");
    let ita = tier0.iter().find(|l| l.text_key == "country_italy");
    assert!(rus.is_some() && ita.is_some());
    if let (Some(r), Some(it)) = (rus, ita) {
        assert!(r.location_count > it.location_count);
    }
}

#[test]
fn inspector_handles_both_mexico_detailed_and_foreign_simple_countries() {
    let (map, catalog) = load_mexico_with_world();
    let world = WorldState::new_from_scenario(&map, &catalog);

    // Mexico detailed location (CDMX, LocationId(6)).
    let Some(cdmx) = build_selected_location_view(&world, &map, &catalog, LocationId(6)) else {
        panic!("expected inspector view for CDMX");
    };
    assert!(!cdmx.is_foreign);
    assert_eq!(cdmx.iso_a3, "MEX");
    assert_eq!(cdmx.continent_key, "continent_north_america");
    assert_eq!(cdmx.location_key, "loc_cdmx");
    assert!(cdmx.is_state_capital);

    // Foreign country (USA, LocationId(269)).
    let Some(usa) = build_selected_location_view(&world, &map, &catalog, LocationId(269)) else {
        panic!("expected inspector view for USA");
    };
    assert!(usa.is_foreign);
    assert_eq!(usa.iso_a3, "USA");
    assert_eq!(usa.location_key, "country_united_states");
    assert_eq!(usa.owner_key, "country_united_states");
    assert_eq!(usa.state_key, "continent_north_america");
    assert_eq!(usa.continent_key, "continent_north_america");
    assert_eq!(usa.owner_trait_key, "ui_diplomatic_tier_simple");
    assert_eq!(usa.terrain_key, "terrain_forest");
    assert_eq!(usa.control_bp, 10_000);
    assert_eq!(usa.supply_bp, 10_000);
    assert!(!usa.is_state_capital);
    assert!(!usa.impassable);

    // Antarctica (LocationId(91)) is foreign AND impassable, with zero supply/control.
    let Some(ata) = build_selected_location_view(&world, &map, &catalog, LocationId(91)) else {
        panic!("expected inspector view for Antarctica");
    };
    assert!(ata.is_foreign);
    assert_eq!(ata.iso_a3, "ATA");
    assert_eq!(ata.continent_key, "continent_antarctica");
    assert!(ata.impassable);
    assert_eq!(ata.supply_bp, 0);
    assert_eq!(ata.control_bp, 0);

    // Out-of-bounds id (280) returns None.
    assert!(build_selected_location_view(&world, &map, &catalog, LocationId(280)).is_none());
}

#[test]
fn r2_07_tier2_mexican_state_labels_have_pairwise_clearance_and_all_196_countries_localized() {
    let (map, catalog) = load_mexico_with_world();
    let world = WorldState::new_from_scenario(&map, &catalog);
    let labels = build_map_labels(&world, &map, &catalog);

    let tier2: Vec<&kuro_types::MapLabelView> = labels.iter().filter(|l| l.tier == 2).collect();
    assert_eq!(tier2.len(), 32);

    // Every pair of Tier-2 Mexican State labels must have >= 0.75 deg geographic clearance.
    for i in 0..tier2.len() {
        for j in (i + 1)..tier2.len() {
            let a = tier2[i];
            let b = tier2[j];
            let dlon = i64::from(a.lon_x100) - i64::from(b.lon_x100);
            let dlat = i64::from(a.lat_x100) - i64::from(b.lat_x100);
            // cos(20 deg) ~= 94 / 100 in integer arithmetic.
            let dlon_geo = (dlon * 94) / 100;
            let dist_sq = dlon_geo * dlon_geo + dlat * dlat;
            assert!(
                dist_sq >= 75 * 75,
                "R2-07: Tier-2 labels '{}' ({}, {}) and '{}' ({}, {}) too close (dist_sq={dist_sq} < 5625)",
                a.text_key,
                a.lon_x100,
                a.lat_x100,
                b.text_key,
                b.lon_x100,
                b.lat_x100
            );
        }
    }

    // All 196 foreign country keys and continent keys must exist in both EN and ES localization.
    let Some(overlay) = map.world_overlay.as_ref() else {
        panic!("expected world_overlay");
    };
    let en = catalog.localization_for("en");
    let es = catalog.localization_for("es");
    assert_eq!(overlay.countries.len(), 196);
    for c in &overlay.countries {
        assert!(en.contains_key(&c.key), "missing EN key '{}'", c.key);
        assert!(es.contains_key(&c.key), "missing ES key '{}'", c.key);
        assert!(
            en.contains_key(&c.continent_key),
            "missing EN continent '{}'",
            c.continent_key
        );
        assert!(
            es.contains_key(&c.continent_key),
            "missing ES continent '{}'",
            c.continent_key
        );
    }
}

#[test]
fn r2_08_foreign_impassable_uses_catalog_flag_zeroes_supply_and_clears_hachure_alpha() {
    let (mut map, mut catalog) = load_mexico_with_world();
    let world = WorldState::new_from_scenario(&map, &catalog);

    // Antarctica must have clean polar ice (Row 2 A == 0, no Sierra Madre hachures) in all modes.
    for mode in [MapMode::Political, MapMode::Terrain, MapMode::Supply] {
        let lut = build_color_lut_rgba8(&world, &map, &catalog, mode, None, Some(LocationId(91)));
        assert_eq!(
            row(&lut, 280, 2, 91),
            [0, 255, 0, 0],
            "R2-08: Antarctica Row 2 A must be 0 in {mode:?} mode"
        );
    }

    // Custom catalog test: mark TerrainId(6) passable and TerrainId(7) impassable.
    for t in &mut catalog.terrains {
        if t.id == TerrainId(6) {
            t.impassable = false;
        }
    }
    catalog.terrains.push(kuro_data::TerrainDef {
        id: TerrainId(7),
        key: "polar_ice".to_string(),
        move_cost: 10_000,
        defense_bonus_bp: 0,
        supply_penalty_bp: 10_000,
        impassable: true,
    });
    if let Some(overlay) = map.world_overlay.as_mut() {
        for c in &mut overlay.countries {
            if c.iso_a3 == "ATA" {
                c.terrain_id = 7;
            }
            if c.iso_a3 == "USA" {
                c.terrain_id = 6;
            }
        }
    }

    let Some(ata) = build_selected_location_view(&world, &map, &catalog, LocationId(91)) else {
        panic!("expected ATA view");
    };
    assert!(ata.impassable);
    assert_eq!(ata.terrain_key, "terrain_polar_ice");
    assert_eq!(ata.supply_bp, 0);
    assert_eq!(ata.control_bp, 0);

    let Some(usa) = build_selected_location_view(&world, &map, &catalog, LocationId(269)) else {
        panic!("expected USA view");
    };
    assert!(
        !usa.impassable,
        "R2-08: terrain_id 6 with impassable=false in catalog must not be hardcoded impassable"
    );
    assert_eq!(usa.supply_bp, 10_000);
    assert_eq!(usa.control_bp, 10_000);

    let lut_ter = build_color_lut_rgba8(&world, &map, &catalog, MapMode::Terrain, None, None);
    assert_eq!(
        &row(&lut_ter, 280, 0, 91)[..3],
        &[204, 214, 224],
        "R2-08: custom impassable TerrainId(7) should get polar ice tint in Terrain mode"
    );
    assert_eq!(
        &row(&lut_ter, 280, 0, 269)[..3],
        &[82, 76, 78],
        "R2-08: passable TerrainId(6) should not be hardcoded to polar ice tint"
    );
}

#[test]
fn r2_10_map_views_coordinate_helpers_and_area_weight_thresholds_are_exact() {
    use crate::map_views::{
        central_valley_state_nudge_bp, mexico_uv_bp_to_lon_lat_x100, world_area_label_weight,
        world_lon_lat_to_uv_bp,
    };
    use kuro_map::MexicoInsetBounds;

    // Exact area_px weight threshold boundaries.
    assert_eq!(world_area_label_weight(0), 6);
    assert_eq!(world_area_label_weight(9_999), 6);
    assert_eq!(world_area_label_weight(10_000), 10);
    assert_eq!(world_area_label_weight(29_999), 10);
    assert_eq!(world_area_label_weight(30_000), 14);
    assert_eq!(world_area_label_weight(99_999), 14);
    assert_eq!(world_area_label_weight(100_000), 18);
    assert_eq!(world_area_label_weight(199_999), 18);
    assert_eq!(world_area_label_weight(200_000), 22);

    // Exact UV <-> lon/lat math for Mexico inset and global equirectangular coordinates.
    let b = MexicoInsetBounds::default();
    assert_eq!(mexico_uv_bp_to_lon_lat_x100(0, 0, b), (-11_850, 3_300));
    assert_eq!(
        mexico_uv_bp_to_lon_lat_x100(10_000, 10_000, b),
        (-8_650, 1_400)
    );
    assert_eq!(
        mexico_uv_bp_to_lon_lat_x100(5_000, 5_000, b),
        (-10_250, 2_350)
    );

    assert_eq!(world_lon_lat_to_uv_bp(-18_000, 9_000), (0, 0));
    assert_eq!(world_lon_lat_to_uv_bp(0, 0), (5_000, 5_000));
    assert_eq!(world_lon_lat_to_uv_bp(18_000, -9_000), (10_000, 10_000));
    assert_eq!(world_lon_lat_to_uv_bp(-9_000, 4_500), (2_500, 2_500));

    // Central Valley separation nudges stay directional and non-zero for all 5 cluster states.
    assert_eq!(central_valley_state_nudge_bp("state_edomex"), (-110, -110));
    assert_eq!(central_valley_state_nudge_bp("state_morelos"), (0, 140));
    assert_eq!(central_valley_state_nudge_bp("state_tlaxcala"), (70, -190));
    assert_eq!(central_valley_state_nudge_bp("state_queretaro"), (40, -90));
    assert_eq!(central_valley_state_nudge_bp("state_guanajuato"), (-70, 0));
    assert_eq!(central_valley_state_nudge_bp("state_cdmx"), (0, 0));
}
