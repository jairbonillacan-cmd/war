//! 3-Axis Weapon Designer, Military Production Lines, and Flat Stockpile ABI views (`T-16`, ADR-005).
//!
//! Strictly float-free and deterministic.

use crate::BrigadeKind;
use serde::{Deserialize, Serialize};

/// Presentation view of a nation's active weapon model for one of the 3 land families.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct WeaponModelView {
    pub family: BrigadeKind,
    pub generation: u8,
    pub name: String,
    pub attack_pts: u8,
    pub defense_pts: u8,
    pub mass_prod_pts: u8,
    pub max_dp: u8,
    pub effective_attack: i32,
    pub effective_defense: i32,
    /// Unit Industrial Material / factory effort cost in basis points (`10_000 = 1.00`).
    pub unit_cost_bp: i32,
}

/// Presentation view of one family's Military Production Line & consolidated 3-tier flat stockpile.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProductionLineView {
    pub family: BrigadeKind,
    pub assigned_factories: u16,
    /// Line efficiency in basis points (`4_000 = 40%` base -> `10_000 = 100%` over 90 days).
    pub efficiency_bp: u16,
    /// Estimated daily units produced (`x100` fixed-point hundredths of a unit).
    pub daily_output_x100: i32,
    pub stockpile_current: i32,
    pub stockpile_prev: i32,
    pub stockpile_reserve: i32,
}

/// Consolidated presentation payload for a nation's Weapon Designer & Military Production Lines.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct NationProductionView {
    pub total_mil_factories: u16,
    pub assigned_mil_factories: u16,
    pub free_mil_factories: u16,
    pub mil_output_bp: u16,
    pub models: Vec<WeaponModelView>,
    pub lines: Vec<ProductionLineView>,
}
