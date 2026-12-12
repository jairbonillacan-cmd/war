#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Declarative `.ron` content loader and strict schema validator for Kuro Engine (`T-08`, `T-12`).
//!
//! All syntax and validation errors report exact file paths and line/column locations.

mod validate;

pub use validate::{
    parse_eras_str, parse_localization_str, parse_scenario_str, parse_terrains_str,
    validate_l10n_parity,
};

use kuro_types::{NationId, StateId, TerrainId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub(crate) const MAX_BP: u16 = 10_000;

#[derive(Debug, Error)]
pub enum KuroDataError {
    #[error("Failed to read data file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("RON syntax error in '{path}' at line {line}, col {col}: {message}")]
    RonParse {
        path: String,
        line: usize,
        col: usize,
        message: String,
    },
    #[error("Schema validation failed in '{path}': {message}")]
    Validation { path: String, message: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TerrainDef {
    pub id: TerrainId,
    pub key: String,
    pub move_cost: u32,
    pub defense_bonus_bp: i32,
    pub supply_penalty_bp: u16,
    pub impassable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct TerrainTableFile {
    pub terrains: Vec<TerrainDef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EraDef {
    pub id: u8,
    pub key: String,
    pub start_year: i64,
    /// `None` marks an unbounded post-2100 frontier era (`1900 -> infinity`, ADR-006).
    pub end_year: Option<i64>,
    pub research_cost_scale_bp: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct EraTableFile {
    pub eras: Vec<EraDef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScenarioFactionDef {
    pub nation_id: NationId,
    pub key: String,
    pub capital_state: StateId,
    pub color_rgb: [u8; 3],
    pub starting_money: i64,
    pub starting_material: i64,
    pub starting_manpower: i64,
    pub stability_bp: u16,
    pub trait_key: String,
    #[serde(default)]
    pub state_keys: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScenarioDef {
    pub id: String,
    pub start_day_index: i64,
    pub era_id: u8,
    pub factions: Vec<ScenarioFactionDef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LocalizationFile {
    pub language: String,
    pub entries: BTreeMap<String, String>,
}

/// Validated, immutable content catalog shared lock-free across runtime and simulation (`Arc<DataCatalog>`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DataCatalog {
    pub reload_generation: u32,
    pub terrains: Vec<TerrainDef>,
    pub eras: Vec<EraDef>,
    pub scenarios: Vec<ScenarioDef>,
    pub l10n_en: BTreeMap<String, String>,
    pub l10n_es: BTreeMap<String, String>,
}

/// Resolves the `data/` directory whether launched from repo root, `client-godot/`, or `crates/<crate>/`.
pub fn find_data_dir() -> Option<PathBuf> {
    [
        PathBuf::from("data"),
        PathBuf::from("..").join("data"),
        PathBuf::from("..").join("..").join("data"),
    ]
    .into_iter()
    .find(|cand| cand.join("terrain").join("terrains.ron").is_file())
}

impl DataCatalog {
    /// Loads the default starter catalog (uses `data/` or `../data/` when available, else built-in fallback).
    pub fn load_default() -> Self {
        if let Some(dir) = find_data_dir() {
            if let Ok(cat) = Self::load_from_dir(&dir) {
                return cat;
            }
        }
        Self::built_in_fallback(1)
    }

    /// Loads a fresh immutable catalog snapshot with an incremented reload generation.
    /// Errors propagate so callers keep the previous valid catalog (never an empty fallback).
    pub fn try_load_reloaded(prev_generation: u32) -> Result<Self, KuroDataError> {
        let dir = find_data_dir().ok_or_else(|| KuroDataError::Validation {
            path: "data/".to_string(),
            message: "data directory not found (expected data/terrain/terrains.ron)".to_string(),
        })?;
        Self::try_load_reloaded_from(&dir, prev_generation)
    }

    /// Reloads from an explicit data root; used by `try_load_reloaded` and tests.
    pub fn try_load_reloaded_from(
        data_root: &Path,
        prev_generation: u32,
    ) -> Result<Self, KuroDataError> {
        let mut cat = Self::load_from_dir(data_root)?;
        cat.reload_generation = prev_generation.saturating_add(1);
        Ok(cat)
    }

    /// Returns the localization map for `"es"` or `"en"` (defaults to English).
    pub fn localization_for(&self, lang: &str) -> &BTreeMap<String, String> {
        if lang.eq_ignore_ascii_case("es") {
            &self.l10n_es
        } else {
            &self.l10n_en
        }
    }

    /// Loads and strictly validates terrain, era, starter scenario, and `en`/`es` localization `.ron` files.
    pub fn load_from_dir(data_root: &Path) -> Result<Self, KuroDataError> {
        let terrains_path = data_root.join("terrain").join("terrains.ron");
        let eras_path = data_root.join("eras").join("eras.ron");
        let scenario_path = data_root.join("scenarios").join("mexico_blocks.ron");
        let en_path = data_root.join("localization").join("en.ron");
        let es_path = data_root.join("localization").join("es.ron");

        let terrains = parse_terrains_str(
            &terrains_path.display().to_string(),
            &read_file_to_string(&terrains_path)?,
        )?;
        let eras = parse_eras_str(
            &eras_path.display().to_string(),
            &read_file_to_string(&eras_path)?,
        )?;
        let scenario = parse_scenario_str(
            &scenario_path.display().to_string(),
            &read_file_to_string(&scenario_path)?,
            &eras,
        )?;

        let en_path_str = en_path.display().to_string();
        let es_path_str = es_path.display().to_string();
        let l10n_en =
            parse_localization_str(&en_path_str, &read_file_to_string(&en_path)?)?.entries;
        let l10n_es =
            parse_localization_str(&es_path_str, &read_file_to_string(&es_path)?)?.entries;
        validate_l10n_parity(&en_path_str, &es_path_str, &l10n_en, &l10n_es)?;

        Ok(Self {
            reload_generation: 1,
            terrains,
            eras,
            scenarios: vec![scenario],
            l10n_en,
            l10n_es,
        })
    }

    fn built_in_fallback(reload_generation: u32) -> Self {
        Self {
            reload_generation,
            terrains: vec![TerrainDef {
                id: TerrainId(0),
                key: "plains".to_string(),
                move_cost: 100,
                defense_bonus_bp: 0,
                supply_penalty_bp: 0,
                impassable: false,
            }],
            eras: vec![EraDef {
                id: 0,
                key: "industrial_empires".to_string(),
                start_year: 1900,
                end_year: Some(1918),
                research_cost_scale_bp: 10_000,
            }],
            scenarios: Vec::new(),
            l10n_en: BTreeMap::new(),
            l10n_es: BTreeMap::new(),
        }
    }
}

fn read_file_to_string(path: &Path) -> Result<String, KuroDataError> {
    fs::read_to_string(path).map_err(|source| KuroDataError::Io {
        path: path.display().to_string(),
        source,
    })
}

#[cfg(test)]
mod tests;
