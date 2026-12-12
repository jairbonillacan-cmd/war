#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Pure read-only 2-Tier Utility AI actor for Kuro Engine (Dave Mark pattern in Fx64 — `T-21`).
//!
//! Architectural invariants (ADR-008, ADR-013):
//! - `kuro-ai` NEVER receives `&mut WorldState` and emits ONLY validated `SimCommand`s.
//! - Zero hardcoded nation `if/else` personalities: driven strictly by `DataCatalog::ai_context`
//!   (`data/lore/graph/ai_strategic_context.ron`).

mod diplomacy_ai;
mod strategist;
mod tactician;
pub mod utility;

#[cfg(test)]
mod tests_campaign;

use kuro_core::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{NationId, SimCommand};

/// Lightweight smoke entrypoint preserving the Phase 0 ABI contract.
pub fn evaluate_ai_commands(_world: &WorldState) -> Vec<SimCommand> {
    Vec::new()
}

/// Evaluates deterministic 2-tier AI decisions purely from immutable `&WorldState`, `&MapStaticData`,
/// and `&DataCatalog`. Controls nations `1..N`, plus `NationId(0)` when `include_player_observe` is true.
pub fn think_day(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    include_player_observe: bool,
) -> Vec<SimCommand> {
    let human = if include_player_observe {
        None
    } else {
        Some(NationId(0))
    };
    think_day_for_player(world, map, catalog, human)
}

/// Evaluates deterministic 2-tier AI decisions skipping `human_nation` (or controlling all nations
/// when `human_nation` is `None` in Observer Mode).
pub fn think_day_for_player(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    human_nation: Option<NationId>,
) -> Vec<SimCommand> {
    let mut out = Vec::new();
    think_day_into_for_player(world, map, catalog, human_nation, &mut out);
    out
}

/// Reusable-buffer variant of [`think_day_for_player`] eliminating per-day `Vec` allocations.
pub fn think_day_into_for_player(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    human_nation: Option<NationId>,
    out: &mut Vec<SimCommand>,
) {
    out.clear();
    if world.nations.len() < 2 || catalog.scenarios.is_empty() {
        return;
    }
    let is_monthly = world.date.is_first_of_month();
    let has_wars = !world.wars.is_empty();
    if !is_monthly && !has_wars {
        return;
    }

    for n in 0..world.nations.len() {
        let nation = NationId(n as u16);
        if human_nation == Some(nation) {
            continue;
        }
        if is_monthly {
            strategist::evaluate_monthly_strategy(world, map, catalog, nation, out);
        }
        tactician::evaluate_daily_tactics(world, catalog, nation, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_accepts_read_only_world_reference() {
        let map = MapStaticData::synthetic_mexico_placeholder();
        let world = WorldState::new_phase0_demo(&map);
        let cmds: Vec<SimCommand> = evaluate_ai_commands(&world);
        assert!(cmds.is_empty());
    }
}
