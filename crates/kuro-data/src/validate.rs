//! Strict `.ron` schema parsers and semantic validators for `kuro-data` (R-17 hardened).

use crate::{
    EraDef, EraTableFile, KuroDataError, LocalizationFile, ScenarioDef, TechNodeDef, TechTreeFile,
    TerrainDef, TerrainTableFile, WeaponFamilyDef, WeaponFamilyTableFile, MAX_BP,
};
use kuro_types::BrigadeKind;
use std::collections::{BTreeMap, BTreeSet};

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

/// Enforces 100% key parity between English and Spanish localization tables.
pub fn validate_l10n_parity(
    en_path: &str,
    es_path: &str,
    l10n_en: &BTreeMap<String, String>,
    l10n_es: &BTreeMap<String, String>,
) -> Result<(), KuroDataError> {
    for key in l10n_en.keys() {
        if !l10n_es.contains_key(key) {
            return Err(KuroDataError::Validation {
                path: es_path.to_string(),
                message: format!("missing localization key '{key}' present in '{en_path}'"),
            });
        }
    }
    for key in l10n_es.keys() {
        if !l10n_en.contains_key(key) {
            return Err(KuroDataError::Validation {
                path: en_path.to_string(),
                message: format!("missing localization key '{key}' present in '{es_path}'"),
            });
        }
    }
    Ok(())
}

/// Parses and validates a terrains `.ron` document (dense sequential `TerrainId(0..len)`).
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
    for (idx, t) in file.terrains.iter().enumerate() {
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
        if usize::from(t.id.0) != idx {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "non-dense terrain id {} at index {idx} (expected sequential 0..len)",
                    t.id.0
                ),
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
    let mut seen_capitals = BTreeSet::new();
    let mut seen_states = BTreeSet::new();
    for (idx, f) in scenario.factions.iter().enumerate() {
        if f.key.trim().is_empty() {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("faction nation_id {} has an empty key", f.nation_id.0),
            });
        }
        if f.trait_key.trim().is_empty() {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("faction '{}' has an empty trait_key", f.key),
            });
        }
        if !seen_nations.insert(f.nation_id) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate faction nation_id {}", f.nation_id.0),
            });
        }
        if usize::from(f.nation_id.0) != idx {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "non-dense faction nation_id {} at index {idx} (expected sequential 0..len)",
                    f.nation_id.0
                ),
            });
        }
        if !seen_keys.insert(f.key.as_str()) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("duplicate faction key '{}'", f.key),
            });
        }
        if !seen_capitals.insert(f.capital_state) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "duplicate capital_state {} on faction '{}'",
                    f.capital_state.0, f.key
                ),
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

/// Parses and validates `data/weapons/families.ron` (exactly 3 MVP families: Infantry, Artillery, Armor).
pub fn parse_weapons_str(path: &str, content: &str) -> Result<Vec<WeaponFamilyDef>, KuroDataError> {
    let file: WeaponFamilyTableFile = ron::from_str(content).map_err(|e| map_ron_err(path, e))?;
    if file.families.len() != BrigadeKind::COUNT {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: format!(
                "expected exactly {} weapon families, found {}",
                BrigadeKind::COUNT,
                file.families.len()
            ),
        });
    }
    let expected = [
        BrigadeKind::Infantry,
        BrigadeKind::Artillery,
        BrigadeKind::Armor,
    ];
    for (idx, (fam, exp)) in file.families.iter().zip(expected.iter()).enumerate() {
        if fam.family != *exp {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "weapon family index {idx} expected {exp:?}, found {:?}",
                    fam.family
                ),
            });
        }
        if fam.key.trim().is_empty() || fam.default_model_name.trim().is_empty() {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "weapon family {:?} has empty key or default_model_name",
                    fam.family
                ),
            });
        }
        if fam.base_attack <= 0 || fam.base_defense <= 0 || fam.base_cost_bp <= 0 {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "weapon family {:?} requires positive base stats and cost",
                    fam.family
                ),
            });
        }
        if fam.max_dp == 0 || fam.max_axis_pts == 0 || fam.max_axis_pts > fam.max_dp {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!(
                    "weapon family {:?} has invalid max_dp/max_axis_pts",
                    fam.family
                ),
            });
        }
    }
    Ok(file.families)
}

/// Parses and validates `data/tech/tech_tree.ron` (10 dense nodes, acyclic prereqs, `2100+` repeatable).
pub fn parse_tech_tree_str(path: &str, content: &str) -> Result<Vec<TechNodeDef>, KuroDataError> {
    let file: TechTreeFile = ron::from_str(content).map_err(|e| map_ron_err(path, e))?;
    if file.nodes.is_empty() || file.nodes.len() > 16 {
        return Err(KuroDataError::Validation {
            path: path.to_string(),
            message: format!("expected 1..=16 tech nodes, found {}", file.nodes.len()),
        });
    }
    let mut seen_keys = BTreeSet::new();
    for (idx, n) in file.nodes.iter().enumerate() {
        if usize::from(n.id) != idx {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("non-dense tech id {} at index {idx}", n.id),
            });
        }
        if n.key.trim().is_empty() || !seen_keys.insert(n.key.as_str()) {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("invalid or duplicate tech key '{}'", n.key),
            });
        }
        if n.cost_days == 0 {
            return Err(KuroDataError::Validation {
                path: path.to_string(),
                message: format!("tech '{}' has cost_days == 0", n.key),
            });
        }
        if let Some(pr) = n.prereq {
            if pr >= n.id {
                return Err(KuroDataError::Validation {
                    path: path.to_string(),
                    message: format!("tech '{}' prereq {} must precede id {}", n.key, pr, n.id),
                });
            }
        }
    }
    Ok(file.nodes)
}
