//! Simple Global World Overlay loader (`data/maps/world_mvp/`) for the 3D Globe <-> Flat Map.
//!
//! Reads `world_meta.ron` + lossless `4096x2048` RGBA8 `world_ids.png` (`R = id & 0xFF`,
//! `G = (id >> 8) & 0xFF`, `A = 0` for ocean / Mexico inset interior, `A = 255` for foreign land)
//! in pure integer Rust with zero floating-point arithmetic.

use crate::world_png::{decode_world_ids_png, MAX_WORLD_PIXELS};
use crate::{MapLoadError, NO_LOCATION_ID};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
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
    let pixel_count = (meta.width as usize)
        .checked_mul(meta.height as usize)
        .ok_or_else(|| invalid(path, "world overlay dimensions overflow pixel count"))?;
    if pixel_count > MAX_WORLD_PIXELS {
        return Err(invalid(
            path,
            format!("world overlay pixel count {pixel_count} exceeds max {MAX_WORLD_PIXELS}"),
        ));
    }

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

    let mut seen_iso: BTreeSet<&str> = BTreeSet::new();
    let mut seen_keys: BTreeSet<&str> = BTreeSet::new();

    for (idx, c) in meta.countries.iter().enumerate() {
        let exp = usize::from(b.base_count) + idx;
        if usize::from(c.id) != exp {
            return Err(invalid(
                path,
                format!("country '{}' id {} != sequential {exp}", c.iso_a3, c.id),
            ));
        }
        if c.iso_a3.trim().is_empty()
            || c.key.trim().is_empty()
            || c.continent_key.trim().is_empty()
        {
            return Err(invalid(path, format!("country id {} has empty key", c.id)));
        }
        if !seen_iso.insert(c.iso_a3.as_str()) {
            return Err(invalid(
                path,
                format!("duplicate country iso_a3 '{}'", c.iso_a3),
            ));
        }
        if !seen_keys.insert(c.key.as_str()) {
            return Err(invalid(path, format!("duplicate country key '{}'", c.key)));
        }
        if c.area_px == 0 {
            return Err(invalid(
                path,
                format!("country '{}' has area_px == 0", c.iso_a3),
            ));
        }
        if !(-18_000..=18_000).contains(&c.centroid_lon_x100)
            || !(-9_000..=9_000).contains(&c.centroid_lat_x100)
        {
            return Err(invalid(
                path,
                format!(
                    "country '{}' centroid ({}, {}) out of geographic bounds",
                    c.iso_a3, c.centroid_lon_x100, c.centroid_lat_x100
                ),
            ));
        }
    }
    Ok(())
}
