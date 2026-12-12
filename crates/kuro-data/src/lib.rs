#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Declarative `.ron` content loader and strict schema validator for Kuro Engine (`T-08`, `T-12`).
//!
//! All syntax and validation errors report exact file paths and line/column locations.

use kuro_types::{NationId, StateId, TerrainId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

const MAX_BP: u16 = 10_000;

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
struct TerrainTableFile {
    terrains: Vec<TerrainDef>,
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
struct EraTableFile {
    eras: Vec<EraDef>,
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

/// Resolves the `data/` directory whether launched from repo root or `client-godot/`.
pub fn find_data_dir() -> Option<PathBuf> {
    [PathBuf::from("data"), PathBuf::from("..").join("data")]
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
    pub fn load_reloaded(prev_generation: u32) -> Self {
        let next_gen = prev_generation.saturating_add(1);
        if let Some(dir) = find_data_dir() {
            if let Ok(mut cat) = Self::load_from_dir(&dir) {
                cat.reload_generation = next_gen;
                return cat;
            }
        }
        Self::built_in_fallback(next_gen)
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

        let en_path = data_root.join("localization").join("en.ron");
        let es_path = data_root.join("localization").join("es.ron");
        let l10n_en = if en_path.is_file() {
            parse_localization_str(
                &en_path.display().to_string(),
                &read_file_to_string(&en_path)?,
            )?
            .entries
        } else {
            BTreeMap::new()
        };
        let l10n_es = if es_path.is_file() {
            parse_localization_str(
                &es_path.display().to_string(),
                &read_file_to_string(&es_path)?,
            )?
            .entries
        } else {
            BTreeMap::new()
        };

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

fn map_ron_err(path: &str, err: ron::error::SpannedError) -> KuroDataError {
    KuroDataError::RonParse {
        path: path.to_string(),
        line: err.span.start.line,
        col: err.span.start.col,
        message: err.code.to_string(),
    }
}

/// Parses and validates a localization `.ron` table (`data/localization/{en,es}.ron`).
pub fn parse_localization_str(
    path: &str,
    content: &str,
) -> Result<LocalizationFile, KuroDataError> {
    let file: LocalizationFile = ron::from_str(content).map_err(|e| map_ron_err(path, e))?;
    if file.language.trim().is_empty() || file.entries.is_empty() {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: "localization table requires non-empty language and entries".to_string(),
        });
    }
    Ok(file)
}

/// Parses and validates a terrains `.ron` document.
pub fn parse_terrains_str(path: &str, content: &str) -> Result<Vec<TerrainDef>, KuroDataError> {
    let file: TerrainTableFile = ron::from_str(content).map_err(|e| map_ron_err(path, e))?;
    if file.terrains.is_empty() {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: "terrains list must not be empty".to_string(),
        });
    }

    let mut seen_ids = BTreeSet::new();
    let mut seen_keys = BTreeSet::new();
    for t in &file.terrains {
        if t.key.trim().is_empty() {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("terrain id {} has an empty key", t.id.0),
            });
        }
        if !seen_ids.insert(t.id) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate terrain id {}", t.id.0),
            });
        }
        if !seen_keys.insert(t.key.as_str()) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate terrain key '{}'", t.key),
            });
        }
        if t.move_cost == 0 {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("terrain '{}' has invalid move_cost == 0", t.key),
            });
        }
        if t.supply_penalty_bp > MAX_BP {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "terrain '{}' supply_penalty_bp ({}) exceeds 10_000",
                    t.key, t.supply_penalty_bp
                ),
            });
        }
    }
    Ok(file.terrains)
}

/// Parses and validates an eras `.ron` document.
pub fn parse_eras_str(path: &str, content: &str) -> Result<Vec<EraDef>, KuroDataError> {
    let file: EraTableFile = ron::from_str(content).map_err(|e| map_ron_err(path, e))?;
    if file.eras.is_empty() {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: "eras list must not be empty".to_string(),
        });
    }

    let mut seen_ids = BTreeSet::new();
    let mut seen_keys = BTreeSet::new();
    for era in &file.eras {
        if era.key.trim().is_empty() {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("era id {} has an empty key", era.id),
            });
        }
        if !seen_ids.insert(era.id) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate era id {}", era.id),
            });
        }
        if !seen_keys.insert(era.key.as_str()) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate era key '{}'", era.key),
            });
        }
        if let Some(end_y) = era.end_year {
            if end_y < era.start_year {
                return Err(KuroDataError::Validation {
                    path: path.to_string(),
                    message: format!(
                        "era '{}' has end_year ({end_y}) < start_year ({})",
                        era.key, era.start_year
                    ),
                });
            }
        }
        if era.research_cost_scale_bp < 1_000 {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "era '{}' research_cost_scale_bp ({}) must be >= 1000",
                    era.key, era.research_cost_scale_bp
                ),
            });
        }
    }
    Ok(file.eras)
}

/// Parses and validates a scenario `.ron` document against loaded era definitions.
pub fn parse_scenario_str(
    path: &str,
    content: &str,
    eras: &[EraDef],
) -> Result<ScenarioDef, KuroDataError> {
    let scenario: ScenarioDef = ron::from_str(content).map_err(|e| map_ron_err(path, e))?;
    if scenario.id.trim().is_empty() {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: "scenario id must not be empty".to_string(),
        });
    }
    if !eras.iter().any(|e| e.id == scenario.era_id) {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: format!(
                "scenario '{}' references unknown era_id {}",
                scenario.id, scenario.era_id
            ),
        });
    }
    if scenario.factions.is_empty() {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: format!("scenario '{}' has zero factions", scenario.id),
        });
    }

    let mut seen_nations = BTreeSet::new();
    let mut seen_keys = BTreeSet::new();
    let mut seen_states = BTreeSet::new();
    for f in &scenario.factions {
        if f.key.trim().is_empty() {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("faction nation_id {} has an empty key", f.nation_id.0),
            });
        }
        if !seen_nations.insert(f.nation_id) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate faction nation_id {}", f.nation_id.0),
            });
        }
        if !seen_keys.insert(f.key.as_str()) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate faction key '{}'", f.key),
            });
        }
        if f.starting_money < 0 || f.starting_material < 0 || f.starting_manpower < 0 {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("faction '{}' has negative starting resources", f.key),
            });
        }
        if f.stability_bp > MAX_BP {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "faction '{}' stability_bp ({}) exceeds 10_000",
                    f.key, f.stability_bp
                ),
            });
        }
        for st_key in &f.state_keys {
            if !seen_states.insert(st_key.as_str()) {
                return Err(KuroDataError::Validation {
                    path: path.to_string(),
                    message: format!("duplicate state assignment '{st_key}' across factions"),
                });
            }
        }
    }
    Ok(scenario)
}

#[cfg(test)]
mod tests;
