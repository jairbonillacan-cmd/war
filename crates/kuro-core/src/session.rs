//! Ephemeral session state and F1 console log buffer kept separate from deterministic `WorldState`.

use kuro_types::{CorpsId, LocationId, MapMode, SimSpeed, StateId, UiTab};
use std::collections::VecDeque;

const MAX_CONSOLE_LINES: usize = 64;

/// Bounded ring buffer for the F1 Debug Console log with monotonic version tracking.
#[derive(Clone, Debug, Default)]
pub struct ConsoleLog {
    lines: VecDeque<String>,
    version: u64,
}

impl ConsoleLog {
    pub fn push(&mut self, msg: impl Into<String>) {
        if self.lines.len() >= MAX_CONSOLE_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(msg.into());
        self.version = self.version.saturating_add(1);
    }

    #[inline]
    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn to_vec(&self) -> Vec<String> {
        self.lines.iter().cloned().collect()
    }
}

/// Ephemeral session and presentation-view state kept strictly separate from deterministic `WorldState`.
#[derive(Clone, Debug)]
pub struct SimSessionState {
    pub paused: bool,
    pub speed: SimSpeed,
    pub observe_mode: bool,
    pub map_mode: MapMode,
    pub lut_version: u64,
    pub labels_version: u64,
    pub corps_version: u64,
    pub battles_version: u64,
    pub production_version: u64,
    pub tech_version: u64,
    pub country_version: u64,
    pub active_tab: UiTab,
    pub hovered_location: Option<LocationId>,
    pub selected_location: Option<LocationId>,
    pub selected_state: Option<StateId>,
    pub selected_corps: Vec<CorpsId>,
    pub ping_nonce: u64,
    pub snapshot_version: u64,
    pub last_tick_us: u64,
}

impl Default for SimSessionState {
    fn default() -> Self {
        Self {
            paused: true,
            speed: SimSpeed::Paused,
            observe_mode: false,
            map_mode: MapMode::Political,
            lut_version: 1,
            labels_version: 1,
            corps_version: 1,
            battles_version: 1,
            production_version: 1,
            tech_version: 1,
            country_version: 1,
            active_tab: UiTab::None,
            hovered_location: None,
            selected_location: None,
            selected_state: None,
            selected_corps: Vec::new(),
            ping_nonce: 0,
            snapshot_version: 1,
            last_tick_us: 0,
        }
    }
}
