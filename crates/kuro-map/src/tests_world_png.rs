//! Negative PNG integrity, OOM limit, metadata validation, and span-decoder tests (`R2-01..R2-04`, `R2-10`).

use crate::world_overlay::WorldOverlayData;
use crate::{MapLoadError, MapStaticData};
use std::path::PathBuf;

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut buf, width, height);
        encoder.set_color(png::ColorType::Rgba);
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

fn minimal_meta(width: u32, height: u32) -> String {
    format!(
        r#"(
    width: {width},
    height: {height},
    mexico_inset: (
        lon_min_x100: -11850,
        lon_max_x100: -8650,
        lat_min_x100: 1400,
        lat_max_x100: 3300,
        base_count: 84,
    ),
    countries: [
        (id: 84, iso_a3: "AAA", key: "country_aaa", continent_key: "continent_europe", centroid_lon_x100: 0, centroid_lat_x100: 0, color_rgb: (120, 130, 140), terrain_id: 1, area_px: 2),
        (id: 85, iso_a3: "BBB", key: "country_bbb", continent_key: "continent_asia", centroid_lon_x100: 9000, centroid_lat_x100: 3000, color_rgb: (150, 110, 100), terrain_id: 2, area_px: 1),
    ],
)"#
    )
}

fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn push_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(chunk_type);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32_ieee(&crc_input).to_be_bytes());
}

fn find_chunk_span(png_bytes: &[u8], target: &[u8; 4]) -> Option<(usize, usize)> {
    let mut pos = 8usize;
    while pos + 12 <= png_bytes.len() {
        let len = u32::from_be_bytes([
            png_bytes[pos],
            png_bytes[pos + 1],
            png_bytes[pos + 2],
            png_bytes[pos + 3],
        ]) as usize;
        let kind = &png_bytes[pos + 4..pos + 8];
        let total = 12 + len;
        if pos + total > png_bytes.len() {
            return None;
        }
        if kind == target {
            return Some((pos, pos + total));
        }
        pos += total;
    }
    None
}

fn crafted_ihdr_png(width: u32, height: u32, interlace: u8) -> Vec<u8> {
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(interlace);
    push_png_chunk(&mut out, b"IHDR", &ihdr);
    push_png_chunk(&mut out, b"IEND", &[]);
    out
}

#[test]
fn r2_01_rejects_truncated_iend_idat_crc_corrupted_adler32_and_interlaced_png() {
    let meta = minimal_meta(2, 2);
    let rgba = [84, 0, 0, 255, 85, 0, 0, 255, 255, 255, 0, 0, 255, 255, 0, 0];
    let valid_png = encode_rgba_png(2, 2, &rgba);

    // 1. Truncated IEND (strip last 12 bytes).
    let truncated_iend = &valid_png[..valid_png.len() - 12];
    assert!(
        matches!(
            WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta, truncated_iend, 84),
            Err(MapLoadError::Invalid { .. })
        ),
        "R2-01: PNG with stripped IEND must be rejected"
    );

    // 2. Truncated IEND + final IDAT CRC (strip last 16 bytes).
    let truncated_crc = &valid_png[..valid_png.len() - 16];
    assert!(
        matches!(
            WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta, truncated_crc, 84),
            Err(MapLoadError::Invalid { .. })
        ),
        "R2-01: PNG with truncated final IDAT CRC must be rejected"
    );

    // 3. Corrupted zlib Adler-32 inside IDAT (recompute valid IDAT CRC so ONLY Adler-32 fails).
    let Some((idat_start, idat_end)) = find_chunk_span(&valid_png, b"IDAT") else {
        panic!("test PNG missing IDAT chunk");
    };
    let mut bad_adler_png = valid_png.clone();
    let adler_byte_idx = idat_end - 5; // last byte of IDAT payload (Adler-32)
    bad_adler_png[adler_byte_idx] ^= 0xFF;
    let recomputed_crc = crc32_ieee(&bad_adler_png[idat_start + 4..idat_end - 4]);
    bad_adler_png[idat_end - 4..idat_end].copy_from_slice(&recomputed_crc.to_be_bytes());
    assert!(
        matches!(
            WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta, &bad_adler_png, 84),
            Err(MapLoadError::Invalid { .. })
        ),
        "R2-01: PNG with corrupted zlib Adler-32 must be rejected"
    );

    // 4. Corrupted IDAT CRC-32 with intact IEND.
    let mut bad_crc_png = valid_png.clone();
    bad_crc_png[idat_end - 1] ^= 0x01;
    assert!(
        matches!(
            WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta, &bad_crc_png, 84),
            Err(MapLoadError::Invalid { .. })
        ),
        "R2-01: PNG with corrupted IDAT CRC-32 must be rejected"
    );

    // 5. Interlaced PNG (Adam7): flip IHDR interlace byte on valid PNG and recompute IHDR CRC.
    let Some((ihdr_start, ihdr_end)) = find_chunk_span(&valid_png, b"IHDR") else {
        panic!("test PNG missing IHDR chunk");
    };
    let mut interlaced_png = valid_png;
    interlaced_png[ihdr_start + 8 + 12] = 1; // Adam7 interlace flag
    let ihdr_crc = crc32_ieee(&interlaced_png[ihdr_start + 4..ihdr_end - 4]);
    interlaced_png[ihdr_end - 4..ihdr_end].copy_from_slice(&ihdr_crc.to_be_bytes());
    assert!(
        matches!(
            WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta, &interlaced_png, 84),
            Err(MapLoadError::Invalid { ref message, .. }) if message.contains("interlaced")
        ),
        "R2-01: interlaced PNG must be rejected"
    );
}

#[test]
fn r2_02_rejects_oversized_100k_by_100k_header_without_oom() {
    let huge_meta = minimal_meta(100_000, 100_000);
    let huge_png = crafted_ihdr_png(100_000, 100_000, 0);
    let res = WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &huge_meta, &huge_png, 84);
    assert!(
        matches!(res, Err(MapLoadError::Invalid { .. })),
        "R2-02: 100_000 x 100_000 world overlay must fail cleanly without OOM, got {res:?}"
    );
    let direct = crate::world_png::decode_world_ids_png("i", &huge_png, 100_000, 100_000, 84, 2);
    assert!(
        matches!(direct, Err(MapLoadError::Invalid { ref message, .. }) if message.contains("exceeds max")),
        "R2-02: direct decode_world_ids_png must enforce MAX_WORLD_PIXELS, got {direct:?}"
    );
    // Exact MAX_WORLD_PIXELS (16_384 x 8_192) passes the cap and fails on empty PNG header.
    let at_cap = crate::world_png::decode_world_ids_png("i", &[], 16_384, 8_192, 84, 2);
    assert!(
        matches!(at_cap, Err(MapLoadError::Invalid { ref message, .. }) if message.contains("header decode"))
    );
    // Zero width or zero height fails direct decode cleanly.
    assert!(matches!(
        crate::world_png::decode_world_ids_png("i", &[], 0, 2, 84, 2),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("non-zero")
    ));
    assert!(matches!(
        crate::world_png::decode_world_ids_png("i", &[], 2, 0, 84, 2),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("non-zero")
    ));
}

#[test]
fn r2_03_rejects_duplicate_keys_zero_area_oob_centroid_whitespace_nonbinary_alpha_and_opaque_sentinel(
) {
    let base_meta = minimal_meta(2, 2);
    let valid_rgba = [84, 0, 0, 255, 85, 0, 0, 255, 255, 255, 0, 0, 255, 255, 0, 0];
    let valid_png = encode_rgba_png(2, 2, &valid_rgba);

    // Duplicate iso_a3.
    let dup_iso = base_meta.replace(r#"iso_a3: "BBB""#, r#"iso_a3: "AAA""#);
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &dup_iso, &valid_png, 84),
        Err(MapLoadError::Invalid { .. })
    ));

    // Duplicate key.
    let dup_key = base_meta.replace(r#"key: "country_bbb""#, r#"key: "country_aaa""#);
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &dup_key, &valid_png, 84),
        Err(MapLoadError::Invalid { .. })
    ));

    // area_px == 0.
    let zero_area = base_meta.replace("area_px: 2", "area_px: 0");
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &zero_area, &valid_png, 84),
        Err(MapLoadError::Invalid { .. })
    ));

    // Out-of-range centroid lon / lat.
    for bad_centroid in [
        base_meta.replace("centroid_lon_x100: 0", "centroid_lon_x100: 18001"),
        base_meta.replace("centroid_lon_x100: 0", "centroid_lon_x100: -18001"),
        base_meta.replace("centroid_lat_x100: 0", "centroid_lat_x100: 9001"),
        base_meta.replace("centroid_lat_x100: 0", "centroid_lat_x100: -9001"),
    ] {
        assert!(matches!(
            WorldOverlayData::from_meta_and_png_bytes(
                None,
                "m",
                "i",
                &bad_centroid,
                &valid_png,
                84
            ),
            Err(MapLoadError::Invalid { .. })
        ));
    }

    // Whitespace-only strings.
    for bad_ws in [
        base_meta.replace(r#"iso_a3: "AAA""#, r#"iso_a3: "   ""#),
        base_meta.replace(r#"key: "country_aaa""#, r#"key: " \t ""#),
        base_meta.replace(
            r#"continent_key: "continent_europe""#,
            r#"continent_key: "  ""#,
        ),
    ] {
        assert!(matches!(
            WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &bad_ws, &valid_png, 84),
            Err(MapLoadError::Invalid { .. })
        ));
    }

    // Non-binary alpha (e.g. anti-aliased alpha 127 or 128).
    for alpha in [1u8, 127, 128, 254] {
        let aa_png = encode_rgba_png(
            2,
            2,
            &[
                84, 0, 0, alpha, 85, 0, 0, 255, 255, 255, 0, 0, 255, 255, 0, 0,
            ],
        );
        assert!(
            matches!(
                WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &base_meta, &aa_png, 84),
                Err(MapLoadError::Invalid { .. })
            ),
            "R2-03: non-binary alpha {alpha} must be rejected"
        );
    }

    // Opaque sentinel 0xFFFF ([255, 255, 0, 255]).
    let opaque_sentinel_png = encode_rgba_png(
        2,
        2,
        &[
            84, 0, 0, 255, 85, 0, 0, 255, 255, 255, 0, 0, 255, 255, 0, 255,
        ],
    );
    assert!(
        matches!(
            WorldOverlayData::from_meta_and_png_bytes(
                None,
                "m",
                "i",
                &base_meta,
                &opaque_sentinel_png,
                84
            ),
            Err(MapLoadError::Invalid { .. })
        ),
        "R2-03: opaque sentinel 0xFFFF must be rejected"
    );
}

#[test]
fn r2_04_pick_location_at_lon_lat_x100_picks_all_6_mexican_cities_without_world_overlay() {
    let map_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data")
        .join("maps")
        .join("mexico");
    let Ok(map) = MapStaticData::load_compiled_dir(&map_dir) else {
        panic!("load_compiled_dir must load Mexico map without world overlay");
    };
    assert!(map.world_overlay.is_none());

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
        assert!(
            picked.is_some(),
            "R2-04: {expected_key} must pick cleanly even when world_overlay == None"
        );
        if let Some(loc) = picked {
            assert_eq!(map.loc_keys[loc.0 as usize], expected_key);
        }
    }
    // Foreign location outside Mexico returns None cleanly when world_overlay == None.
    assert_eq!(map.pick_location_at_lon_lat_x100(-9_832, 3_908), None);
}

#[test]
fn r2_10_non_256_multiple_width_and_single_corrupt_pixel_in_256_span() {
    let meta = minimal_meta(260, 2);

    // Valid 260x2 PNG: row 0 all id=84, row 1 all ocean except tail id=85.
    let mut valid_rgba = vec![0u8; 260 * 2 * 4];
    for x in 0..260 {
        let p = x * 4;
        valid_rgba[p..p + 4].copy_from_slice(&[84, 0, 0, 255]);
    }
    for x in 0..260 {
        let p = (260 + x) * 4;
        if x == 259 {
            valid_rgba[p..p + 4].copy_from_slice(&[85, 0, 0, 255]);
        } else {
            valid_rgba[p..p + 4].copy_from_slice(&[255, 255, 0, 0]);
        }
    }
    let ok_png = encode_rgba_png(260, 2, &valid_rgba);
    let ok = WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta, &ok_png, 84);
    assert!(ok.is_ok(), "valid 260x2 PNG must load: {ok:?}");
    if let Ok(ov) = ok {
        assert_eq!(ov.world_ids_raster.len(), 520);
        assert_eq!(ov.world_ids_raster[0], 84);
        assert_eq!(ov.world_ids_raster[259], 84);
        assert_eq!(ov.world_ids_raster[260], crate::NO_LOCATION_ID);
        assert_eq!(ov.world_ids_raster[519], 85);
    }

    // Corrupt a single pixel at critical indices inside the 256-px span and 4-px tail.
    for bad_x in [0usize, 1, 15, 16, 63, 64, 127, 128, 255, 258] {
        let mut corrupt = valid_rgba.clone();
        let p = bad_x * 4;
        corrupt[p..p + 4].copy_from_slice(&[84, 0, 0, 128]); // bad alpha
        let bad_png = encode_rgba_png(260, 2, &corrupt);
        let expected_xy = format!("({bad_x}, 0)");
        assert!(
            matches!(
                WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta, &bad_png, 84),
                Err(MapLoadError::Invalid { ref message, .. }) if message.contains(&expected_xy)
            ),
            "single corrupt pixel at x={bad_x} inside 260px row must report {expected_xy}"
        );
    }

    // Periodic non-uniform 512x1 row (left 128px == right 128px) verifies full is_uniform_rgba + c256_idx*256.
    let meta512 = minimal_meta(512, 1);
    let mut periodic = vec![0u8; 512 * 4];
    for x in 0..512 {
        let px = if x % 2 == 0 {
            [84, 0, 0, 255]
        } else {
            [85, 0, 0, 255]
        };
        periodic[x * 4..x * 4 + 4].copy_from_slice(&px);
    }
    let periodic_png = encode_rgba_png(512, 1, &periodic);
    let Ok(ov512) =
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta512, &periodic_png, 84)
    else {
        panic!("periodic 512x1 PNG must decode cleanly");
    };
    assert_eq!(ov512.world_ids_raster[0], 84);
    assert_eq!(ov512.world_ids_raster[1], 85);
    assert_eq!(ov512.world_ids_raster[257], 85);

    periodic[260 * 4..260 * 4 + 4].copy_from_slice(&[84, 0, 0, 128]);
    let bad512_png = encode_rgba_png(512, 1, &periodic);
    assert!(matches!(
        WorldOverlayData::from_meta_and_png_bytes(None, "m", "i", &meta512, &bad512_png, 84),
        Err(MapLoadError::Invalid { ref message, .. }) if message.contains("(260, 0)")
    ));
}
