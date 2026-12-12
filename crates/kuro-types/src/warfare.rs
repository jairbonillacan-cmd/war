//! Operational Corps, Brigade, and Land Warfare ABI types (ADR-005, T-13+).
//!
//! Strictly float-free and deterministic. Presentation clients read `CorpsSnapshotView`
//! from `FrameSnapshot` and emit validated `SimCommand`s (`MoveCorps`, `HaltCorps`).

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
