//! 3-Axis Weapon Designer models, factory assignment, and combat stat projection (`T-16`).
//!
//! Architecture invariants (ADR-002, ADR-005, ADR-013):
//! - Zero floats, zero `HashMap`, O(1) anti-bloat flat stockpile consolidation.

pub use crate::production::{
    build_nation_production_view, step_corps_reinforcement, step_military_production,
    ProductionView, ReinforcementView,
};

use crate::tables::MAX_BP;
use kuro_data::{default_weapon_families, DataCatalog, WeaponFamilyDef};
use kuro_types::{BrigadeKind, NationId};
use serde::{Deserialize, Serialize};

/// Default base line efficiency (`4_000 bp = 40%`; Bajio trait starts at `5_500 bp = 55%`).
pub const BASE_LINE_EFFICIENCY_BP: u16 = 4_000;
/// Daily efficiency growth (`67 bp/day` -> `40% -> 100%` over 90 days).
pub const DAILY_EFFICIENCY_STEP_BP: u16 = 67;
/// Base daily factory production effort (`18_000 bp`).
pub const BASE_FACTORY_WORK_BP: u64 = 18_000;
/// Maximum weapon model name length.
pub const MAX_MODEL_NAME_LEN: usize = 32;
/// Default base brigade `[attack, defense]` stats when no custom models are provided.
pub const DEFAULT_BRIGADE_STATS: [[i32; 2]; 3] = [[10, 12], [18, 6], [22, 18]];

/// Active national weapon design for one land family (`Infantry` / `Artillery` / `Armor`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct WeaponModel {
    pub name: String,
    pub generation: u8,
    pub attack_pts: u8,
    pub defense_pts: u8,
    pub mass_prod_pts: u8,
}

/// Military production line for one land family (`40% -> 100%` efficiency over 90 days).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProductionLine {
    pub assigned_factories: u16,
    pub efficiency_bp: u16,
    pub progress_bp: u32,
}

/// Fixed-size per-nation weapon designs & military production lines (`[nation][family]`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeaponsTable {
    pub models: Vec<[WeaponModel; 3]>,
    pub lines: Vec<[ProductionLine; 3]>,
}

impl WeaponsTable {
    pub fn new_for_nations(
        nation_count: usize,
        base_eff_bp: &[u16],
        catalog: &DataCatalog,
    ) -> Self {
        let defaults = default_weapon_families();
        let fams = if catalog.weapon_families.len() == 3 {
            catalog.weapon_families.as_slice()
        } else {
            defaults.as_slice()
        };
        let mut models = Vec::with_capacity(nation_count);
        let mut lines = Vec::with_capacity(nation_count);
        for n in 0..nation_count {
            let eff = base_eff_bp
                .get(n)
                .copied()
                .unwrap_or(BASE_LINE_EFFICIENCY_BP)
                .clamp(BASE_LINE_EFFICIENCY_BP, MAX_BP);
            models.push([
                WeaponModel {
                    name: fams[0].default_model_name.clone(),
                    generation: 0,
                    attack_pts: 2,
                    defense_pts: 2,
                    mass_prod_pts: 2,
                },
                WeaponModel {
                    name: fams[1].default_model_name.clone(),
                    generation: 0,
                    attack_pts: 2,
                    defense_pts: 2,
                    mass_prod_pts: 2,
                },
                WeaponModel {
                    name: fams[2].default_model_name.clone(),
                    generation: 0,
                    attack_pts: 2,
                    defense_pts: 2,
                    mass_prod_pts: 2,
                },
            ]);
            lines.push([
                ProductionLine {
                    assigned_factories: 0,
                    efficiency_bp: eff,
                    progress_bp: 0,
                },
                ProductionLine {
                    assigned_factories: 0,
                    efficiency_bp: eff,
                    progress_bp: 0,
                },
                ProductionLine {
                    assigned_factories: 0,
                    efficiency_bp: eff,
                    progress_bp: 0,
                },
            ]);
        }
        Self { models, lines }
    }

    #[inline]
    pub fn has_any_assigned_factory(&self) -> bool {
        self.lines
            .iter()
            .any(|l| l.iter().any(|p| p.assigned_factories > 0))
    }
}

#[inline]
fn family_def<'a>(
    catalog: &'a DataCatalog,
    defaults: &'a [WeaponFamilyDef],
    fam_idx: usize,
) -> &'a WeaponFamilyDef {
    catalog
        .weapon_families
        .get(fam_idx)
        .unwrap_or(&defaults[fam_idx.min(2)])
}

/// Computes `(effective_attack, effective_defense, unit_cost_bp)` deterministically in pure integers.
#[inline]
pub fn compute_model_stats(model: &WeaponModel, def: &WeaponFamilyDef) -> (i32, i32, i32) {
    let gen = i32::from(model.generation);
    let atk = def
        .base_attack
        .saturating_add(gen.saturating_mul(def.gen_attack_step))
        .saturating_add(i32::from(model.attack_pts).saturating_mul(def.attack_per_pt));
    let df = def
        .base_defense
        .saturating_add(gen.saturating_mul(def.gen_defense_step))
        .saturating_add(i32::from(model.defense_pts).saturating_mul(def.defense_per_pt));
    let reduction = i32::from(model.mass_prod_pts).saturating_mul(def.cost_reduction_per_pt_bp);
    let cost_mult_bp = (10_000 - reduction).max(4_000);
    let unit_cost_bp = ((def.base_cost_bp.saturating_mul(cost_mult_bp)) / 10_000).max(2_000);
    (atk.max(1), df.max(1), unit_cost_bp)
}

/// Returns active `[attack, defense]` stats for all 3 land families of `nation` (feeds `combat_eval.rs`).
pub fn nation_brigade_stats(
    weapons: &WeaponsTable,
    catalog: &DataCatalog,
    nation: NationId,
) -> [[i32; 2]; 3] {
    let Some(models) = weapons.models.get(nation.0 as usize) else {
        return DEFAULT_BRIGADE_STATS;
    };
    let defaults = default_weapon_families();
    let mut out = DEFAULT_BRIGADE_STATS;
    for fam in 0..3 {
        let def = family_def(catalog, &defaults, fam);
        let (a, d, _) = compute_model_stats(&models[fam], def);
        out[fam] = [a, d];
    }
    out
}

/// Total military factories owned by `nation` summed across all its States.
pub fn total_mil_factories_for(
    state_owner: &[NationId],
    state_mil_factories: &[u16],
    nation: NationId,
) -> u16 {
    let mut sum = 0u16;
    for (s, &owner) in state_owner.iter().enumerate() {
        if owner == nation {
            sum = sum.saturating_add(state_mil_factories.get(s).copied().unwrap_or(0));
        }
    }
    sum
}

/// Validates & applies a new 3-axis national weapon design (`6 DP` budget, `0..=5` per axis).
/// Shifts existing `Current -> Previous -> Reserve` flat stockpile O(1) and resets line efficiency to base.
#[allow(clippy::too_many_arguments)]
pub fn design_weapon_model(
    weapons: &mut WeaponsTable,
    weapon_stockpile: &mut [[[i32; 3]; 3]],
    nation_base_eff_bp: &[u16],
    catalog: &DataCatalog,
    nation: NationId,
    family: BrigadeKind,
    raw_name: &str,
    attack_pts: u8,
    defense_pts: u8,
    mass_prod_pts: u8,
) -> Result<String, String> {
    let n = nation.0 as usize;
    let fam_idx = family as usize;
    if n >= weapons.models.len() || fam_idx >= 3 {
        return Err(format!(
            "invalid nation {} or family {:?}",
            nation.0, family
        ));
    }
    let defaults = default_weapon_families();
    let def = family_def(catalog, &defaults, fam_idx);
    let total_dp = attack_pts
        .saturating_add(defense_pts)
        .saturating_add(mass_prod_pts);
    if attack_pts > def.max_axis_pts
        || defense_pts > def.max_axis_pts
        || mass_prod_pts > def.max_axis_pts
        || total_dp > def.max_dp
    {
        return Err(format!(
            "invalid DP allocation ({attack_pts}/{defense_pts}/{mass_prod_pts}); max {} per axis, {} total",
            def.max_axis_pts, def.max_dp
        ));
    }
    let clean: String = raw_name
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_MODEL_NAME_LEN)
        .collect();
    if clean.is_empty() {
        return Err("weapon model name must not be empty".to_string());
    }

    let model = &mut weapons.models[n][fam_idx];
    let changed = model.name != clean
        || model.attack_pts != attack_pts
        || model.defense_pts != defense_pts
        || model.mass_prod_pts != mass_prod_pts;
    model.name = clean.clone();
    model.attack_pts = attack_pts;
    model.defense_pts = defense_pts;
    model.mass_prod_pts = mass_prod_pts;

    if changed {
        if let Some(stock) = weapon_stockpile.get_mut(n) {
            let s = &mut stock[fam_idx];
            s[2] = s[2].saturating_add(s[1]);
            s[1] = s[0];
            s[0] = 0;
        }
        let base_eff = nation_base_eff_bp
            .get(n)
            .copied()
            .unwrap_or(BASE_LINE_EFFICIENCY_BP)
            .clamp(BASE_LINE_EFFICIENCY_BP, MAX_BP);
        weapons.lines[n][fam_idx].efficiency_bp = base_eff;
        weapons.lines[n][fam_idx].progress_bp = 0;
    }
    Ok(clean)
}

/// Assigns military factories to a family production line, clamped to the nation's available total.
pub fn set_production_factories(
    weapons: &mut WeaponsTable,
    state_owner: &[NationId],
    state_mil_factories: &[u16],
    nation: NationId,
    family: BrigadeKind,
    requested: u16,
) -> Result<u16, String> {
    let n = nation.0 as usize;
    let fam_idx = family as usize;
    if n >= weapons.lines.len() || fam_idx >= 3 {
        return Err(format!("invalid nation {}", nation.0));
    }
    let total = total_mil_factories_for(state_owner, state_mil_factories, nation);
    let other: u16 = (0..3)
        .filter(|&f| f != fam_idx)
        .map(|f| weapons.lines[n][f].assigned_factories)
        .sum();
    let max_avail = total.saturating_sub(other);
    let applied = requested.min(max_avail);
    weapons.lines[n][fam_idx].assigned_factories = applied;
    Ok(applied)
}
