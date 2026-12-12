//! Operational Corps, Brigade, Combat Forecast, Active Battles, and Alert ABI types (ADR-005, T-13..T-14).
//!
//! Strictly float-free and deterministic. Presentation clients read these immutable views
//! from `FrameSnapshot` and emit validated `SimCommand`s.

use crate::{CorpsId, LocationId, NationId};
use serde::{Deserialize, Serialize};

/// Three MVP v0.1 land weapon & brigade families (ADR-005).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum BrigadeKind {
    #[default]
    Infantry = 0,
    Artillery = 1,
    Armor = 2,
}

impl BrigadeKind {
    pub const COUNT: usize = 3;

    pub const fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Artillery,
            2 => Self::Armor,
            _ => Self::Infantry,
        }
    }
}

/// Assisted Frontline posture for an Operational Corps (`T-13` ABI, activated in `T-15`).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum FrontlineOrder {
    #[default]
    Manual = 0,
    Defend = 1,
    Attack = 2,
}

impl FrontlineOrder {
    pub const fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Defend,
            2 => Self::Attack,
            _ => Self::Manual,
        }
    }
}

/// Read-only presentation view of one Operational Corps published in `FrameSnapshot`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CorpsSnapshotView {
    pub corps_id: CorpsId,
    pub owner: NationId,
    pub owner_key: String,
    pub ordinal: u16,
    pub location: LocationId,
    pub next_location: Option<LocationId>,
    pub target_location: Option<LocationId>,
    pub move_progress_bp: u16,
    /// Remaining geographic waypoints `[lon_x100, lat_x100]` along active route for arrow rendering.
    pub route_geo_x100: Vec<[i32; 2]>,
    /// Brigade counts `[infantry, artillery, armor]` (sum `3..=5` in v0.1).
    pub brigades: [u8; 3],
    pub org_bp: u16,
    pub strength_bp: u16,
    pub entrench_bp: u16,
    pub supply_bp: u16,
    pub frontline_order: FrontlineOrder,
    pub lon_x100: i32,
    pub lat_x100: i32,
    pub next_lon_x100: i32,
    pub next_lat_x100: i32,
    pub color_rgb: [u8; 3],
    pub is_moving: bool,
    pub in_combat: bool,
}

/// Transparent combat advantage tier shared by Hover Forecast and Active Battle Card (`SCREEN_BLUEPRINTS.md §8`).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum ForecastVerdict {
    ClearAdvantage = 0,
    #[default]
    Contested = 1,
    Disadvantage = 2,
}

impl ForecastVerdict {
    /// Classifies `ratio_bp` (`10_000 = 1.00x`): `>= 1.25x` ClearAdvantage, `>= 0.80x` Contested, else Disadvantage.
    #[inline]
    pub const fn from_ratio_bp(ratio_bp: u32) -> Self {
        if ratio_bp >= 12_500 {
            Self::ClearAdvantage
        } else if ratio_bp >= 8_000 {
            Self::Contested
        } else {
            Self::Disadvantage
        }
    }
}

/// One signed basis-point combat modifier returned by `evaluate_combat_modifiers()`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CombatModifierEntry {
    pub label_key: String,
    pub value_bp: i32,
}

/// Hover Combat Forecast payload computed from the exact same `evaluate_combat_modifiers()` as live combat.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CombatForecastView {
    pub attacker_corps_id: CorpsId,
    pub attacker_ordinal: u16,
    pub attacker_owner_key: String,
    pub attacker_loc_key: String,
    pub target_loc: LocationId,
    pub target_loc_key: String,
    pub defender_owner_key: String,
    pub verdict: ForecastVerdict,
    pub ratio_bp: u32,
    pub attacker_power: i32,
    pub defender_power: i32,
    pub attacker_supply_bp: u16,
    pub top_modifiers: Vec<CombatModifierEntry>,
}

/// Active Battle presentation view published in `FrameSnapshot`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActiveBattleView {
    pub battle_id: u32,
    pub location: LocationId,
    pub location_key: String,
    pub attacker: NationId,
    pub defender: NationId,
    pub attacker_key: String,
    pub defender_key: String,
    pub attacker_corps_count: u16,
    pub defender_corps_count: u16,
    pub progress_bp: u16,
    pub verdict: ForecastVerdict,
    pub ratio_bp: u32,
    pub attacker_org_bp: u16,
    pub defender_org_bp: u16,
    pub top_modifiers: Vec<CombatModifierEntry>,
    pub lon_x100: i32,
    pub lat_x100: i32,
    pub days_elapsed: u16,
}

/// Non-blocking Tier-3 Tactical Alert Pill categories (`NEWS_AND_EVENTS_SYSTEM.md §4.2-4.5`).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum AlertKind {
    #[default]
    WarDeclared = 0,
    Encirclement = 1,
    PocketSurrendered = 2,
    CapitalCapture = 3,
    CapitalFalling = 4,
    CaptureBlocked = 5,
    StateCaptured = 6,
}

/// Alert priority tier controlling pill bar color & auto-pause eligibility.
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum AlertPriority {
    P0Critical = 0,
    #[default]
    P1High = 1,
    P2Normal = 2,
}

/// Non-blocking Tier-3 Tactical Alert Pill published in `FrameSnapshot`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TacticalAlertView {
    pub id: u32,
    pub kind: AlertKind,
    pub priority: AlertPriority,
    pub title_key: String,
    pub arg_key: String,
    pub location: LocationId,
    pub lon_x100: i32,
    pub lat_x100: i32,
    pub days_remaining: u8,
    pub count: u16,
}

/// Contested border segment between two adjacent locations controlled by nations at war (`T-15`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct FrontlineSegmentView {
    pub loc_a: LocationId,
    pub loc_b: LocationId,
    pub nation_a: NationId,
    pub nation_b: NationId,
    pub lon_a_x100: i32,
    pub lat_a_x100: i32,
    pub lon_b_x100: i32,
    pub lat_b_x100: i32,
}

/// Strategic rail corridor segment rendered in Map Mode 3 (Supply) (`T-15`, `tokens.json`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RailSegmentView {
    pub loc_a: LocationId,
    pub loc_b: LocationId,
    pub lon_a_x100: i32,
    pub lat_a_x100: i32,
    pub lon_b_x100: i32,
    pub lat_b_x100: i32,
    pub intact: bool,
}

/// Supply Hub marker rendered in Map Mode 3 (Supply) (`T-15`, `tokens.json`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SupplyHubView {
    pub location: LocationId,
    pub owner: NationId,
    pub lon_x100: i32,
    pub lat_x100: i32,
    pub is_national_capital: bool,
    pub supply_bp: u16,
}
