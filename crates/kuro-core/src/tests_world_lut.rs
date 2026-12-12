//! Unified 280-entry LUT, 3-tier geographic labels, and foreign country inspector tests.

use super::*;
use kuro_types::MapMode;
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
    assert_eq!(row(&lut_pol, 280, 2, 91), [0, 255, 0, 255]); // hovered + impassable Antarctica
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

    // Antarctica (LocationId(91)) is foreign AND impassable.
    let Some(ata) = build_selected_location_view(&world, &map, &catalog, LocationId(91)) else {
        panic!("expected inspector view for Antarctica");
    };
    assert!(ata.is_foreign);
    assert_eq!(ata.iso_a3, "ATA");
    assert_eq!(ata.continent_key, "continent_antarctica");
    assert!(ata.impassable);

    // Out-of-bounds id (280) returns None.
    assert!(build_selected_location_view(&world, &map, &catalog, LocationId(280)).is_none());
}
