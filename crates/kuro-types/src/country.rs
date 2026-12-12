//! Country Management ABI: 4 Buildings, 3 National Laws, Construction Queue, and State Overview (`T-18`).
//!
//! Strictly float-free and deterministic.

use crate::{LocationId, NationId, StateId};
use serde::{Deserialize, Serialize};

/// Four MVP v0.1 buildable structures (`PRD.md`, `SCREEN_BLUEPRINTS.md §6.1`).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum BuildingKind {
    #[default]
    CivFactory = 0,
    MilFactory = 1,
    Infrastructure = 2,
    Fortification = 3,
}

impl BuildingKind {
    pub const fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::MilFactory,
            2 => Self::Infrastructure,
            3 => Self::Fortification,
            _ => Self::CivFactory,
        }
    }
}

/// Three one-click National Law categories (`50 PP` per change, `SCREEN_BLUEPRINTS.md §6.1`).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum LawCategory {
    #[default]
    Taxes = 0,
    Conscription = 1,
    Economy = 2,
}

impl LawCategory {
    pub const fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Conscription,
            2 => Self::Economy,
            _ => Self::Taxes,
        }
    }
}

/// One queued or active building project in a nation's Construction Queue.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConstructionItemView {
    pub state_id: StateId,
    pub state_key: String,
    pub building: BuildingKind,
    pub progress_bp: u16,
    pub days_remaining: u16,
}

/// Summary row for one owned administrative State in the Country & Laws tab.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OwnedStateView {
    pub state_id: StateId,
    pub state_key: String,
    pub capital_loc: LocationId,
    pub population: i64,
    pub control_bp: u16,
    pub civ_factories: u16,
    pub mil_factories: u16,
    pub infra_level: u8,
    pub capital_fort_level: u8,
    pub monthly_tax: i64,
    pub monthly_material: i64,
}

/// Consolidated presentation payload for Tab 1 — Country & Laws (`Q`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct NationCountryView {
    pub nation_id: NationId,
    pub bloc_key: String,
    pub trait_key: String,
    pub tax_law: u8,
    pub conscription_law: u8,
    pub economy_law: u8,
    pub construction_speed_bp: u16,
    pub monthly_money_net: i64,
    pub monthly_material_net: i64,
    pub monthly_manpower_net: i64,
    pub queue: Vec<ConstructionItemView>,
    pub states: Vec<OwnedStateView>,
}
