#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Tipos deterministas base de Kuro Engine (Total Horizon — Devand).
//! Prohibido usar punto flotante (`f32`/`f64`) en este crate.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Identificador denso de localización táctica (`~80` en MVP v0.1, `~15,000` en Mundo v1.0).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct LocationId(pub u32);

/// Identificador denso de Estado / Provincia (32 en México).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct StateId(pub u16);

/// Identificador denso de Macrorregión (8 en México).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct MacroRegionId(pub u8);

/// Identificador denso de Nación / Facción (OnMap u OffMap).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct NationId(pub u16);

/// Identificador denso de Cuerpo Operacional.
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd, Serialize, Deserialize,
)]
pub struct CorpsId(pub u32);

/// Punto fijo determinista (escala 1 / 10_000 = 4 decimales, aritmética saturada anti-overflow).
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

/// Fecha simulada sin techo temporal (`day_index = 0` equivale a `1900-01-01`).
#[derive(
    Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub struct SimDate {
    pub day_index: i64,
}

impl SimDate {
    /// Días transcurridos entre `0000-03-01` (época proleptica de Hinnant) y `1900-01-01`.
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

    /// Convierte `day_index` a `(año, mes, día)` gregoriano usando algoritmo exacto de Howard Hinnant.
    pub const fn to_ymd(self) -> (i64, u8, u8) {
        let z = self.day_index.saturating_add(Self::EPOCH_1900_01_01_CIVIL);
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64; // [0, 146096]
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
        let y = (yoe as i64) + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
        let mp = (5 * doy + 2) / 153; // [0, 11]
        let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
        let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
        let year = y + if m <= 2 { 1 } else { 0 };
        (year, m as u8, d as u8)
    }

    /// Devuelve `true` si hoy es día 1 del mes.
    #[inline]
    pub const fn is_first_of_month(self) -> bool {
        let (_, _, d) = self.to_ymd();
        d == 1
    }

    /// Devuelve `true` si hoy es 1 de enero.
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

/// Velocidad del reloj de simulación (0 = Pausa, 1..=5).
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

    /// Intervalo objetivo en milisegundos por día simulado (`None` = pausado, `0` = máximo sin espera).
    pub const fn ms_per_day(self) -> Option<u64> {
        match self {
            Self::Paused => None,
            Self::Speed1 => Some(800),
            Self::Speed2 => Some(400),
            Self::Speed3 => Some(180),
            Self::Speed4 => Some(60),
            Self::Speed5 => Some(4),
        }
    }
}

/// Modos de mapa del Lean MVP v0.1 (`1..=3`).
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

/// Pestaña activa de UI reportada por Godot mediante `SetUiFocus` (ADR-009 / ADR-011).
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

/// Comandos deterministas enviados desde Godot/UI hacia `SimWorkerThread`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum KuroCommand {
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
    /// Comandos de Consola Debug F1 (estilo Jomini, NFR-08).
    ToggleObserve,
    ReloadData,
    DumpChecksum,
    GiveResources {
        money: i64,
        material: i64,
    },
    FireEvent {
        event_id: String,
    },
    Shutdown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_date_gregorian_accuracy_1900_to_2150() {
        assert_eq!(SimDate::START_1900.to_ymd(), (1900, 1, 1));
        assert_eq!(SimDate::START_1900.to_string(), "1900-01-01");
        // 1900 NO es bisiesto: 31 + 28 = 59 días después es 1900-03-01
        assert_eq!(SimDate::new(59).to_ymd(), (1900, 3, 1));
        // 1904 SÍ es bisiesto: 1900(365)+1901(365)+1902(365)+1903(365) = 1460 -> 1904-01-01
        assert_eq!(SimDate::new(1460).to_ymd(), (1904, 1, 1));
        assert_eq!(SimDate::new(1460 + 59).to_ymd(), (1904, 2, 29));
        // 2000 SÍ es bisiesto: 1900..2000 tiene 24 años bisiestos (1904..1996) = 36524 días
        assert_eq!(SimDate::new(36_524).to_ymd(), (2000, 1, 1));
        // Año 2150 (extensibilidad post-2100) sin overflow
        let d_2150 = SimDate::new(91_311);
        let (y, _, _) = d_2150.to_ymd();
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
}
