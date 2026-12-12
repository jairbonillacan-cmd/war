//! Tests for `WorldOverlayData` validation, fast loading, unified picking, and antimeridian wrap.

use crate::world_overlay::{find_world_dir_in, WorldOverlayData};
use crate::{find_world_map_dir, MapLoadError, MapStaticData, NO_LOCATION_ID};
use kuro_types::LocationId;
use std::path::PathBuf;
use std::time::Instant;

fn encode_test_png(width: u32, height: u32, rgba: &[u8], color_type: png::ColorType) -> Vec<u8> {
    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut buf, width, height);
        encoder.set_color(color_type);
        encoder.set_depth(png::BitDepth::Eight);
        let Ok(mut writer) = encoder.write_header() else {
            panic!("failed to write test PNG header");
        };
        if let Err(err) = writer.write_image_data(rgba) {
            panic!("failed to write test PNG image data: {err}");
        }
    }
    buf
}

fn minimal_world_meta(width: u32, height: u32, base_count: u16, terrain_id: u8) -> String {
    let id0 = base_count;
    let id1 = base_count + 1;
    format!(
        r#"(
    width: {width},
    height: {height},
    mexico_inset: (
        lon_min_x100: -11850,
        lon_max_x100: -8650,
        lat_min_x100: 1400,
        lat_max_x100: 3300,
        base_count: {base_count},
    ),
    countries: [
        (id: {id0}, iso_a3: "AAA", key: "country_aaa", continent_key: "continent_europe", centroid_lon_x100: 0, centroid_lat_x100: 0, color_rgb: (120, 130, 140), terrain_id: {terrain_id}, area_px: 2),
        (id: {id1}, iso_a3: "BBB", key: "country_bbb", continent_key: "continent_asia", centroid_lon_x100: 9000, centroid_lat_x100: 3000, color_rgb: (150, 110, 100), terrain_id: 2, area_px: 1),
    ],
)"#
    )
}

#[test]
fn load_mexico_compiled_loads_world_overlay_fast_and_picks_mexico_world_ocean_antimeridian() {
    let Some(world_dir) = find_world_map_dir() else {
        panic!("find_world_map_dir must locate data/maps/world_mvp");
    };
    assert!(world_dir.join("world_meta.ron").is_file());
    assert!(world_dir.join("world_ids.png").is_file());

    let t0 = Instant::now();
    let res = MapStaticData::load_mexico_compiled();
    let load_ms = t0.elapsed().as_millis();
    assert!(res.is_ok(), "load_mexico_compiled failed: {res:?}");
    assert!(
        load_ms < 80,
        "load_mexico_compiled (Mexico + World 4096x2048 PNG) took {load_ms} ms (limit < 80 ms)"
    );

    let Ok((_dir, map)) = res else {
        return;
    };
    assert_eq!(map.location_count, 84);
    assert_eq!(map.total_location_count(), 280);
    let Some(overlay) = map.world_overlay.as_ref() else {
        panic!("expected world_overlay attached to compiled Mexico map");
    };
    assert_eq!(overlay.width, 4096);
    assert_eq!(overlay.height, 2048);
    assert_eq!(overlay.countries.len(), 196);
    assert_eq!(overlay.mexico_inset.base_count, 84);
    assert_eq!(overlay.mexico_inset.lon_min_x100, -11_850);
    assert_eq!(overlay.mexico_inset.lon_max_x100, -8_650);
    assert_eq!(overlay.mexico_inset.lat_min_x100, 1_400);
    assert_eq!(overlay.mexico_inset.lat_max_x100, 3_300);

    // 6 real Mexican cities resolve into the high-detail Mexico inset (0..83).
    let mexico_cities = [
        (-9_913, 1_943, "loc_cdmx"),
        (-10_031, 2_568, "loc_monterrey"),
        (-9_613, 1_918, "loc_veracruz"),
        (-10_335, 2_067, "loc_guadalajara"),
        (-11_703, 3_251, "loc_tijuana"),
        (-8_962, 2_097, "loc_merida"),
    ];
    for (lon_x100, lat_x100, expected_key) in mexico_cities {
        let picked = map.pick_location_at_lon_lat_x100(lon_x100, lat_x100);
        assert!(picked.is_some(), "expected land pick for {expected_key}");
        if let Some(loc) = picked {
            assert!(
                loc.0 < 84,
                "{expected_key} picked foreign id {} instead of Mexico",
                loc.0
            );
            assert_eq!(map.loc_keys[loc.0 as usize], expected_key);
        }
    }

    // 15 major world nations (including Guatemala & Belize inside the Mexico bbox!) resolve cleanly.
    let world_probes = [
        (-9_832, 3_908, "USA"),
        (-11_977, 5_903, "CAN"),
        (-9_067, 1_516, "GTM"),
        (-8_874, 1_736, "BLZ"),
        (-7_652, 2_062, "CUB"),
        (-4_901, -1_235, "BRA"),
        (-338, 4_004, "ESP"),
        (242, 4_673, "FRA"),
        (-163, 5_270, "GBR"),
        (954, 5_121, "DEU"),
        (9_445, 6_360, "RUS"),
        (10_957, 3_248, "CHN"),
        (13_954, 3_679, "JPN"),
        (13_216, -2_308, "AUS"),
        (10_350, -7_802, "ATA"),
    ];
    for (lon_x100, lat_x100, expected_iso) in world_probes {
        let picked = map.pick_location_at_lon_lat_x100(lon_x100, lat_x100);
        assert!(picked.is_some(), "expected pick for {expected_iso}");
        if let Some(loc) = picked {
            let country = map.world_country(loc);
            assert!(
                country.is_some(),
                "{expected_iso} picked non-foreign id {}",
                loc.0
            );
            if let Some(c) = country {
                assert_eq!(c.iso_a3, expected_iso);
            }
        }
    }

    // All 196 foreign country centroids round-trip to their exact country ID.
    for country in &overlay.countries {
        let picked =
            map.pick_location_at_lon_lat_x100(country.centroid_lon_x100, country.centroid_lat_x100);
        assert_eq!(
            picked,
            Some(LocationId(u32::from(country.id))),
            "centroid round-trip failed for {} (id={})",
            country.iso_a3,
            country.id
        );
    }

    // Open Pacific and Atlantic oceans return None (including ocean inside Mexico inset bbox).
    for (lon_x100, lat_x100, label) in [
        (-14_000, 0, "Central Pacific"),
        (-11_500, 1_800, "Pacific inside Mexico bbox"),
        (-3_500, 2_500, "Central Atlantic"),
        (7_500, -3_000, "Indian Ocean"),
    ] {
        assert_eq!(
            map.pick_location_at_lon_lat_x100(lon_x100, lat_x100),
            None,
            "expected None for {label}"
        );
    }

    // Antimeridian ±180° wrapping stays seamless and consistent.
    assert_eq!(
        map.pick_location_at_lon_lat_x100(18_000, 0),
        map.pick_location_at_lon_lat_x100(-18_000, 0)
    );
    assert_eq!(
        map.pick_location_at_lon_lat_x100(-9_913 + 36_000, 1_943),
        map.pick_location_at_lon_lat_x100(-9_913, 1_943)
    );
    assert_eq!(
        map.pick_location_at_lon_lat_x100(-9_913 - 36_000, 1_943),
        map.pick_location_at_lon_lat_x100(-9_913, 1_943)
    );
    // Fiji (+178.04°) and Tonga (-175.23°) wrap identically across ±360°.
    assert_eq!(
        map.pick_location_at_lon_lat_x100(17_804 - 36_000, -1_780),
        map.pick_location_at_lon_lat_x100(17_804, -1_780)
    );
    assert_eq!(
        map.pick_location_at_lon_lat_x100(-17_523 + 36_000, -2_114),
        map.pick_location_at_lon_lat_x100(-17_523, -2_114)
    );
    // Extreme i32 inputs never panic or overflow.
    let _ = map.pick_location_at_lon_lat_x100(i32::MAX, i32::MAX);
    let _ = map.pick_location_at_lon_lat_x100(i32::MIN, i32::MIN);
}

#[test]
fn world_overlay_validation_rejects_corrupt_meta_and_png_inputs() {
    let valid_meta = minimal_world_meta(2, 2, 84, 1);
    let valid_rgba: Vec<u8> = vec![
        84, 0, 0, 255, // id 84
        85, 0, 0, 255, // id 85
        255, 255, 0, 0, // ocean (A=0)
        255, 255, 0, 255, // explicit NO_LOCATION_ID
    ];
    let valid_png = encode_test_png(2, 2, &valid_rgba, png::ColorType::Rgba);

    let ok = WorldOverlayData::from_meta_and_png_bytes(
        None,
        "world_meta.ron",
        "world_ids.png",
        &valid_meta,
        &valid_png,
        84,
    );
    assert!(
        ok.is_ok(),
        "valid synthetic world overlay must pass: {ok:?}"
    );
    if let Ok(ov) = ok {
        assert_eq!(
            ov.world_ids_raster,
            vec![84, 85, NO_LOCATION_ID, NO_LOCATION_ID]
        );
    }

    // Mismatched base_count != mexico_loc_count.
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &valid_meta, &valid_png, 80),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("base_count")
    ));

    // Invalid terrain_id > 6.
    let bad_terrain = minimal_world_meta(2, 2, 84, 7);
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &bad_terrain, &valid_png, 84),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("terrain_id")
    ));

    // Non-sequential country ID.
    let non_seq = valid_meta.replace("(id: 85,", "(id: 86,");
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &non_seq, &valid_png, 84),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("sequential")
    ));

    // Wrong PNG dimensions.
    let wrong_dim_png = encode_test_png(1, 1, &[84, 0, 0, 255], png::ColorType::Rgba);
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &valid_meta, &wrong_dim_png, 84),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("dimensions")
    ));

    // Wrong PNG color type (RGB instead of RGBA).
    let rgb_png = encode_test_png(2, 2, &[0; 12], png::ColorType::Rgb);
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &valid_meta, &rgb_png, 84),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("RGBA8")
    ));

    // Out-of-bounds raster pixel ID (< base_count and >= base_count + countries.len()).
    for (tag, bad_id) in [("below_base", 83u16), ("above_end", 86u16)] {
        let [lo, hi] = bad_id.to_le_bytes();
        let bad_png = encode_test_png(
            2,
            2,
            &[
                lo, hi, 0, 255, 85, 0, 0, 255, 255, 255, 0, 0, 255, 255, 0, 0,
            ],
            png::ColorType::Rgba,
        );
        let res =
            WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &valid_meta, &bad_png, 84);
        assert!(
            matches!(res, Err(MapLoadError::Invalid { ref message, .. }) if message.contains("out-of-bounds")),
            "case '{tag}' must reject id {bad_id}, got {res:?}"
        );
    }

    // Missing directory returns None from candidate lookup.
    assert_eq!(
        find_world_dir_in(&[PathBuf::from("nonexistent_world_dir")]),
        None
    );
}
