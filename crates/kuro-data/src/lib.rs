#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Declarative `.ron` content loader and strict schema validator for Kuro Engine (`T-08`, `T-12`).
//!
//! All syntax and validation errors report exact file paths and line/column locations.

pub mod lore_graph;
mod validate;

pub use lore_graph::{
    parse_ai_strategic_context_str, parse_external_market_str, parse_mexico_graph_edges_str,
    AiPosture, AiStrategicContext, DoctrineArchetype, ExternalMarketConfig, GraphEdge,
    LoreEdgeKind, RelevantActor, ResponseCurve, StrategicProfile,
};
pub use validate::{
    parse_eras_str, parse_localization_str, parse_scenario_str, parse_tech_tree_str,
    parse_terrains_str, parse_weapons_str, validate_l10n_parity,
};

use kuro_script::{compile_events_and_news_str, CompiledEventCatalog};
use kuro_types::{BrigadeKind, NationId, StateId, TerrainId};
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

/// Declarative weapon family template loaded from `data/weapons/families.ron` (`T-16`, ADR-005).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WeaponFamilyDef {
    pub family: BrigadeKind,
    pub key: String,
    pub default_model_name: String,
    pub base_attack: i32,
    pub base_defense: i32,
    pub base_cost_bp: i32,
    pub attack_per_pt: i32,
    pub defense_per_pt: i32,
    pub cost_reduction_per_pt_bp: i32,
    pub gen_attack_step: i32,
    pub gen_defense_step: i32,
    pub max_dp: u8,
    pub max_axis_pts: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct WeaponFamilyTableFile {
    pub families: Vec<WeaponFamilyDef>,
}

/// Declarative technology node loaded from `data/tech/tech_tree.ron` (`T-17`, ADR-006).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TechNodeDef {
    pub id: u8,
    pub key: String,
    pub branch: u8,
    pub tier: u8,
    pub prereq: Option<u8>,
    pub requires_any_tier3: bool,
    pub repeatable: bool,
    pub cost_days: u16,
    pub effect_key: String,
    pub unlock_family_gen: Option<BrigadeKind>,
    pub mil_output_bonus_bp: u16,
    pub supply_range_bonus_bp: u16,
    pub research_speed_bonus_bp: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct TechTreeFile {
    pub nodes: Vec<TechNodeDef>,
}

/// Validated, immutable content catalog shared lock-free across runtime and simulation (`Arc<DataCatalog>`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DataCatalog {
    pub reload_generation: u32,
    pub terrains: Vec<TerrainDef>,
    pub eras: Vec<EraDef>,
    pub scenarios: Vec<ScenarioDef>,
    pub weapon_families: Vec<WeaponFamilyDef>,
    pub tech_nodes: Vec<TechNodeDef>,
    pub mexico_graph_edges: Vec<GraphEdge>,
    pub external_market: ExternalMarketConfig,
    pub ai_context: AiStrategicContext,
    pub compiled_events: CompiledEventCatalog,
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
        let weapons_path = data_root.join("weapons").join("families.ron");
        let tech_path = data_root.join("tech").join("tech_tree.ron");
        let edges_path = data_root
            .join("lore")
            .join("graph")
            .join("edges_mexico.ron");
        let ai_ctx_path = data_root
            .join("lore")
            .join("graph")
            .join("ai_strategic_context.ron");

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
        let weapon_families = if weapons_path.is_file() {
            parse_weapons_str(
                &weapons_path.display().to_string(),
                &read_file_to_string(&weapons_path)?,
            )?
        } else {
            default_weapon_families()
        };
        let tech_nodes = if tech_path.is_file() {
            parse_tech_tree_str(
                &tech_path.display().to_string(),
                &read_file_to_string(&tech_path)?,
            )?
        } else {
            Vec::new()
        };
        let mexico_graph_edges = if edges_path.is_file() {
            parse_mexico_graph_edges_str(
                &edges_path.display().to_string(),
                &read_file_to_string(&edges_path)?,
            )?
        } else {
            Vec::new()
        };
        let ai_context = if ai_ctx_path.is_file() {
            parse_ai_strategic_context_str(
                &ai_ctx_path.display().to_string(),
                &read_file_to_string(&ai_ctx_path)?,
            )?
        } else {
            AiStrategicContext::default()
        };
        let external_market = ai_context.v01_external_market.clone();

        let lore_ev_path = data_root
            .join("lore")
            .join("events")
            .join("mexico_flagship.ron");
        let lore_nw_path = data_root.join("lore").join("news").join("mexico_news.ron");
        let compiled_events = if lore_ev_path.is_file() && lore_nw_path.is_file() {
            compile_events_and_news_str(
                &lore_ev_path.display().to_string(),
                &read_file_to_string(&lore_ev_path)?,
                &lore_nw_path.display().to_string(),
                &read_file_to_string(&lore_nw_path)?,
            )
            .map_err(|e| KuroDataError::Validation {
                path: lore_ev_path.display().to_string(),
                message: e.to_string(),
            })?
        } else {
            CompiledEventCatalog::default()
        };

        let en_path_str = en_path.display().to_string();
        let es_path_str = es_path.display().to_string();
        let mut l10n_en =
            parse_localization_str(&en_path_str, &read_file_to_string(&en_path)?)?.entries;
        let mut l10n_es =
            parse_localization_str(&es_path_str, &read_file_to_string(&es_path)?)?.entries;
        validate_l10n_parity(&en_path_str, &es_path_str, &l10n_en, &l10n_es)?;

        // Merge verified EN/ES Mexico lore localization shard so events & news use zero hardcoded copy.
        let lore_en_path = data_root
            .join("lore")
            .join("localization")
            .join("en")
            .join("mexico.ron");
        let lore_es_path = data_root
            .join("lore")
            .join("localization")
            .join("es")
            .join("mexico.ron");
        if lore_en_path.is_file() && lore_es_path.is_file() {
            let len_str = lore_en_path.display().to_string();
            let les_str = lore_es_path.display().to_string();
            let lore_en =
                parse_localization_str(&len_str, &read_file_to_string(&lore_en_path)?)?.entries;
            let lore_es =
                parse_localization_str(&les_str, &read_file_to_string(&lore_es_path)?)?.entries;
            validate_l10n_parity(&len_str, &les_str, &lore_en, &lore_es)?;
            l10n_en.extend(lore_en);
            l10n_es.extend(lore_es);
        }

        Ok(Self {
            reload_generation: 1,
            terrains,
            eras,
            scenarios: vec![scenario],
            weapon_families,
            tech_nodes,
            mexico_graph_edges,
            external_market,
            ai_context,
            compiled_events,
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
            weapon_families: default_weapon_families(),
            tech_nodes: Vec::new(),
            mexico_graph_edges: Vec::new(),
            external_market: ExternalMarketConfig::default(),
            ai_context: AiStrategicContext::default(),
            compiled_events: CompiledEventCatalog::default(),
            l10n_en: BTreeMap::new(),
            l10n_es: BTreeMap::new(),
        }
    }
}

/// Built-in default 3 land weapon families when `data/weapons/families.ron` is absent in unit tests.
pub fn default_weapon_families() -> Vec<WeaponFamilyDef> {
    vec![
        WeaponFamilyDef {
            family: BrigadeKind::Infantry,
            key: "weapon_family_infantry".to_string(),
            default_model_name: "Mondragon M1900 Rifle".to_string(),
            base_attack: 10,
            base_defense: 12,
            base_cost_bp: 10_000,
            attack_per_pt: 2,
            defense_per_pt: 2,
            cost_reduction_per_pt_bp: 1_000,
            gen_attack_step: 4,
            gen_defense_step: 4,
            max_dp: 6,
            max_axis_pts: 5,
        },
        WeaponFamilyDef {
            family: BrigadeKind::Artillery,
            key: "weapon_family_artillery".to_string(),
            default_model_name: "Saint-Chamond 75mm".to_string(),
            base_attack: 18,
            base_defense: 6,
            base_cost_bp: 16_000,
            attack_per_pt: 3,
            defense_per_pt: 2,
            cost_reduction_per_pt_bp: 1_000,
            gen_attack_step: 6,
            gen_defense_step: 2,
            max_dp: 6,
            max_axis_pts: 5,
        },
        WeaponFamilyDef {
            family: BrigadeKind::Armor,
            key: "weapon_family_armor".to_string(),
            default_model_name: "TNCA Armored Car Mk.I".to_string(),
            base_attack: 22,
            base_defense: 18,
            base_cost_bp: 22_000,
            attack_per_pt: 4,
            defense_per_pt: 3,
            cost_reduction_per_pt_bp: 1_000,
            gen_attack_step: 7,
            gen_defense_step: 6,
            max_dp: 6,
            max_axis_pts: 5,
        },
    ]
}

fn read_file_to_string(path: &Path) -> Result<String, KuroDataError> {
    fs::read_to_string(path).map_err(|source| KuroDataError::Io {
        path: path.display().to_string(),
        source,
    })
}

#[cfg(test)]
mod tests;
