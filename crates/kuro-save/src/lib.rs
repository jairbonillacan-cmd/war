#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Atomic versioned binary `.kurosave` persistence (`postcard + zstd`, ADR-010 — Phase 4: `T-22`).
//!
//! Container layout (little-endian):
//! - Block 1 (16 bytes): `magic = b"KURO"`, `format_version: u32`, `header_json_len: u32`, `flags: u32`.
//! - Block 2 (`header_json_len` bytes): uncompressed UTF-8 JSON [`SavePreview`] for `< 5 ms` menu listing.
//! - Block 3 (remaining bytes): `zstd` level-3 compressed `postcard` encoding of [`WorldState`].

use kuro_core::WorldState;
use kuro_types::NationId;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;

pub const SAVE_FORMAT_MAGIC: &[u8; 4] = b"KURO";
pub const SAVE_FORMAT_VERSION: u32 = 1;
const FIXED_HEADER_BYTES: usize = 16;
const MAX_PREVIEW_JSON_BYTES: u32 = 65_536;
const ZSTD_COMPRESSION_LEVEL: i32 = 3;

/// Uncompressed header metadata embedded in Block 2 for instant Load-Menu listing (`ADR-010`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SavePreview {
    pub game_version: String,
    pub slot_name: String,
    pub scenario_id: String,
    pub player_nation: u16,
    pub player_bloc_key: String,
    pub sim_date: String,
    pub tick_count: u64,
    pub map_id: String,
    pub checksum_short: String,
    pub saved_unix_secs: u64,
    #[serde(default)]
    pub file_size_bytes: u64,
}

/// Telemetry returned after a successful atomic `.kurosave` write.
#[derive(Clone, Debug)]
pub struct SaveWriteReport {
    pub path: PathBuf,
    pub bytes_written: u64,
    pub elapsed_ms: u64,
    pub preview: SavePreview,
}

/// Errors produced while reading or writing `.kurosave` files.
#[derive(Debug, Error)]
pub enum SaveError {
    #[error("invalid save slot name '{0}'")]
    InvalidSlotName(String),
    #[error("save I/O error at '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid .kurosave magic header")]
    InvalidMagic,
    #[error("unsupported .kurosave format version {found} (expected {expected})")]
    UnsupportedVersion { found: u32, expected: u32 },
    #[error("preview JSON header length {0} exceeds maximum ({MAX_PREVIEW_JSON_BYTES})")]
    PreviewTooLarge(u32),
    #[error("preview JSON decode failed: {0}")]
    PreviewJson(#[from] serde_json::Error),
    #[error("payload serialization failed: {0}")]
    Postcard(#[from] postcard::Error),
    #[error("zstd codec error: {0}")]
    Zstd(io::Error),
    #[error("loaded WorldState failed invariant validation: {0}")]
    InvalidWorldState(String),
}

/// Sanitizes a user or system slot name to safe ASCII (`[a-zA-Z0-9_-]`, max 40 chars).
pub fn sanitize_slot_name(raw: &str) -> Result<String, SaveError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 40 {
        return Err(SaveError::InvalidSlotName(raw.to_string()));
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(SaveError::InvalidSlotName(raw.to_string()));
    }
    Ok(trimmed.to_ascii_lowercase())
}

/// Resolves `<dir>/<sanitized_slot>.kurosave`.
pub fn slot_path(dir: &Path, slot_name: &str) -> Result<PathBuf, SaveError> {
    let clean = sanitize_slot_name(slot_name)?;
    Ok(dir.join(format!("{clean}.kurosave")))
}

fn unix_timestamp_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Builds a fresh [`SavePreview`] from live simulation state.
pub fn build_save_preview(
    world: &WorldState,
    slot_name: &str,
    player_nation: NationId,
    player_bloc_key: &str,
) -> SavePreview {
    SavePreview {
        game_version: env!("CARGO_PKG_VERSION").to_string(),
        slot_name: slot_name.to_string(),
        scenario_id: "mexico_blocks".to_string(),
        player_nation: player_nation.0,
        player_bloc_key: player_bloc_key.to_string(),
        sim_date: world.date.to_string(),
        tick_count: world.tick_count,
        map_id: "mexico_world_mvp".to_string(),
        checksum_short: world.compute_checksum_short_hex(),
        saved_unix_secs: unix_timestamp_secs(),
        file_size_bytes: 0,
    }
}

/// Atomically writes `world` and `preview` to `dest_path` (`<path>.tmp` -> `sync_all` -> rename).
pub fn save_world_atomic(
    dest_path: &Path,
    world: &WorldState,
    mut preview: SavePreview,
) -> Result<SaveWriteReport, SaveError> {
    let t0 = Instant::now();
    if let Some(parent) = dest_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|source| SaveError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }

    let preview_bytes = serde_json::to_vec(&preview)?;
    let preview_len = u32::try_from(preview_bytes.len())
        .map_err(|_| SaveError::PreviewTooLarge(MAX_PREVIEW_JSON_BYTES))?;
    if preview_len > MAX_PREVIEW_JSON_BYTES {
        return Err(SaveError::PreviewTooLarge(preview_len));
    }

    let raw_world = postcard::to_allocvec(world)?;
    let compressed = zstd::stream::encode_all(raw_world.as_slice(), ZSTD_COMPRESSION_LEVEL)
        .map_err(SaveError::Zstd)?;

    let mut header = [0u8; FIXED_HEADER_BYTES];
    header[0..4].copy_from_slice(SAVE_FORMAT_MAGIC);
    header[4..8].copy_from_slice(&SAVE_FORMAT_VERSION.to_le_bytes());
    header[8..12].copy_from_slice(&preview_len.to_le_bytes());
    header[12..16].copy_from_slice(&0u32.to_le_bytes());

    let tmp_path = dest_path.with_extension("kurosave.tmp");
    {
        let mut file = File::create(&tmp_path).map_err(|source| SaveError::Io {
            path: tmp_path.clone(),
            source,
        })?;
        file.write_all(&header).map_err(|source| SaveError::Io {
            path: tmp_path.clone(),
            source,
        })?;
        file.write_all(&preview_bytes)
            .map_err(|source| SaveError::Io {
                path: tmp_path.clone(),
                source,
            })?;
        file.write_all(&compressed)
            .map_err(|source| SaveError::Io {
                path: tmp_path.clone(),
                source,
            })?;
        file.sync_all().map_err(|source| SaveError::Io {
            path: tmp_path.clone(),
            source,
        })?;
    }

    if let Err(rename_err) = fs::rename(&tmp_path, dest_path) {
        if dest_path.exists() {
            let _ = fs::remove_file(dest_path);
            fs::rename(&tmp_path, dest_path).map_err(|source| SaveError::Io {
                path: dest_path.to_path_buf(),
                source,
            })?;
        } else {
            return Err(SaveError::Io {
                path: dest_path.to_path_buf(),
                source: rename_err,
            });
        }
    }

    let bytes_written = (FIXED_HEADER_BYTES + preview_bytes.len() + compressed.len()) as u64;
    preview.file_size_bytes = bytes_written;
    let elapsed_ms = t0.elapsed().as_millis() as u64;
    Ok(SaveWriteReport {
        path: dest_path.to_path_buf(),
        bytes_written,
        elapsed_ms,
        preview,
    })
}

fn read_header_and_preview(file: &mut File, path: &Path) -> Result<SavePreview, SaveError> {
    let mut header = [0u8; FIXED_HEADER_BYTES];
    file.read_exact(&mut header)
        .map_err(|source| SaveError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    if &header[0..4] != SAVE_FORMAT_MAGIC {
        return Err(SaveError::InvalidMagic);
    }
    let version = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    if version != SAVE_FORMAT_VERSION {
        return Err(SaveError::UnsupportedVersion {
            found: version,
            expected: SAVE_FORMAT_VERSION,
        });
    }
    let json_len = u32::from_le_bytes([header[8], header[9], header[10], header[11]]);
    if json_len > MAX_PREVIEW_JSON_BYTES {
        return Err(SaveError::PreviewTooLarge(json_len));
    }
    let mut json_buf = vec![0u8; json_len as usize];
    file.read_exact(&mut json_buf)
        .map_err(|source| SaveError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    let mut preview: SavePreview = serde_json::from_slice(&json_buf)?;
    preview.file_size_bytes = file.metadata().map_or(0, |m| m.len());
    Ok(preview)
}

/// Reads ONLY Block 1 + Block 2 preview metadata without decompressing `WorldState`.
pub fn read_save_preview(path: &Path) -> Result<SavePreview, SaveError> {
    let mut file = File::open(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    read_header_and_preview(&mut file, path)
}

/// Loads preview metadata and decompresses + validates the full deterministic [`WorldState`].
pub fn load_world_from_path(path: &Path) -> Result<(SavePreview, WorldState), SaveError> {
    let mut file = File::open(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let preview = read_header_and_preview(&mut file, path)?;
    let mut compressed = Vec::new();
    file.read_to_end(&mut compressed)
        .map_err(|source| SaveError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    let raw = zstd::stream::decode_all(compressed.as_slice()).map_err(SaveError::Zstd)?;
    let world: WorldState = postcard::from_bytes(&raw)?;
    world
        .verify_invariants()
        .map_err(SaveError::InvalidWorldState)?;
    Ok((preview, world))
}

/// Lists all valid `.kurosave` headers in `dir` sorted newest-first (`saved_unix_secs` desc).
pub fn list_saves_in_dir(dir: &Path) -> Vec<SavePreview> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut previews = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("kurosave") {
            continue;
        }
        if let Ok(mut prev) = read_save_preview(&path) {
            if prev.slot_name.is_empty() {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    prev.slot_name = stem.to_string();
                }
            }
            previews.push(prev);
        }
    }
    previews.sort_by(|a, b| {
        b.saved_unix_secs
            .cmp(&a.saved_unix_secs)
            .then_with(|| b.tick_count.cmp(&a.tick_count))
            .then_with(|| a.slot_name.cmp(&b.slot_name))
    });
    previews
}

#[cfg(test)]
mod tests {
    use super::*;
    use kuro_data::DataCatalog;
    use kuro_map::MapStaticData;
    use std::path::PathBuf;

    fn temp_save_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kuro_save_test_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn round_trip_determinism_50_save_load_50_equals_100_days_under_40ms() {
        let map = MapStaticData::load_mexico_compiled()
            .map(|(_, m)| m)
            .unwrap_or_else(|_| MapStaticData::synthetic_mexico_placeholder());
        let catalog = DataCatalog::load_default();

        let mut direct = WorldState::new_from_scenario(&map, &catalog);
        for _ in 0..100 {
            direct.step_day_with_context(&map, &catalog);
        }

        let mut split = WorldState::new_from_scenario(&map, &catalog);
        for _ in 0..50 {
            split.step_day_with_context(&map, &catalog);
        }

        let dir = temp_save_dir("roundtrip");
        let path = slot_path(&dir, "manual").unwrap_or_else(|e| panic!("slot_path failed: {e}"));
        let preview = build_save_preview(&split, "manual", NationId(0), "northeast");
        let report = save_world_atomic(&path, &split, preview)
            .unwrap_or_else(|e| panic!("save_world_atomic failed: {e}"));
        assert!(
            report.elapsed_ms < 40,
            "ADR-010 atomic save exceeded 40ms budget: {} ms",
            report.elapsed_ms
        );
        assert!(report.bytes_written > FIXED_HEADER_BYTES as u64);

        let listed = list_saves_in_dir(&dir);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].slot_name, "manual");
        assert_eq!(listed[0].player_bloc_key, "northeast");
        assert_eq!(listed[0].tick_count, 50);

        let (loaded_preview, mut loaded_world) =
            load_world_from_path(&path).unwrap_or_else(|e| panic!("load failed: {e}"));
        assert_eq!(
            loaded_preview.checksum_short,
            split.compute_checksum_short_hex()
        );
        assert_eq!(loaded_world.compute_checksum(), split.compute_checksum());

        for _ in 0..50 {
            loaded_world.step_day_with_context(&map, &catalog);
        }
        assert_eq!(
            loaded_world.compute_checksum(),
            direct.compute_checksum(),
            "ADR-010 round-trip determinism failed: 50+save+load+50 != 100"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_corrupt_magic_unsupported_version_and_invalid_slot_names() {
        assert!(sanitize_slot_name("../escape").is_err());
        assert!(sanitize_slot_name("").is_err());
        assert!(sanitize_slot_name("has space").is_err());
        assert_eq!(
            sanitize_slot_name("Manual_01").ok().as_deref(),
            Some("manual_01")
        );

        let dir = temp_save_dir("corrupt");
        let _ = fs::create_dir_all(&dir);

        let bad_magic = dir.join("bad_magic.kurosave");
        let _ = fs::write(
            &bad_magic,
            b"NOPE\x01\x00\x00\x00\x02\x00\x00\x00\x00\x00\x00\x00{}",
        );
        assert!(matches!(
            read_save_preview(&bad_magic),
            Err(SaveError::InvalidMagic)
        ));

        let bad_ver = dir.join("bad_ver.kurosave");
        let _ = fs::write(
            &bad_ver,
            b"KURO\x63\x00\x00\x00\x02\x00\x00\x00\x00\x00\x00\x00{}",
        );
        assert!(matches!(
            read_save_preview(&bad_ver),
            Err(SaveError::UnsupportedVersion { found: 99, .. })
        ));

        let truncated = dir.join("trunc.kurosave");
        let _ = fs::write(&truncated, b"KURO\x01\x00\x00\x00");
        assert!(read_save_preview(&truncated).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
