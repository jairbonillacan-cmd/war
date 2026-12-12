#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Stable ABI and deterministic domain primitives for Kuro Engine (Total Horizon — Devand).
//!
//! Architectural constraint (ADR-013): internal optimization tasks MUST NOT break this ABI.
//! Floating-point arithmetic (`f32`/`f64`) is strictly denied in this crate.

pub mod fx64;
#[cfg(test)]
mod proptests;
pub mod rng;
pub mod warfare;

pub use fx64::Fx64;
pub use rng::DeterministicRng;
pub use warfare::{
    ActiveBattleView, AlertKind, AlertPriority, BrigadeKind, CombatForecastView,
    CombatModifierEntry, CorpsSnapshotView, ForecastVerdict, FrontlineOrder, TacticalAlertView,
};

use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;

/// Dense identifier for a tactical location (`~80` in Lean MVP v0.1, `~15,000` in World v1.0).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct LocationId(pub u32);

/// Dense identifier for a State / Province (32 states in Mexico).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct StateId(pub u16);

/// Dense identifier for a Macro-Region (8 regional theaters in Mexico).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct MacroRegionId(pub u8);

/// Dense identifier for a Nation / Faction (OnMap or OffMap).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct NationId(pub u16);

/// Dense identifier for an Operational Corps.
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct CorpsId(pub u32);

/// Dense identifier for a Terrain definition loaded from `data/terrain/terrains.ron`.
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct TerrainId(pub u8);

/// Unbounded simulation date (`day_index = 0` maps to `1900-01-01`; supports `1900 -> infinity`).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub struct SimDate {
    pub day_index: i64,
}

impl SimDate {
    /// Days between Howard Hinnant's proleptic epoch (`0000-03-01`) and `1900-01-01`.
    const EPOCH_1900_01_01_CIVIL: i64 = 693_901;

    pub const START_1900: Self = Self { day_index: 0 };

    #[inline]
    pub const fn new(day_index: i64) -> Self {
        Self { day_index }
    }

    #[inline]
    pub const fn next_day(self) -> Self {
        Self {
            day_index: self.day_index.saturating_add(1),
        }
    }

    /// Converts `day_index` into Gregorian `(year, month, day)` using Hinnant's civil algorithm.
    pub const fn to_ymd(self) -> (i64, u8, u8) {
        let z = self.day_index.saturating_add(Self::EPOCH_1900_01_01_CIVIL);
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = (yoe as i64) + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = y + if m <= 2 { 1 } else { 0 };
        (year, m as u8, d as u8)
    }

    #[inline]
    pub const fn is_first_of_month(self) -> bool {
        let (_, _, d) = self.to_ymd();
        d == 1
    }

    #[inline]
    pub const fn is_first_of_year(self) -> bool {
        let (_, m, d) = self.to_ymd();
        m == 1 && d == 1
    }
}

impl fmt::Display for SimDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, m, d) = self.to_ymd();
        write!(f, "{y:04}-{m:02}-{d:02}")
    }
}

/// Simulation clock speed (`0` = Paused, `1..=5` = Speed 1 to 5).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum SimSpeed {
    #[default]
    Paused = 0,
    Speed1 = 1,
    Speed2 = 2,
    Speed3 = 3,
    Speed4 = 4,
    Speed5 = 5,
}

impl SimSpeed {
    pub const fn from_u8(val: u8) -> Self {
        match val {
            0 => Self::Paused,
            1 => Self::Speed1,
            2 => Self::Speed2,
            3 => Self::Speed3,
            4 => Self::Speed4,
            _ => Self::Speed5,
        }
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Target wall-clock delay in milliseconds per simulated day (`None` = paused, `Some(0)` = uncapped Speed 5).
    pub const fn ms_per_day(self) -> Option<u64> {
        match self {
            Self::Paused => None,
            Self::Speed1 => Some(800),
            Self::Speed2 => Some(400),
            Self::Speed3 => Some(180),
            Self::Speed4 => Some(60),
            Self::Speed5 => Some(0),
        }
    }
}

/// Active map overlay modes for Lean MVP v0.1 (`1..=3`).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MapMode {
    #[default]
    Political = 0,
    Terrain = 1,
    Supply = 2,
}

impl MapMode {
    pub const fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Terrain,
            2 => Self::Supply,
            _ => Self::Political,
        }
    }
}

/// Active primary UI panel reported by any presentation client via `SetUiFocus` (ADR-009/011).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum UiTab {
    #[default]
    None = 0,
    Country = 1,
    WeaponsTech = 2,
    Diplomacy = 3,
    Army = 4,
}

/// Deterministic gameplay commands that mutate `WorldState` (shared by humans and `kuro-ai`).
/// AI actors can ONLY emit `SimCommand`, making runtime control emission type-impossible.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SimCommand {
    GiveResources {
        money: i64,
        material: i64,
    },
    FireEvent {
        event_id: String,
    },
    MoveCorps {
        corps_id: CorpsId,
        target: LocationId,
        #[serde(default)]
        append_queue: bool,
    },
    HaltCorps {
        corps_id: CorpsId,
    },
    DeclareWar {
        attacker: NationId,
        defender: NationId,
    },
    SetFortLevel {
        location: LocationId,
        level: u8,
    },
}

/// Local client and worker-thread controls that affect `SimSessionState` or runtime execution
/// without mutating deterministic simulation rules.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuntimeControl {
    SetPaused {
        paused: bool,
    },
    TogglePause,
    SetSpeed {
        speed: u8,
    },
    SetMapMode {
        mode: u8,
    },
    SetUiFocus {
        tab: UiTab,
        selected_location: Option<LocationId>,
        selected_state: Option<StateId>,
    },
    SetHoverLocation {
        location: Option<LocationId>,
    },
    SelectCorps {
        corps_ids: Vec<CorpsId>,
    },
    Ping {
        nonce: u64,
    },
    ToggleObserve,
    ReloadData,
    DumpChecksum,
    Shutdown,
}

/// Unified message envelope sent over the bounded SPSC channel to `SimWorkerThread`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RuntimeMessage {
    Sim(SimCommand),
    Control(RuntimeControl),
}

impl From<SimCommand> for RuntimeMessage {
    fn from(cmd: SimCommand) -> Self {
        Self::Sim(cmd)
    }
}

impl From<RuntimeControl> for RuntimeMessage {
    fn from(ctrl: RuntimeControl) -> Self {
        Self::Control(ctrl)
    }
}

/// Pre-computed bottom-left Inspector payload for the currently selected location (ADR-009/011).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SelectedLocationView {
    pub location_id: LocationId,
    pub location_key: String,
    pub state_id: StateId,
    pub state_key: String,
    pub terrain_id: TerrainId,
    pub terrain_key: String,
    pub defense_bonus_bp: i32,
    pub is_state_capital: bool,
    pub impassable: bool,
    pub owner_nation: NationId,
    pub owner_key: String,
    pub owner_trait_key: String,
    pub owner_color_rgb: [u8; 3],
    pub control_bp: u16,
    pub supply_bp: u16,
    pub is_foreign: bool,
    pub iso_a3: String,
    pub continent_key: String,
}

/// Cached map label anchored at a geographic coordinate (recomputed ONLY on `labels_version`).
/// Tiers: `0` = World major powers (globe), `1` = 8 Mexican Regional Blocs, `2` = 32 Mexican States.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct MapLabelView {
    pub nation_id: NationId,
    pub text_key: String,
    pub u_bp: u32,
    pub v_bp: u32,
    pub lon_x100: i32,
    pub lat_x100: i32,
    pub tier: u8,
    pub color_rgb: [u8; 3],
    pub location_count: u32,
}

/// Immutable, client-agnostic snapshot published lock-free by `kuro-runtime` (`ArcSwap`).
/// Shared buffers (`map_lut`, `console_lines`, `map_labels`) are `Arc`-cached to avoid reallocations.
#[derive(Clone, Debug)]
pub struct FrameSnapshot {
    pub snapshot_version: u64,
    pub location_count: u32,
    pub date: SimDate,
    pub date_text: String,
    pub tick_count: u64,
    pub paused: bool,
    pub speed: SimSpeed,
    pub observe_mode: bool,
    pub map_mode: MapMode,
    pub last_tick_us: u64,
    pub checksum_short: String,
    pub lut_version: u64,
    pub map_lut: Arc<Vec<u8>>,
    pub labels_version: u64,
    pub map_labels: Arc<Vec<MapLabelView>>,
    pub player_money: i64,
    pub player_material: i64,
    pub player_manpower: i64,
    pub player_stability: i32,
    pub player_political_power: i32,
    pub active_tab: UiTab,
    pub hovered_location: Option<LocationId>,
    pub selected_location: Option<LocationId>,
    pub selected_state: Option<StateId>,
    pub selected_location_view: Option<SelectedLocationView>,
    pub corps_version: u64,
    pub corps: Arc<Vec<CorpsSnapshotView>>,
    pub selected_corps: Arc<Vec<CorpsId>>,
    pub battles_version: u64,
    pub battles: Arc<Vec<ActiveBattleView>>,
    pub alerts: Arc<Vec<TacticalAlertView>>,
    pub combat_forecast: Option<CombatForecastView>,
    pub wars: Arc<Vec<[u16; 2]>>,
    pub ping_nonce: u64,
    pub console_lines: Arc<Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_leap_year(year: i64) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    #[test]
    fn sim_date_gregorian_accuracy_1900_to_2500() {
        assert_eq!(SimDate::START_1900.to_ymd(), (1900, 1, 1));
        assert_eq!(SimDate::START_1900.to_string(), "1900-01-01");
        assert!(SimDate::START_1900.is_first_of_year());
        assert!(SimDate::START_1900.is_first_of_month());

        // Walk every single day from 1900-01-01 through 2500-12-31 (601 full years)
        // verifying Gregorian leap-year rules including 1900, 2000, 2100, 2200, 2300, 2400.
        let mut expected_y: i64 = 1900;
        let mut expected_m: u8 = 1;
        let mut expected_d: u8 = 1;
        let mut cur = SimDate::START_1900;

        while expected_y <= 2500 {
            assert_eq!(cur.to_ymd(), (expected_y, expected_m, expected_d));
            assert_eq!(cur.is_first_of_month(), expected_d == 1);
            assert_eq!(cur.is_first_of_year(), expected_m == 1 && expected_d == 1);

            let days_in_month = match expected_m {
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                4 | 6 | 9 | 11 => 30,
                2 => {
                    if is_leap_year(expected_y) {
                        29
                    } else {
                        28
                    }
                }
                _ => 30,
            };
            expected_d += 1;
            if expected_d > days_in_month {
                expected_d = 1;
                expected_m += 1;
                if expected_m > 12 {
                    expected_m = 1;
                    expected_y += 1;
                }
            }
            cur = cur.next_day();
        }
        assert_eq!(cur.to_ymd(), (2501, 1, 1));
    }

    #[test]
    fn runtime_message_deserializes_sim_and_control_from_flat_json() {
        let sim_json = r#"{"type":"give_resources","money":250,"material":100}"#;
        let sim_parsed = serde_json::from_str::<RuntimeMessage>(sim_json);
        assert_eq!(
            sim_parsed.ok(),
            Some(RuntimeMessage::Sim(SimCommand::GiveResources {
                money: 250,
                material: 100,
            }))
        );

        let ctrl_json = r#"{"type":"set_speed","speed":4}"#;
        let ctrl_parsed = serde_json::from_str::<RuntimeMessage>(ctrl_json);
        assert_eq!(
            ctrl_parsed.ok(),
            Some(RuntimeMessage::Control(RuntimeControl::SetSpeed {
                speed: 4,
            }))
        );
    }
}
