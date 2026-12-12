//! Simple Global World Overlay loader (`data/maps/world_mvp/`) for the 3D Globe <-> Flat Map.
//!
//! Reads `world_meta.ron` + lossless `4096x2048` RGBA8 `world_ids.png` (`R = id & 0xFF`,
//! `G = (id >> 8) & 0xFF`, `A = 0` or `0xFFFF` for ocean / Mexico inset interior) in pure
//! integer Rust with zero floating-point arithmetic.

use crate::{MapLoadError, NO_LOCATION_ID};
use png::{BitDepth, ColorType, Decoder};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Geographic bounds of the high-detail Mexico inset inside the global equirectangular raster.
/// All coordinates are fixed-point degrees multiplied by 100 (`-11850` == `-118.50°`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MexicoInsetBounds {
    pub lon_min_x100: i32,
    pub lon_max_x100: i32,
    pub lat_min_x100: i32,
    pub lat_max_x100: i32,
    pub base_count: u16,
}

impl Default for MexicoInsetBounds {
    fn default() -> Self {
        Self {
            lon_min_x100: -11_850,
            lon_max_x100: -8_650,
            lat_min_x100: 1_400,
            lat_max_x100: 3_300,
            base_count: 84,
        }
    }
}

/// Static metadata for one foreign sovereign nation in the Simple World layer (`id: 84..279`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorldCountryMeta {
    pub id: u16,
    pub iso_a3: String,
    pub key: String,
    pub continent_key: String,
    pub centroid_lon_x100: i32,
    pub centroid_lat_x100: i32,
    pub color_rgb: [u8; 3],
    pub terrain_id: u8,
    pub area_px: u32,
}

/// Loaded and validated global simple-world overlay attached to `MapStaticData`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldOverlayData {
    pub world_dir: Option<PathBuf>,
    pub width: u32,
    pub height: u32,
    pub mexico_inset: MexicoInsetBounds,
    pub countries: Vec<WorldCountryMeta>,
    pub world_ids_raster: Vec<u16>,
}

#[derive(Clone, Debug, Deserialize)]
struct WorldMetaFile {
    width: u32,
    height: u32,
    mexico_inset: MexicoInsetBounds,
    countries: Vec<WorldCountryMeta>,
}

fn invalid(path: &str, message: impl Into<String>) -> MapLoadError {
    MapLoadError::Invalid {
        path: path.to_string(),
        message: message.into(),
    }
}

/// Resolves `data/maps/world_mvp/` whether run from repo root, `client-godot/`, or `crates/<crate>/`.
pub fn find_world_map_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("data").join("maps").join("world_mvp"),
        PathBuf::from("..")
            .join("data")
            .join("maps")
            .join("world_mvp"),
        PathBuf::from("..")
            .join("..")
            .join("data")
            .join("maps")
            .join("world_mvp"),
    ];
    find_world_dir_in(&candidates)
}

pub(crate) fn find_world_dir_in(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .find(|c| c.join("world_meta.ron").is_file() && c.join("world_ids.png").is_file())
        .cloned()
}

/// Attempts to load sibling `../world_mvp` relative to a compiled Mexico directory,
/// falling back to `find_world_map_dir()`. Returns `Ok(None)` when no world overlay exists.
pub(crate) fn load_sibling_world_overlay(
    mexico_dir: &Path,
    mexico_loc_count: u32,
) -> Result<Option<WorldOverlayData>, MapLoadError> {
    if let Some(parent) = mexico_dir.parent() {
        let sibling = parent.join("world_mvp");
        if sibling.is_dir() {
            return WorldOverlayData::load_dir(&sibling, mexico_loc_count).map(Some);
        }
    }
    match find_world_map_dir() {
        Some(dir) => WorldOverlayData::load_dir(&dir, mexico_loc_count).map(Some),
        None => Ok(None),
    }
}

impl WorldOverlayData {
    /// Loads and validates `world_meta.ron` + `world_ids.png` from `dir`.
    pub fn load_dir(dir: &Path, mexico_loc_count: u32) -> Result<Self, MapLoadError> {
        let meta_path = dir.join("world_meta.ron");
        let ids_path = dir.join("world_ids.png");
        let meta_path_str = meta_path.display().to_string();
        let ids_path_str = ids_path.display().to_string();

        let meta_raw = fs::read_to_string(&meta_path).map_err(|source| MapLoadError::Io {
            path: meta_path_str.clone(),
            source,
        })?;
        let png_bytes = fs::read(&ids_path).map_err(|source| MapLoadError::Io {
            path: ids_path_str.clone(),
            source,
        })?;

        Self::from_meta_and_png_bytes(
            Some(dir.to_path_buf()),
            &meta_path_str,
            &ids_path_str,
            &meta_raw,
            &png_bytes,
            mexico_loc_count,
        )
    }

    pub(crate) fn from_meta_and_png_bytes(
        world_dir: Option<PathBuf>,
        meta_path: &str,
        ids_path: &str,
        meta_raw: &str,
        png_bytes: &[u8],
        mexico_loc_count: u32,
    ) -> Result<Self, MapLoadError> {
        let meta: WorldMetaFile =
            ron::from_str(meta_raw).map_err(|err| MapLoadError::RonParse {
                path: meta_path.to_string(),
                message: format!(
                    "line {}, col {}: {}",
                    err.span.start.line, err.span.start.col, err.code
                ),
            })?;

        validate_world_meta(meta_path, &meta, mexico_loc_count)?;
        let world_ids_raster = decode_world_ids_png(
            ids_path,
            png_bytes,
            meta.width,
            meta.height,
            meta.mexico_inset.base_count,
            meta.countries.len(),
        )?;

        Ok(Self {
            world_dir,
            width: meta.width,
            height: meta.height,
            mexico_inset: meta.mexico_inset,
            countries: meta.countries,
            world_ids_raster,
        })
    }
}

fn validate_world_meta(
    path: &str,
    meta: &WorldMetaFile,
    mexico_loc_count: u32,
) -> Result<(), MapLoadError> {
    if meta.width == 0 || meta.height == 0 {
        return Err(invalid(path, "world overlay dimensions must be non-zero"));
    }
    let _ = (meta.width as usize)
        .checked_mul(meta.height as usize)
        .ok_or_else(|| invalid(path, "world overlay dimensions overflow pixel count"))?;

    let b = meta.mexico_inset;
    if b.lon_min_x100 >= b.lon_max_x100
        || b.lat_min_x100 >= b.lat_max_x100
        || b.lon_min_x100 < -18_000
        || b.lon_max_x100 > 18_000
        || b.lat_min_x100 < -9_000
        || b.lat_max_x100 > 9_000
    {
        return Err(invalid(path, format!("invalid mexico_inset bounds {b:?}")));
    }
    if u32::from(b.base_count) != mexico_loc_count {
        return Err(invalid(
            path,
            format!(
                "mexico_inset.base_count ({}) != {mexico_loc_count}",
                b.base_count
            ),
        ));
    }
    if meta.countries.is_empty() {
        return Err(invalid(path, "world overlay must contain >= 1 country"));
    }
    let total_end = usize::from(b.base_count)
        .checked_add(meta.countries.len())
        .ok_or_else(|| invalid(path, "world country count overflow"))?;
    if total_end > usize::from(NO_LOCATION_ID) {
        return Err(invalid(
            path,
            format!("total count {total_end} > {NO_LOCATION_ID}"),
        ));
    }

    for (idx, c) in meta.countries.iter().enumerate() {
        let exp = usize::from(b.base_count) + idx;
        if usize::from(c.id) != exp {
            return Err(invalid(
                path,
                format!("country '{}' id {} != sequential {exp}", c.iso_a3, c.id),
            ));
        }
        if c.terrain_id > 6 {
            return Err(invalid(
                path,
                format!("country '{}' terrain_id {} > 6", c.iso_a3, c.terrain_id),
            ));
        }
        if c.iso_a3.is_empty() || c.key.is_empty() || c.continent_key.is_empty() {
            return Err(invalid(path, format!("country id {} has empty key", c.id)));
        }
    }
    Ok(())
}

/// 256 consecutive ocean / Mexico-interior RGBA8 pixels (`[255, 255, 0, 0]` repeated 256 times).
const OCEAN_256PX_RGBA: [u8; 1024] = {
    let mut buf = [0u8; 1024];
    let mut i = 0;
    while i < 1024 {
        buf[i] = 255;
        buf[i + 1] = 255;
        i += 4;
    }
    buf
};

const OCEAN_256PX_U16: [u16; 256] = [NO_LOCATION_ID; 256];

#[inline]
fn is_uniform_rgba(slice: &[u8]) -> bool {
    let mut step = slice.len() / 2;
    while step >= 4 {
        if slice[..step] != slice[step..step * 2] {
            return false;
        }
        step /= 2;
    }
    true
}

fn decode_pow2_span(
    ids_path: &str,
    slice: &[u8],
    x0: usize,
    y: u32,
    valid_range: (u16, usize),
    raster: &mut Vec<u16>,
) -> Result<(), MapLoadError> {
    let px_count = slice.len() / 4;
    if slice == &OCEAN_256PX_RGBA[..slice.len()] {
        raster.extend_from_slice(&OCEAN_256PX_U16[..px_count]);
        return Ok(());
    }
    if px_count >= 16 && is_uniform_rgba(slice) {
        let raw_id = decode_rgba_pixel(
            ids_path,
            (x0, y),
            [slice[0], slice[1], slice[2], slice[3]],
            valid_range,
        )?;
        let fill_buf = [raw_id; 256];
        raster.extend_from_slice(&fill_buf[..px_count]);
        return Ok(());
    }
    if px_count > 16 {
        let quarter = slice.len() / 4;
        for q in 0..4 {
            let sub = &slice[q * quarter..(q + 1) * quarter];
            decode_pow2_span(
                ids_path,
                sub,
                x0 + q * (px_count / 4),
                y,
                valid_range,
                raster,
            )?;
        }
        return Ok(());
    }
    for (k, &px) in slice.as_chunks::<4>().0.iter().enumerate() {
        raster.push(decode_rgba_pixel(ids_path, (x0 + k, y), px, valid_range)?);
    }
    Ok(())
}

#[inline]
fn decode_rgba_pixel(
    ids_path: &str,
    xy: (usize, u32),
    px: [u8; 4],
    valid_range: (u16, usize),
) -> Result<u16, MapLoadError> {
    let raw_id = if px[3] == 0 {
        NO_LOCATION_ID
    } else {
        u16::from_le_bytes([px[0], px[1]])
    };
    if raw_id != NO_LOCATION_ID && (raw_id < valid_range.0 || usize::from(raw_id) >= valid_range.1)
    {
        return Err(invalid(
            ids_path,
            format!(
                "world raster pixel ({}, {}) has out-of-bounds id {raw_id} (expected {}..{} or {NO_LOCATION_ID})",
                xy.0, xy.1, valid_range.0, valid_range.1
            ),
        ));
    }
    Ok(raw_id)
}

fn decode_world_ids_png(
    ids_path: &str,
    png_bytes: &[u8],
    expected_width: u32,
    expected_height: u32,
    base_count: u16,
    country_count: usize,
) -> Result<Vec<u16>, MapLoadError> {
    let decoder = Decoder::new(Cursor::new(png_bytes));
    let mut reader = decoder
        .read_info()
        .map_err(|err| invalid(ids_path, format!("PNG header decode failed: {err}")))?;

    let info = reader.info();
    if info.width != expected_width || info.height != expected_height {
        return Err(invalid(
            ids_path,
            format!(
                "PNG dimensions {}x{} do not match world_meta.ron {}x{}",
                info.width, info.height, expected_width, expected_height
            ),
        ));
    }
    if info.color_type != ColorType::Rgba || info.bit_depth != BitDepth::Eight {
        return Err(invalid(
            ids_path,
            format!(
                "expected RGBA8 PNG, got {:?} {:?}",
                info.color_type, info.bit_depth
            ),
        ));
    }
    if info.interlaced {
        return Err(invalid(
            ids_path,
            "interlaced PNG is not supported for world_ids.png",
        ));
    }

    let width = expected_width as usize;
    let pixel_count = width * (expected_height as usize);
    let expected_row_bytes = width * 4;
    let valid_range = (base_count, usize::from(base_count) + country_count);
    let mut raster = Vec::with_capacity(pixel_count);

    for y in 0..expected_height {
        let Some(row) = reader
            .next_row()
            .map_err(|err| invalid(ids_path, format!("PNG decode failed at row {y}: {err}")))?
        else {
            return Err(invalid(
                ids_path,
                format!("PNG ended prematurely at row {y} of {expected_height}"),
            ));
        };
        let data = row.data();
        if data.len() != expected_row_bytes {
            return Err(invalid(
                ids_path,
                format!(
                    "PNG row {y} byte length {} != expected {expected_row_bytes}",
                    data.len()
                ),
            ));
        }

        let (chunks256, rem) = data.as_chunks::<1024>();
        for (c256_idx, chunk256) in chunks256.iter().enumerate() {
            decode_pow2_span(
                ids_path,
                chunk256,
                c256_idx * 256,
                y,
                valid_range,
                &mut raster,
            )?;
        }

        let rem_x0 = chunks256.len() * 256;
        for (k, &px) in rem.as_chunks::<4>().0.iter().enumerate() {
            raster.push(decode_rgba_pixel(
                ids_path,
                (rem_x0 + k, y),
                px,
                valid_range,
            )?);
        }
    }

    Ok(raster)
}
