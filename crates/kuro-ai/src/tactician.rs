//! Tier 2 — Daily Tactician (`kuro-ai`, ADR-008):
//! Zero-strobing Corps recruitment and Frontline posture management with Dave Mark `+12%` Momentum.

use crate::utility::{normalize_i64, score_considerations, DEFAULT_HYSTERESIS_BP};
use kuro_core::WorldState;
use kuro_data::DataCatalog;
use kuro_types::{FrontlineOrder, Fx64, NationId, SimCommand};

/// Evaluates daily tactical orders for one nation from immutable `&WorldState` (zero strobing).
pub(crate) fn evaluate_daily_tactics(
    world: &WorldState,
    catalog: &DataCatalog,
    nation: NationId,
    out: &mut Vec<SimCommand>,
) {
    let n = nation.0 as usize;
    let states_owned = world.states.owner.iter().filter(|&&o| o == nation).count();
    if states_owned == 0 {
        return;
    }

    let hysteresis_bp = catalog
        .scenarios
        .first()
        .and_then(|sc| sc.factions.iter().find(|f| f.nation_id == nation))
        .and_then(|f| catalog.ai_context.profile_for_bloc(&f.key))
        .map(|p| {
            catalog
                .ai_context
                .archetype_for(p.posture)
                .hysteresis_bonus_bp
        })
        .unwrap_or(DEFAULT_HYSTERESIS_BP);

    let at_war = world.wars.iter().any(|&(a, b)| a == nation || b == nation);
    let my_corps_count = world.corps.owner.iter().filter(|&&o| o == nation).count();

    // 1. Recruit an operational Corps at national capital when below target cap and solvent.
    let target_cap = (states_owned + 1).clamp(2, 6);
    let cap_loc = world.nations.capital_location[n];
    let cap_idx = cap_loc.0 as usize;
    if my_corps_count < target_cap
        && world.nations.money[n] >= 350
        && world.nations.manpower[n] >= 12_000
        && cap_idx < world.locations.controller.len()
        && world.locations.controller[cap_idx] == nation
        && !world.locations.impassable[cap_idx]
        && world.date.is_first_of_month()
    {
        out.push(SimCommand::RecruitCorps {
            nation,
            location: cap_loc,
            brigades: [3, 1, 0],
        });
    }

    // 2. Zero-strobing Frontline Posture via Dave Mark Momentum (+12% hysteresis on active order).
    for slot in 0..world.corps.len() {
        if world.corps.owner[slot] != nation {
            continue;
        }
        let cid = world.corps.id[slot];
        let cur_order = world.corps.frontline_order[slot];

        if !at_war {
            if cur_order != FrontlineOrder::Manual {
                out.push(SimCommand::SetFrontlineOrder {
                    corps_id: cid,
                    order: FrontlineOrder::Manual,
                });
            }
            continue;
        }

        let org = normalize_i64(i64::from(world.corps.org_bp[slot]), 2_000, 9_500);
        let str_ok = normalize_i64(i64::from(world.corps.strength_bp[slot]), 3_500, 9_500);
        let loc_i = world.corps.location[slot].0 as usize;
        let sup = normalize_i64(
            i64::from(
                world
                    .locations
                    .supply_bp
                    .get(loc_i)
                    .copied()
                    .unwrap_or(5_000),
            ),
            2_000,
            9_000,
        );

        let attack_score = score_considerations(
            &[org, str_ok, sup],
            cur_order == FrontlineOrder::Attack,
            hysteresis_bp,
        );
        let defend_score = score_considerations(
            &[Fx64::from_bp(6_200)],
            cur_order == FrontlineOrder::Defend,
            hysteresis_bp,
        );

        let desired = if attack_score > defend_score {
            FrontlineOrder::Attack
        } else {
            FrontlineOrder::Defend
        };
        if desired != cur_order {
            out.push(SimCommand::SetFrontlineOrder {
                corps_id: cid,
                order: desired,
            });
        }
    }
}
