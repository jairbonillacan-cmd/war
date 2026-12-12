#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Declarative `.ron` content loader and strict schema validator for Kuro Engine (`T-08`).
//!
//! All syntax and validation errors report exact file paths and line/column locations.

use kuro_types::{NationId, StateId, TerrainId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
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
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScenarioDef {
    pub id: String,
    pub start_day_index: i64,
    pub era_id: u8,
    pub factions: Vec<ScenarioFactionDef>,
}

/// Validated, immutable content catalog shared lock-free across runtime and simulation (`Arc<DataCatalog>`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DataCatalog {
    pub reload_generation: u32,
    pub terrains: Vec<TerrainDef>,
    pub eras: Vec<EraDef>,
    pub scenarios: Vec<ScenarioDef>,
}

impl DataCatalog {
    /// Loads the default starter catalog (uses `data/` when available, or built-in validated defaults).
    pub fn load_default() -> Self {
        let local_data = Path::new("data");
        if local_data.is_dir() {
            if let Ok(cat) = Self::load_from_dir(local_data) {
                return cat;
            }
        }
        Self::built_in_fallback(1)
    }

    /// Loads a fresh immutable catalog snapshot with an incremented reload generation.
    pub fn load_reloaded(prev_generation: u32) -> Self {
        let next_gen = prev_generation.saturating_add(1);
        let local_data = Path::new("data");
        if local_data.is_dir() {
            if let Ok(mut cat) = Self::load_from_dir(local_data) {
                cat.reload_generation = next_gen;
                return cat;
            }
        }
        Self::built_in_fallback(next_gen)
    }

    /// Loads and strictly validates terrain, era, and starter scenario `.ron` files from `data_root`.
    pub fn load_from_dir(data_root: &Path) -> Result<Self, KuroDataError> {
        let terrains_path = data_root.join("terrain").join("terrains.ron");
        let eras_path = data_root.join("eras").join("eras.ron");
        let scenario_path = data_root.join("scenarios").join("mexico_blocks.ron");

        let terrains_raw = read_file_to_string(&terrains_path)?;
        let eras_raw = read_file_to_string(&eras_path)?;
        let scenario_raw = read_file_to_string(&scenario_path)?;

        let terrains = parse_terrains_str(&terrains_path.display().to_string(), &terrains_raw)?;
        let eras = parse_eras_str(&eras_path.display().to_string(), &eras_raw)?;
        let scenario =
            parse_scenario_str(&scenario_path.display().to_string(), &scenario_raw, &eras)?;

        Ok(Self {
            reload_generation: 1,
            terrains,
            eras,
            scenarios: vec![scenario],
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
    }
    Ok(scenario)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn loads_starter_mexico_data_directory_cleanly() {
        let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data");
        let res = DataCatalog::load_from_dir(&data_dir);
        assert!(res.is_ok(), "Failed to load starter data/: {res:?}");
        if let Ok(catalog) = res {
            assert_eq!(catalog.terrains.len(), 7);
            assert_eq!(catalog.eras.len(), 6);
            assert!(
                catalog.eras.iter().any(|e| e.end_year.is_none()),
                "Expected unbounded 2100+ frontier era"
            );
            assert_eq!(catalog.scenarios.len(), 1);
            assert_eq!(catalog.scenarios[0].factions.len(), 8);
        }
    }

    #[test]
    fn malformed_ron_reports_file_path_and_line_number() {
        let bad_ron = "(\n    terrains: [\n        (\n            id: TerrainId(0),\n            move_cost: NOT_A_NUMBER,\n        ),\n    ],\n)\n";
        let err = parse_terrains_str("data/terrain/bad.ron", bad_ron);
        assert!(err.is_err());
        if let Err(e) = err {
            let msg = e.to_string();
            assert!(
                msg.contains("data/terrain/bad.ron"),
                "Missing file path: {msg}"
            );
            assert!(
                msg.contains("line 5"),
                "Missing accurate line number: {msg}"
            );
        }
    }

    #[test]
    fn semantic_validation_rejects_invalid_terrains_eras_and_scenarios() {
        let zero_move = r#"(terrains: [(id: TerrainId(0), key: "plains", move_cost: 0, defense_bonus_bp: 0, supply_penalty_bp: 0, impassable: false)])"#;
        assert!(matches!(
            parse_terrains_str("zero.ron", zero_move),
            Err(KuroDataError::Validation { .. })
        ));

        let bad_era = r#"(eras: [(id: 0, key: "broken", start_year: 2050, end_year: Some(1990), research_cost_scale_bp: 10000)])"#;
        assert!(matches!(
            parse_eras_str("bad_era.ron", bad_era),
            Err(KuroDataError::Validation { .. })
        ));

        let valid_eras = vec![EraDef {
            id: 0,
            key: "era0".to_string(),
            start_year: 1900,
            end_year: Some(1918),
            research_cost_scale_bp: 10_000,
        }];
        let bad_scenario = r#"(id: "s1", start_day_index: 0, era_id: 99, factions: [(nation_id: NationId(0), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 5000, trait_key: "t")])"#;
        assert!(matches!(
            parse_scenario_str("bad_scen.ron", bad_scenario, &valid_eras),
            Err(KuroDataError::Validation { .. })
        ));

        let high_stab = r#"(id: "s1", start_day_index: 0, era_id: 0, factions: [(nation_id: NationId(0), key: "f0", capital_state: StateId(0), color_rgb: (1,2,3), starting_money: 10, starting_material: 10, starting_manpower: 10, stability_bp: 15000, trait_key: "t")])"#;
        assert!(matches!(
            parse_scenario_str("high_stab.ron", high_stab, &valid_eras),
            Err(KuroDataError::Validation { .. })
        ));
    }
}
