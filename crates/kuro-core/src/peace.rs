//! Warscore evaluation and Simple Peace Treaty execution (`T-19`).

use crate::combat::is_at_war;
use crate::combat_step::destroy_corps_slot;
use crate::diplomacy::{DiplomacyTable, ANNEXED_CONTROL_BP, CAPITULATION_WARSCORE_BP};
use crate::tables::MAX_BP;
use crate::WorldState;
use kuro_types::{LocationId, NationId, StateId};

/// Computes `(warscore_bp, held_enemy_capitals, total_enemy_capitals)` for `attacker` vs `defender`.
pub fn compute_warscore_bp(
    state_owner: &[NationId],
    state_capital: &[LocationId],
    loc_owner: &[NationId],
    loc_controller: &[NationId],
    loc_impassable: &[bool],
    attacker: NationId,
    defender: NationId,
) -> (u16, u16, u16) {
    let mut total_locs = 0u32;
    let mut occ_locs = 0u32;
    for i in 0..loc_owner.len() {
        if loc_impassable[i] || loc_owner[i] != defender {
            continue;
        }
        total_locs += 1;
        if loc_controller[i] == attacker {
            occ_locs += 1;
        }
    }
    let mut total_caps = 0u16;
    let mut held_caps = 0u16;
    for (s, &owner) in state_owner.iter().enumerate() {
        if owner != defender {
            continue;
        }
        total_caps = total_caps.saturating_add(1);
        let cap_idx = state_capital[s].0 as usize;
        if cap_idx < loc_controller.len() && loc_controller[cap_idx] == attacker {
            held_caps = held_caps.saturating_add(1);
        }
    }
    if total_caps == 0 {
        return (0, 0, 0);
    }
    let loc_score = (occ_locs.saturating_mul(4_000)) / total_locs.max(1);
    let cap_score = (u32::from(held_caps).saturating_mul(6_000)) / u32::from(total_caps);
    let mut total = (loc_score + cap_score).min(u32::from(MAX_BP)) as u16;
    if (u32::from(held_caps).saturating_mul(10_000)) / u32::from(total_caps)
        >= u32::from(CAPITULATION_WARSCORE_BP)
    {
        total = total.max(CAPITULATION_WARSCORE_BP);
    }
    (total, held_caps, total_caps)
}

/// Deterministic Warscore cost to annex one occupied enemy State in a Simple Peace Treaty.
pub fn state_annex_cost_bp(defender_state_count: u16) -> u16 {
    if defender_state_count == 0 {
        return MAX_BP;
    }
    (10_000u32 / u32::from(defender_state_count)).clamp(1_500, 5_000) as u16
}

/// Executes a Simple Peace Treaty (White Peace or Annex Occupied States) between two warring blocs.
pub fn execute_peace_treaty(
    world: &mut WorldState,
    attacker: NationId,
    defender: NationId,
    annex_states: &[StateId],
) -> Result<usize, String> {
    if !is_at_war(&world.wars, attacker, defender) {
        return Err("nations are not at war".to_string());
    }
    let (warscore_bp, _held_caps, total_caps) = compute_warscore_bp(
        &world.states.owner,
        &world.states.capital,
        &world.locations.owner,
        &world.locations.controller,
        &world.locations.impassable,
        attacker,
        defender,
    );
    let can_capitulate = warscore_bp >= CAPITULATION_WARSCORE_BP;
    let unit_cost = state_annex_cost_bp(total_caps);

    let mut unique_annex: Vec<StateId> = Vec::with_capacity(annex_states.len());
    let mut total_cost: u32 = 0;
    for &sid in annex_states {
        if unique_annex.contains(&sid) {
            continue;
        }
        let s = sid.0 as usize;
        if s >= world.states.len() || world.states.owner[s] != defender {
            return Err(format!("state {} is not owned by defender", sid.0));
        }
        let cap_idx = world.states.capital[s].0 as usize;
        if cap_idx >= world.locations.controller.len()
            || world.locations.controller[cap_idx] != attacker
        {
            return Err(format!(
                "state {} capital is not occupied by attacker",
                sid.0
            ));
        }
        unique_annex.push(sid);
        total_cost = total_cost.saturating_add(u32::from(unit_cost));
    }
    if !unique_annex.is_empty() && !can_capitulate && total_cost > u32::from(warscore_bp) {
        return Err(format!(
            "insufficient warscore ({total_cost} bp needed, have {warscore_bp} bp)"
        ));
    }

    for &sid in &unique_annex {
        let s = sid.0 as usize;
        world.states.owner[s] = attacker;
        world.states.control_bp[s] = ANNEXED_CONTROL_BP;
        world.states.wake_control(sid);
        world.state_mods.dirty[s] = true;
        for li in 0..world.locations.len() {
            if world.locations.state_id[li] == sid {
                world.locations.owner[li] = attacker;
                world.locations.controller[li] = attacker;
            }
        }
    }

    for li in 0..world.locations.len() {
        let own = world.locations.owner[li];
        let ctrl = world.locations.controller[li];
        if (own == attacker && ctrl == defender) || (own == defender && ctrl == attacker) {
            world.locations.controller[li] = own;
        }
    }

    let def_idx = defender.0 as usize;
    let cur_def_cap = world.nations.capital_location[def_idx].0 as usize;
    if cur_def_cap >= world.locations.owner.len() || world.locations.owner[cur_def_cap] != defender
    {
        if let Some(new_s) = world.states.owner.iter().position(|&o| o == defender) {
            world.nations.capital_location[def_idx] = world.states.capital[new_s];
        }
    }

    let pair = DiplomacyTable::canonical_pair(attacker, defender);
    world.wars.retain(|&w| w != pair);
    world.combat.battles.retain(|b| {
        !((b.attacker == attacker && b.defender == defender)
            || (b.attacker == defender && b.defender == attacker))
    });
    world.combat.capital_timers.retain(|t| {
        let owner = world
            .states
            .owner
            .get(t.state_id.0 as usize)
            .copied()
            .unwrap_or(NationId(u16::MAX));
        !((t.occupier == attacker && owner == defender)
            || (t.occupier == defender && owner == attacker)
            || unique_annex.contains(&t.state_id))
    });

    let mut slot = 0usize;
    while slot < world.corps.len() {
        let owner = world.corps.owner[slot];
        if owner == attacker || owner == defender {
            world.corps.in_combat[slot] = false;
            world.corps.path[slot].clear();
            world.corps.move_progress_bp[slot] = 0;
            let li = world.corps.location[slot].0 as usize;
            if world.locations.controller[li] != owner {
                let cap = world.nations.capital_location[owner.0 as usize];
                if world.locations.owner[cap.0 as usize] == owner
                    && !world.locations.impassable[cap.0 as usize]
                {
                    world.corps.location[slot] = cap;
                } else {
                    destroy_corps_slot(&mut world.corps, slot);
                    continue;
                }
            }
        }
        slot += 1;
    }

    world.supply_dirty_nations[attacker.0 as usize] = true;
    world.supply_dirty_nations[defender.0 as usize] = true;
    world.mark_all_modifiers_dirty();
    Ok(unique_annex.len())
}
