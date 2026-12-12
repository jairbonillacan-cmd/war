//! Post-tick invariant verification for `WorldState` (T-07 Polish Gate, R-16 hardened).

use crate::tables::MAX_BP;
use crate::WorldState;

impl WorldState {
    /// Verifies column alignment, bounds, non-negative resources/population, valid IDs,
    /// impassable exemptions, and bijective duplicate-free sleep-list integrity.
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
            || self.locations.fort_level.len() != n_locs
            || self.locations.infra_level.len() != n_locs
            || self.locations.impassable.len() != n_locs
            || self.locations.active_flags.len() != n_locs
        {
            return Err("LocationHot column length mismatch".to_string());
        }
        if self.states.capital.len() != n_states
            || self.states.population.len() != n_states
            || self.states.control_bp.len() != n_states
            || self.states.civ_factories.len() != n_states
            || self.states.mil_factories.len() != n_states
            || self.states.infra_level.len() != n_states
            || self.states.is_active_control.len() != n_states
        {
            return Err("StateTable column length mismatch".to_string());
        }
        if self.nations.material.len() != n_nations
            || self.nations.manpower.len() != n_nations
            || self.nations.stability_bp.len() != n_nations
            || self.nations.political_power.len() != n_nations
            || self.nations.tax_rate_bp.len() != n_nations
            || self.nations.conscription_bp.len() != n_nations
        {
            return Err("NationTable column length mismatch".to_string());
        }
        if self.nation_mods.dirty.len() != n_nations
            || self.nation_mods.tax_efficiency_bp.len() != n_nations
            || self.nation_mods.industry_efficiency_bp.len() != n_nations
            || self.nation_mods.manpower_recovery_bp.len() != n_nations
        {
            return Err("NationModifiers column length mismatch".to_string());
        }
        if self.state_mods.dirty.len() != n_states
            || self.state_mods.effective_output_bp.len() != n_states
            || self.state_mods.monthly_tax_income.len() != n_states
            || self.state_mods.monthly_material_output.len() != n_states
            || self.state_mods.monthly_manpower_gain.len() != n_states
        {
            return Err("StateModifiers column length mismatch".to_string());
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

        let mut seen_state = vec![false; n_states];
        for &st in &self.states.active_control_states {
            let idx = st.0 as usize;
            if idx >= n_states || !self.states.is_active_control[idx] {
                return Err(format!("Corrupt active_control_states entry {idx}"));
            }
            if seen_state[idx] {
                return Err(format!("Duplicate active_control_states entry {idx}"));
            }
            seen_state[idx] = true;
        }
        for s in 0..n_states {
            if self.states.is_active_control[s] && !seen_state[s] {
                return Err(format!(
                    "State {s} marked active_control but absent from active_control_states"
                ));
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
            if self.locations.impassable[i]
                && (self.locations.supply_bp[i] != 0 || self.locations.active_flags[i] != 0)
            {
                return Err(format!(
                    "Impassable location {i} must have supply=0 and active_flags=0"
                ));
            }
        }

        let mut seen_loc = vec![false; n_locs];
        for &loc in &self.locations.active_locations {
            let idx = loc.0 as usize;
            if idx >= n_locs || self.locations.active_flags[idx] == 0 {
                return Err(format!("Corrupt active_locations entry {idx}"));
            }
            if seen_loc[idx] {
                return Err(format!("Duplicate active_locations entry {idx}"));
            }
            seen_loc[idx] = true;
        }
        for i in 0..n_locs {
            if self.locations.active_flags[i] != 0 && !seen_loc[i] {
                return Err(format!(
                    "Location {i} has active_flags != 0 but absent from active_locations"
                ));
            }
        }
        Ok(())
    }
}
