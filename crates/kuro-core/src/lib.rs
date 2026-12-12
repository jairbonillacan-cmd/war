#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Núcleo de simulación determinista de Kuro Engine (Total Horizon — Devand).
//! Sin dependencias gráficas ni punto flotante (`f32`/`f64`).

pub mod runtime;

use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{KuroCommand, LocationId, MapMode, NationId, SimDate, SimSpeed, StateId, UiTab};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Umbral a partir del cual se activa paralelismo `rayon` (evita overhead en mapas pequeños v0.1).
pub const PAR_THRESHOLD: usize = 256;

const MAX_CONSOLE_LINES: usize = 64;

/// Estado determinista central del mundo (estructura SoA base que crecerá en Fase 1+).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldState {
    pub date: SimDate,
    pub tick_count: u64,
    pub observe_mode: bool,
    pub map_mode: MapMode,
    pub lut_version: u64,
    pub labels_version: u64,
    /// Dueño de cada localización (Hot SoA column).
    pub loc_owner: Vec<NationId>,
    /// Controlador militar actual (ocupación).
    pub loc_controller: Vec<NationId>,
    /// Banderas de recálculo de modificadores cacheados (Vic3 DD #76).
    pub dirty_modifiers: Vec<bool>,
    /// Recursos base de prueba de la nación del jugador en Fase 0.
    pub player_money: i64,
    pub player_material: i64,
    pub player_manpower: i64,
    pub player_stability: i32,
    pub player_political_power: i32,
    pub data_catalog: DataCatalog,
}

impl WorldState {
    pub fn new_phase0_demo(map: &MapStaticData) -> Self {
        let loc_count = map.location_count as usize;
        let mut loc_owner = Vec::with_capacity(loc_count);
        let mut loc_controller = Vec::with_capacity(loc_count);
        for i in 0..loc_count {
            let nation = NationId((i % 8) as u16);
            loc_owner.push(nation);
            loc_controller.push(nation);
        }
        Self {
            date: SimDate::START_1900,
            tick_count: 0,
            observe_mode: false,
            map_mode: MapMode::Political,
            lut_version: 1,
            labels_version: 1,
            loc_owner,
            loc_controller,
            dirty_modifiers: vec![true; 8],
            player_money: 1_200,
            player_material: 450,
            player_manpower: 120_000,
            player_stability: 75,
            player_political_power: 50,
            data_catalog: DataCatalog::load_default(),
        }
    }

    /// Avanza exactamente 1 día simulado de forma determinista.
    pub fn step_day(&mut self) {
        self.date = self.date.next_day();
        self.tick_count = self.tick_count.saturating_add(1);

        // Recálculo perezoso de modificadores solo si están dirty (Vic3 DD #76).
        for dirty in &mut self.dirty_modifiers {
            if *dirty {
                *dirty = false;
            }
        }

        // Tick mensual mínimo de prueba (crecerá con economía/POPs/eventos en Fases 1 y 4).
        if self.date.is_first_of_month() {
            self.player_money = self.player_money.saturating_add(45);
            self.player_material = self.player_material.saturating_add(18);
            self.player_political_power = self.player_political_power.saturating_add(5);
        }
    }

    /// Genera la textura `Color LUT` de 3 filas (`N × 3`, RGBA8) estilo Imperator/Intel (ADR-004).
    pub fn build_color_lut_rgba8(&self) -> Vec<u8> {
        let n = self.loc_owner.len();
        let mut lut = vec![0u8; n * 3 * 4];
        for i in 0..n {
            let owner_rgb = nation_demo_color(self.loc_owner[i]);
            let ctrl_rgb = nation_demo_color(self.loc_controller[i]);
            // Fila 0: Color primario
            let p0 = i * 4;
            lut[p0] = owner_rgb[0];
            lut[p0 + 1] = owner_rgb[1];
            lut[p0 + 2] = owner_rgb[2];
            lut[p0 + 3] = 255;
            // Fila 1: Color secundario (ocupante)
            let p1 = (n + i) * 4;
            lut[p1] = ctrl_rgb[0];
            lut[p1 + 1] = ctrl_rgb[1];
            lut[p1 + 2] = ctrl_rgb[2];
            lut[p1 + 3] = 255;
            // Fila 2: Flags de resaltado/frontera
            let p2 = (2 * n + i) * 4;
            lut[p2] = 0;
            lut[p2 + 1] = 0;
            lut[p2 + 2] = 0;
            lut[p2 + 3] = 255;
        }
        lut
    }

    /// Calcula el checksum determinista BLAKE3 del estado caliente del mundo.
    pub fn compute_checksum(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.date.day_index.to_le_bytes());
        hasher.update(&self.tick_count.to_le_bytes());
        hasher.update(&[u8::from(self.observe_mode), self.map_mode as u8]);
        hasher.update(&self.player_money.to_le_bytes());
        hasher.update(&self.player_material.to_le_bytes());
        hasher.update(&self.player_manpower.to_le_bytes());
        hasher.update(&self.player_stability.to_le_bytes());
        hasher.update(&self.player_political_power.to_le_bytes());
        for owner in &self.loc_owner {
            hasher.update(&owner.0.to_le_bytes());
        }
        for ctrl in &self.loc_controller {
            hasher.update(&ctrl.0.to_le_bytes());
        }
        *hasher.finalize().as_bytes()
    }

    pub fn compute_checksum_short_hex(&self) -> String {
        let bytes = self.compute_checksum();
        let mut out = String::with_capacity(16);
        for b in bytes.iter().take(8) {
            use std::fmt::Write;
            let _ = write!(&mut out, "{b:02x}");
        }
        out
    }
}

/// Fotografía inmutable publicada lock-free desde `SimWorkerThread` hacia Godot (`ArcSwap`).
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
    pub map_lut: Vec<u8>,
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
    pub console_lines: Vec<String>,
}

/// Registro acotado de mensajes para la Consola Debug F1.
#[derive(Clone, Debug, Default)]
pub struct ConsoleLog {
    lines: VecDeque<String>,
}

impl ConsoleLog {
    pub fn push(&mut self, msg: impl Into<String>) {
        if self.lines.len() >= MAX_CONSOLE_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(msg.into());
    }

    pub fn to_vec(&self) -> Vec<String> {
        self.lines.iter().cloned().collect()
    }
}

const fn nation_demo_color(nation: NationId) -> [u8; 3] {
    match nation.0 % 8 {
        0 => [186, 74, 62],  // Noreste
        1 => [46, 125, 92],  // Altiplano Central
        2 => [56, 114, 170], // Golfo y Sur
        3 => [198, 146, 58], // Norte
        4 => [138, 86, 168], // Occidente
        5 => [72, 158, 152], // Bajío
        6 => [182, 108, 66], // Noroeste
        _ => [94, 154, 78],  // Península de Yucatán
    }
}

/// Estado mutable de sesión (control de reloj y foco de UI) separado del `WorldState` persistible.
#[derive(Clone, Debug)]
pub struct SimSessionState {
    pub paused: bool,
    pub speed: SimSpeed,
    pub active_tab: UiTab,
    pub selected_location: Option<LocationId>,
    pub selected_state: Option<StateId>,
    pub ping_nonce: u64,
    pub snapshot_version: u64,
    pub last_tick_us: u64,
}

impl Default for SimSessionState {
    fn default() -> Self {
        Self {
            paused: true,
            speed: SimSpeed::Paused,
            active_tab: UiTab::None,
            selected_location: None,
            selected_state: None,
            ping_nonce: 0,
            snapshot_version: 1,
            last_tick_us: 0,
        }
    }
}

/// Aplica un comando determinista y devuelve un mensaje de consola opcional.
pub fn apply_world_command(
    world: &mut WorldState,
    session: &mut SimSessionState,
    cmd: KuroCommand,
) -> Option<String> {
    match cmd {
        KuroCommand::SetPaused { paused } => {
            session.paused = paused;
            if paused {
                session.speed = SimSpeed::Paused;
            } else if session.speed == SimSpeed::Paused {
                session.speed = SimSpeed::Speed1;
            }
            None
        }
        KuroCommand::TogglePause => {
            session.paused = !session.paused;
            if !session.paused && session.speed == SimSpeed::Paused {
                session.speed = SimSpeed::Speed1;
            }
            None
        }
        KuroCommand::SetSpeed { speed } => {
            let new_speed = SimSpeed::from_u8(speed);
            session.speed = new_speed;
            session.paused = new_speed == SimSpeed::Paused;
            None
        }
        KuroCommand::SetMapMode { mode } => {
            world.map_mode = MapMode::from_u8(mode);
            world.lut_version = world.lut_version.saturating_add(1);
            None
        }
        KuroCommand::SetUiFocus {
            tab,
            selected_location,
            selected_state,
        } => {
            session.active_tab = tab;
            session.selected_location = selected_location;
            session.selected_state = selected_state;
            None
        }
        KuroCommand::Ping { nonce } => {
            session.ping_nonce = nonce;
            Some(format!("[kuro] pong #{nonce} ({})", world.date))
        }
        KuroCommand::ToggleObserve => {
            world.observe_mode = !world.observe_mode;
            Some(format!(
                "[kuro] observe_mode = {}",
                if world.observe_mode { "ON" } else { "OFF" }
            ))
        }
        KuroCommand::ReloadData => {
            let gen = world.data_catalog.reload();
            world.dirty_modifiers.fill(true);
            world.lut_version = world.lut_version.saturating_add(1);
            Some(format!("[kuro] data reloaded (gen {gen})"))
        }
        KuroCommand::DumpChecksum => {
            let hex = world.compute_checksum_short_hex();
            Some(format!(
                "[kuro] checksum={} date={} tick={}",
                hex, world.date, world.tick_count
            ))
        }
        KuroCommand::GiveResources { money, material } => {
            world.player_money = world.player_money.saturating_add(money);
            world.player_material = world.player_material.saturating_add(material);
            Some(format!(
                "[kuro] resources updated: money={} material={}",
                world.player_money, world.player_material
            ))
        }
        KuroCommand::FireEvent { event_id } => Some(format!(
            "[kuro] event queued: '{event_id}' (runtime completo en T-20)"
        )),
        KuroCommand::Shutdown => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_step_day_is_deterministic() {
        let map = MapStaticData::synthetic_mexico_placeholder();
        let mut w1 = WorldState::new_phase0_demo(&map);
        let mut w2 = WorldState::new_phase0_demo(&map);
        for _ in 0..365 {
            w1.step_day();
            w2.step_day();
        }
        assert_eq!(w1.compute_checksum(), w2.compute_checksum());
        assert_eq!(w1.date.to_string(), "1901-01-01");
    }
}
