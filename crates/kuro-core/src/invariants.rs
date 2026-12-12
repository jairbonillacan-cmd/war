//! Post-tick invariant verification for `WorldState` (T-07 Polish Gate).

use crate::tables::MAX_BP;
use crate::WorldState;

impl WorldState {
    /// Verifies bounds, non-negative resources/population, valid IDs, and sleep-list integrity.
    pub fn verify_invariants(&self) -> Result<(), String> {
        let n_locs = self.locations.len();
        let n_states = self.states.len();
        let n_nations = self.nations.len();

        if n_locs == 0 || n_states == 0 || n_nations == 0 {
            return Err("Empty SoA table detected".to_string());
        }
        if self.locations.controller.len() != n_locs
            || self.locations.state_id.len() != n_locs
            || self.locations.supply_bp.len() != n_locs
            || self.locations.active_flags.len() != n_locs
        {
            return Err("LocationHot column length mismatch".to_string());
        }
        if self.states.population.len() != n_states
            || self.states.control_bp.len() != n_states
            || self.states.is_active_control.len() != n_states
        {
            return Err("StateTable column length mismatch".to_string());
        }

        for n in 0..n_nations {
            if self.nations.manpower[n] < 0 {
                return Err(format!("Negative manpower for nation {n}"));
            }
            if self.nations.stability_bp[n] > MAX_BP {
                return Err(format!("stability_bp out of bounds for nation {n}"));
            }
        }
        for s in 0..n_states {
            if (self.states.owner[s].0 as usize) >= n_nations {
                return Err(format!("Invalid nation owner on state {s}"));
            }
            if (self.states.capital[s].0 as usize) >= n_locs {
                return Err(format!("Invalid capital location on state {s}"));
            }
            if self.states.population[s] < 0 {
                return Err(format!("Negative population on state {s}"));
            }
            if self.states.control_bp[s] > MAX_BP {
                return Err(format!("control_bp > 10_000 on state {s}"));
            }
        }
        for &st in &self.states.active_control_states {
            let idx = st.0 as usize;
            if idx >= n_states || !self.states.is_active_control[idx] {
                return Err(format!("Corrupt active_control_states entry {idx}"));
            }
        }
        for i in 0..n_locs {
            if (self.locations.owner[i].0 as usize) >= n_nations
                || (self.locations.controller[i].0 as usize) >= n_nations
            {
                return Err(format!("Invalid nation ID on location {i}"));
            }
            if (self.locations.state_id[i].0 as usize) >= n_states {
                return Err(format!("Invalid state ID on location {i}"));
            }
            if self.locations.supply_bp[i] > MAX_BP {
                return Err(format!("supply_bp > 10_000 on location {i}"));
            }
        }
        for &loc in &self.locations.active_locations {
            let idx = loc.0 as usize;
            if idx >= n_locs || self.locations.active_flags[idx] == 0 {
                return Err(format!("Corrupt active_locations entry {idx}"));
            }
        }
        Ok(())
    }
}
