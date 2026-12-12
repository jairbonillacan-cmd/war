#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Stable ABI and deterministic domain primitives for Kuro Engine (Total Horizon — Devand).
//!
//! Architectural constraint (ADR-013): internal optimization tasks MUST NOT break this ABI.
//! Floating-point arithmetic (`f32`/`f64`) is strictly denied in this crate.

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

/// Deterministic fixed-point number (scale `1 / 10_000` = 4 decimal places, saturating math).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub struct Fx64(pub i64);

impl Fx64 {
    pub const SCALE: i64 = 10_000;
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(Self::SCALE);

    #[inline]
    pub const fn from_int(value: i64) -> Self {
        Self(value.saturating_mul(Self::SCALE))
    }

    #[inline]
    pub const fn from_raw(raw: i64) -> Self {
        Self(raw)
    }

    #[inline]
    pub const fn raw(self) -> i64 {
        self.0
    }

    #[inline]
    pub const fn saturating_add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }

    #[inline]
    pub const fn saturating_sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }

    #[inline]
    pub const fn saturating_mul(self, rhs: Self) -> Self {
        let wide = (self.0 as i128).saturating_mul(rhs.0 as i128) / (Self::SCALE as i128);
        if wide > i64::MAX as i128 {
            Self(i64::MAX)
        } else if wide < i64::MIN as i128 {
            Self(i64::MIN)
        } else {
            Self(wide as i64)
        }
    }
}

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
    GiveResources { money: i64, material: i64 },
    FireEvent { event_id: String },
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

/// Immutable, client-agnostic snapshot published lock-free by `kuro-runtime` (`ArcSwap`).
/// Shared buffers (`map_lut`, `console_lines`) are `Arc`-cached to avoid per-snapshot reallocations.
#[derive(Clone, Debug)]
pub struct FrameSnapshot {
    pub snapshot_version: u64,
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
    pub player_money: i64,
    pub player_material: i64,
    pub player_manpower: i64,
    pub player_stability: i32,
    pub player_political_power: i32,
    pub active_tab: UiTab,
    pub selected_location: Option<LocationId>,
    pub selected_state: Option<StateId>,
    pub ping_nonce: u64,
    pub console_lines: Arc<Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_date_gregorian_accuracy_1900_to_2150() {
        assert_eq!(SimDate::START_1900.to_ymd(), (1900, 1, 1));
        assert_eq!(SimDate::START_1900.to_string(), "1900-01-01");
        // 1900 is NOT a leap year: 31 + 28 = 59 days -> 1900-03-01
        assert_eq!(SimDate::new(59).to_ymd(), (1900, 3, 1));
        // 1904 IS a leap year: 4 * 365 = 1460 -> 1904-01-01
        assert_eq!(SimDate::new(1460).to_ymd(), (1904, 1, 1));
        assert_eq!(SimDate::new(1460 + 59).to_ymd(), (1904, 2, 29));
        // 2000 IS a leap year: 1900..2000 has 24 leap years = 36,524 days
        assert_eq!(SimDate::new(36_524).to_ymd(), (2000, 1, 1));
        // Year 2150 (post-2100 extensibility) without overflow
        let (y, _, _) = SimDate::new(91_311).to_ymd();
        assert_eq!(y, 2150);
    }

    #[test]
    fn fx64_saturates_without_overflow() {
        let max = Fx64::from_raw(i64::MAX);
        assert_eq!(max.saturating_add(Fx64::ONE).raw(), i64::MAX);
        assert_eq!(
            Fx64::from_int(3).saturating_mul(Fx64::from_int(4)),
            Fx64::from_int(12)
        );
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
                speed: 4
            }))
        );
    }
}
