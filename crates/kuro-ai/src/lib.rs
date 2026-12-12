#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Pure read-only Utility AI actor for Kuro Engine (Dave Mark pattern in Fx64 — Phase 4: `T-21`).
//!
//! Architectural invariant (ADR-008, ADR-013):
//! `kuro-ai` NEVER receives `&mut WorldState` and can ONLY emit `SimCommand`s,
//! making it type-impossible for AI actors to emit runtime controls like `Shutdown` or `SetSpeed`.

use kuro_core::WorldState;
use kuro_types::SimCommand;

/// Evaluates AI actions from immutable world state and returns deterministic gameplay commands.
pub fn evaluate_ai_commands(_world: &WorldState) -> Vec<SimCommand> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use kuro_core::WorldState;

    #[test]
    fn ai_accepts_read_only_world_reference() {
        let map = kuro_map_placeholder();
        let world = WorldState::new_phase0_demo(&map);
        let cmds: Vec<SimCommand> = evaluate_ai_commands(&world);
        assert!(cmds.is_empty());
    }

    fn kuro_map_placeholder() -> kuro_map::MapStaticData {
        kuro_map::MapStaticData::synthetic_mexico_placeholder()
    }
}
