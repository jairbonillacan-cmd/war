//! O(N * k) Geopolitical Diplomacy, Alliance, War Declaration & Simple Peace AI (`kuro-ai`).
//!
//! Strictly read-only over `&WorldState` + `DataCatalog::ai_context` (`ai_strategic_context.ron`)
//! and `DataCatalog::mexico_graph_edges` (`edges_mexico.ron`). Zero hardcoded nation `if/else`.

use crate::utility::{normalize_i64, score_considerations};
use kuro_core::{
    compute_warscore_bp, is_at_war, state_annex_cost_bp, WorldState, ALLIANCE_MIN_RELATIONS,
    ALLIANCE_PP_COST, CAPITULATION_WARSCORE_BP, IMPROVE_RELATIONS_PP_COST,
};
use kuro_data::{DataCatalog, DoctrineArchetype, LoreEdgeKind, StrategicProfile};
use kuro_map::{MapStaticData, BIT_IMPASSABLE};
use kuro_types::{Fx64, LocationId, NationId, SimCommand, StateId};

pub(crate) fn bloc_key_for(catalog: &DataCatalog, nation: NationId) -> Option<&str> {
    catalog
        .scenarios
        .first()?
        .factions
        .iter()
        .find(|f| f.nation_id == nation)
        .map(|f| f.key.as_str())
}

fn nation_for_actor(catalog: &DataCatalog, actor: &str) -> Option<NationId> {
    let key = actor.strip_prefix("bloc:")?;
    catalog
        .scenarios
        .first()?
        .factions
        .iter()
        .find(|f| f.key == key)
        .map(|f| f.nation_id)
}

fn shares_playable_border(
    world: &WorldState,
    map: &MapStaticData,
    a: NationId,
    b: NationId,
) -> bool {
    for loc in 0..world.locations.len() {
        if world.locations.impassable[loc] || world.locations.owner[loc] != a {
            continue;
        }
        for edge_idx in map.graph.neighbor_range(LocationId(loc as u32)) {
            if (map.graph.edge_flags[edge_idx] & BIT_IMPASSABLE) != 0 {
                continue;
            }
            let nb = map.graph.neighbors[edge_idx].0 as usize;
            if nb < world.locations.owner.len()
                && !world.locations.impassable[nb]
                && world.locations.owner[nb] == b
            {
                return true;
            }
        }
    }
    false
}

fn nation_corps_power(world: &WorldState, nation: NationId) -> i64 {
    let mut power = 0i64;
    for slot in 0..world.corps.len() {
        if world.corps.owner[slot] == nation {
            let b = world.corps.brigades[slot];
            let brigs = i64::from(b[0]) + i64::from(b[1]) * 2 + i64::from(b[2]) * 3;
            let str_scale = i64::from(world.corps.strength_bp[slot]).max(1_000);
            power += (brigs * str_scale) / 10_000;
        }
    }
    power
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_diplomacy_and_peace(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    nation: NationId,
    profile: Option<&StrategicProfile>,
    arch: &DoctrineArchetype,
    at_war: bool,
    out: &mut Vec<SimCommand>,
) {
    let n = nation.0 as usize;

    // 1. Evaluate active wars for Simple Peace Treaty (annexation or capitulation).
    if at_war {
        for &(a, b) in &world.wars {
            let enemy = if a == nation {
                b
            } else if b == nation {
                a
            } else {
                continue;
            };
            let (ws, _held, total) = compute_warscore_bp(
                &world.states.owner,
                &world.states.capital,
                &world.locations.owner,
                &world.locations.controller,
                &world.locations.impassable,
                nation,
                enemy,
            );
            let occupied: Vec<StateId> = world
                .states
                .owner
                .iter()
                .enumerate()
                .filter_map(|(s, &o)| {
                    if o != enemy {
                        return None;
                    }
                    let cap = world.states.capital[s].0 as usize;
                    (cap < world.locations.controller.len()
                        && world.locations.controller[cap] == nation)
                        .then_some(StateId(s as u16))
                })
                .collect();
            let unit_cost = state_annex_cost_bp(total);
            if ws >= CAPITULATION_WARSCORE_BP && !occupied.is_empty() {
                out.push(SimCommand::OfferPeace {
                    attacker: nation,
                    defender: enemy,
                    annex_states: occupied,
                });
                return;
            }
            if !occupied.is_empty() && ws >= unit_cost && world.tick_count.is_multiple_of(180) {
                let max_take = ((ws / unit_cost.max(1)) as usize).clamp(1, occupied.len());
                out.push(SimCommand::OfferPeace {
                    attacker: nation,
                    defender: enemy,
                    annex_states: occupied[..max_take].to_vec(),
                });
                return;
            }
        }
        return;
    }

    // 2. Peacetime O(N * k) geopolitical evaluation strictly over `StrategicProfile::relevant_actors`
    //    plus direct `Rivalry` edges in `mexico_graph_edges`.
    let Some(prof) = profile else {
        return;
    };
    let my_power = nation_corps_power(world, nation);
    let pp = world.nations.political_power[n];
    let stability_ok = normalize_i64(i64::from(world.nations.stability_bp[n]), 4_000, 9_000);
    let mut best_war: Option<(NationId, Fx64)> = None;

    let mut score_rival_war = |target: NationId, salience_bp: u16| {
        if target == nation
            || is_at_war(&world.wars, nation, target)
            || world.diplomacy.is_allied(nation, target)
            || world.tick_count < 365
            || !world.states.owner.contains(&target)
            || !shares_playable_border(world, map, nation, target)
        {
            return;
        }
        let rel = world.diplomacy.relation(nation, target);
        if rel >= 40 {
            return;
        }
        let enemy_power = nation_corps_power(world, target).max(1);
        let ratio = normalize_i64(my_power * 100 / enemy_power, 60, 150);
        let friction_bonus = i64::from((-rel).max(0)) * 30;
        let drive_bp =
            (i64::from(arch.expansion_bias_bp) + i64::from(salience_bp)) / 2 + friction_bonus;
        let rival_drive = Fx64::from_bp(drive_bp.clamp(1_000, 10_000));
        let score = score_considerations(
            &[stability_ok, ratio, rival_drive],
            false,
            arch.hysteresis_bonus_bp,
        );
        let thresh = Fx64::from_bp(i64::from(arch.intervention_threshold_bp) / 2);
        if score >= thresh && best_war.is_none_or(|(_, s)| score > s) {
            best_war = Some((target, score));
        }
    };

    for rel_actor in prof
        .relevant_actors
        .iter()
        .take(usize::from(prof.relevant_actor_cap.min(12)))
    {
        let Some(target) = nation_for_actor(catalog, &rel_actor.actor) else {
            continue;
        };
        if target == nation
            || is_at_war(&world.wars, nation, target)
            || !world.states.owner.contains(&target)
        {
            continue;
        }
        let rel = world.diplomacy.relation(nation, target);
        let allied = world.diplomacy.is_allied(nation, target);

        match rel_actor.relation {
            LoreEdgeKind::Rivalry | LoreEdgeKind::TerritorialDispute => {
                score_rival_war(target, rel_actor.salience_bp);
            }
            LoreEdgeKind::TradeDependency
            | LoreEdgeKind::DiplomaticAlignment
            | LoreEdgeKind::InfrastructureLink => {
                if allied {
                    continue;
                }
                let ally_desire = Fx64::from_bp(i64::from(arch.alliance_loyalty_bp));
                if rel >= ALLIANCE_MIN_RELATIONS
                    && pp >= ALLIANCE_PP_COST
                    && ally_desire >= Fx64::from_bp(6_000)
                {
                    out.push(SimCommand::ProposeAlliance { nation, target });
                    return;
                } else if rel < ALLIANCE_MIN_RELATIONS
                    && pp >= IMPROVE_RELATIONS_PP_COST + 20
                    && rel_actor.salience_bp >= 7_800
                {
                    out.push(SimCommand::ImproveRelations { nation, target });
                    return;
                }
            }
            _ => {}
        }
    }

    // Also inspect bilateral Rivalry edges in `data/lore/graph/edges_mexico.ron` (zero temp allocs).
    if let Some(my_key) = bloc_key_for(catalog, nation) {
        for edge in &catalog.mexico_graph_edges {
            if edge.kind != LoreEdgeKind::Rivalry {
                continue;
            }
            let other = if edge.source.strip_prefix("bloc:") == Some(my_key) {
                nation_for_actor(catalog, &edge.target)
            } else if edge.target.strip_prefix("bloc:") == Some(my_key) {
                nation_for_actor(catalog, &edge.source)
            } else {
                None
            };
            if let Some(t) = other {
                score_rival_war(t, edge.weight_bp.max(6_500));
            }
        }
    }

    if let Some((target, _)) = best_war {
        out.push(SimCommand::DeclareWar {
            attacker: nation,
            defender: target,
        });
    }
}
