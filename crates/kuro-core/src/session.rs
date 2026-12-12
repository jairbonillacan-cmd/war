//! Ephemeral session state and F1 console log buffer kept separate from deterministic `WorldState`.

use crate::{SimCommandOutcome, StepMetrics};
use kuro_types::{CorpsId, LocationId, MapMode, NationId, SimSpeed, StateId, UiTab};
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
    pub player_nation: NationId,
    pub last_save_notice: String,
    pub map_mode: MapMode,
    pub lut_version: u64,
    pub labels_version: u64,
    pub corps_version: u64,
    pub battles_version: u64,
    pub production_version: u64,
    pub tech_version: u64,
    pub country_version: u64,
    pub diplomacy_version: u64,
    pub events_version: u64,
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
            player_nation: NationId(0),
            last_save_notice: String::new(),
            map_mode: MapMode::Political,
            lut_version: 1,
            labels_version: 1,
            corps_version: 1,
            battles_version: 1,
            production_version: 1,
            tech_version: 1,
            country_version: 1,
            diplomacy_version: 1,
            events_version: 1,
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

impl SimSessionState {
    /// Forces every cached presentation view to rebuild (used on NewCampaign / LoadGame).
    pub fn bump_all_versions(&mut self) {
        self.lut_version = self.lut_version.saturating_add(1);
        self.labels_version = self.labels_version.saturating_add(1);
        self.corps_version = self.corps_version.saturating_add(1);
        self.battles_version = self.battles_version.saturating_add(1);
        self.production_version = self.production_version.saturating_add(1);
        self.tech_version = self.tech_version.saturating_add(1);
        self.country_version = self.country_version.saturating_add(1);
        self.diplomacy_version = self.diplomacy_version.saturating_add(1);
        self.events_version = self.events_version.saturating_add(1);
    }

    /// Applies dirty version bumps returned by a deterministic `SimCommand`.
    pub fn bump_from_command(&mut self, o: &SimCommandOutcome) {
        if o.lut_dirty {
            self.lut_version = self.lut_version.saturating_add(1);
        }
        if o.labels_dirty {
            self.labels_version = self.labels_version.saturating_add(1);
        }
        if o.corps_dirty {
            self.corps_version = self.corps_version.saturating_add(1);
        }
        if o.battles_dirty {
            self.battles_version = self.battles_version.saturating_add(1);
        }
        if o.production_dirty {
            self.production_version = self.production_version.saturating_add(1);
        }
        if o.tech_dirty {
            self.tech_version = self.tech_version.saturating_add(1);
        }
        if o.country_dirty {
            self.country_version = self.country_version.saturating_add(1);
        }
        if o.diplomacy_dirty {
            self.diplomacy_version = self.diplomacy_version.saturating_add(1);
        }
        if o.events_dirty {
            self.events_version = self.events_version.saturating_add(1);
        }
    }

    /// Applies dirty version bumps returned by `step_day_with_context`.
    pub fn bump_from_metrics(&mut self, m: &StepMetrics) {
        if m.lut_dirty
            || (self.map_mode == MapMode::Supply
                && (m.supply_lut_dirty || m.active_locations_processed > 0))
        {
            self.lut_version = self.lut_version.saturating_add(1);
        }
        if m.lut_dirty {
            self.diplomacy_version = self.diplomacy_version.saturating_add(1);
        }
        if m.corps_dirty || m.active_corps_processed > 0 {
            self.corps_version = self.corps_version.saturating_add(1);
        }
        if m.battles_dirty || m.active_battles_processed > 0 {
            self.battles_version = self.battles_version.saturating_add(1);
        }
        if m.production_dirty {
            self.production_version = self.production_version.saturating_add(1);
        }
        if m.tech_dirty {
            self.tech_version = self.tech_version.saturating_add(1);
        }
        if m.country_dirty {
            self.country_version = self.country_version.saturating_add(1);
        }
        if m.events_dirty {
            self.events_version = self.events_version.saturating_add(1);
        }
    }
}
