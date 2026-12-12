#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Datos estáticos de mapa y grafo CSR de Kuro Engine (sin punto flotante).
//! Compartido inmutablemente vía `Arc<MapStaticData>` entre `SimWorkerThread` y `KuroBridge`.

use kuro_types::LocationId;
use serde::{Deserialize, Serialize};

/// Identificador centinela para agua / fuera del mapa en `ids`.
pub const NO_LOCATION_ID: u16 = u16::MAX;

/// Datos inmutables del mapa cargados al iniciar escenario (Cold Data, ADR-002 / ADR-009).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapStaticData {
    pub width: u32,
    pub height: u32,
    pub location_count: u32,
    /// Buffer plano `width * height` con `LocationId` (`u16::MAX` = sin localización).
    pub ids: Vec<u16>,
}

impl MapStaticData {
    /// Crea un mapa sintético pequeño de prueba para Fase 0 (`80` localizaciones en grilla `10x8`).
    pub fn synthetic_mexico_placeholder() -> Self {
        let width: u32 = 10;
        let height: u32 = 8;
        let mut ids = Vec::with_capacity((width * height) as usize);
        for idx in 0..(width * height) {
            ids.push(idx as u16);
        }
        Self {
            width,
            height,
            location_count: width * height,
            ids,
        }
    }

    /// Picking O(1) determinista usando coordenadas UV normalizadas en basis points (`0..=10_000`).
    /// La conversión `f32 -> u32` ocurre en `kuro-godot` para mantener `kuro-map` 100% libre de floats.
    #[inline]
    pub fn pick_location_bp(&self, u_bp: u32, v_bp: u32) -> Option<LocationId> {
        if self.width == 0 || self.height == 0 || u_bp > 10_000 || v_bp > 10_000 {
            return None;
        }
        let x = ((u64::from(u_bp) * u64::from(self.width)) / 10_001) as u32;
        let y = ((u64::from(v_bp) * u64::from(self.height)) / 10_001) as u32;
        let idx = (y as usize)
            .checked_mul(self.width as usize)?
            .checked_add(x as usize)?;
        let raw_id = *self.ids.get(idx)?;
        if raw_id == NO_LOCATION_ID {
            None
        } else {
            Some(LocationId(u32::from(raw_id)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_location_bp_is_o1_and_bounds_safe() {
        let map = MapStaticData::synthetic_mexico_placeholder();
        assert_eq!(map.pick_location_bp(0, 0), Some(LocationId(0)));
        assert_eq!(map.pick_location_bp(9_999, 9_999), Some(LocationId(79)));
        assert_eq!(map.pick_location_bp(10_001, 5_000), None);
    }
}
