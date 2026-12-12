//! Tier 1 — Monthly Strategist (`kuro-ai`, ADR-008):
//! Tech research, 3-axis weapon design, military production, buildings/laws, External Market,
//! and O(N * k) geopolitical diplomacy/war/peace grounded directly in `ai_strategic_context.ron`.

use crate::diplomacy_ai::{bloc_key_for, choose_diplomacy_and_peace};
use crate::utility::{eval_curve, normalize_i64, score_considerations};
use kuro_core::{building_spec, total_mil_factories_for, WorldState, LAW_CHANGE_PP_COST};
use kuro_data::{DataCatalog, DoctrineArchetype, StrategicProfile};
use kuro_map::MapStaticData;
use kuro_types::{
    BrigadeKind, BuildingKind, Fx64, LawCategory, MarketCommodity, NationId, SimCommand, StateId,
};

/// Evaluates monthly strategic commands for one nation purely from `&WorldState` + `DataCatalog`.
pub(crate) fn evaluate_monthly_strategy(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    nation: NationId,
    out: &mut Vec<SimCommand>,
) {
    let Some(first_state) = world
        .states
        .owner
        .iter()
        .position(|&o| o == nation)
        .map(|s| StateId(s as u16))
    else {
        return;
    };

    let profile: Option<&StrategicProfile> =
        bloc_key_for(catalog, nation).and_then(|k| catalog.ai_context.profile_for_bloc(k));
    let arch: DoctrineArchetype = profile
        .map(|p| catalog.ai_context.archetype_for(p.posture))
        .unwrap_or_default();
    let at_war = world.wars.iter().any(|&(a, b)| a == nation || b == nation);

    choose_tech(world, catalog, nation, &arch, out);
    choose_weapons_and_production(world, catalog, nation, &arch, at_war, out);
    choose_law_or_building(world, nation, first_state, &arch, at_war, out);
    choose_diplomacy_and_peace(world, map, catalog, nation, profile, &arch, at_war, out);
}

fn choose_tech(
    world: &WorldState,
    catalog: &DataCatalog,
    nation: NationId,
    arch: &DoctrineArchetype,
    out: &mut Vec<SimCommand>,
) {
    let n = nation.0 as usize;
    if world.tech.active_tech.get(n).copied().flatten().is_some() {
        return;
    }
    let mask = world.tech.completed_mask.get(n).copied().unwrap_or(0);
    let mut best: Option<(u8, Fx64)> = None;
    for node in &catalog.tech_nodes {
        let done = !node.repeatable && ((mask & (1u16 << node.id)) != 0);
        if done {
            continue;
        }
        let prereq_ok = node.prereq.is_none_or(|p| (mask & (1u16 << p)) != 0);
        let tier3_ok = !node.requires_any_tier3
            || catalog
                .tech_nodes
                .iter()
                .any(|t| t.tier == 3 && !t.repeatable && (mask & (1u16 << t.id)) != 0);
        if !prereq_ok || !tier3_ok {
            continue;
        }
        let branch_bias = match node.branch {
            0 => Fx64::from_bp(i64::from(arch.deterrence_weight_bp)),
            1 => Fx64::from_bp(i64::from(arch.expansion_bias_bp).max(4_000)),
            2 => Fx64::from_bp(i64::from(arch.infrastructure_bias_bp)),
            _ => Fx64::from_bp(8_500),
        };
        let speed_fit = normalize_i64(240 - i64::from(node.cost_days), 0, 200);
        let score =
            score_considerations(&[branch_bias, speed_fit], false, arch.hysteresis_bonus_bp);
        if best.is_none_or(|(_, b)| score > b) {
            best = Some((node.id, score));
        }
    }
    if let Some((tech_id, _)) = best {
        out.push(SimCommand::StartResearch { nation, tech_id });
    }
}

fn choose_weapons_and_production(
    world: &WorldState,
    catalog: &DataCatalog,
    nation: NationId,
    arch: &DoctrineArchetype,
    at_war: bool,
    out: &mut Vec<SimCommand>,
) {
    let n = nation.0 as usize;
    let total_mil =
        total_mil_factories_for(&world.states.owner, &world.states.mil_factories, nation);
    if total_mil == 0 {
        return;
    }

    // Upgrade weapon design once per newly unlocked generation according to DoctrineArchetype!
    for fam_idx in 0..3usize {
        let model = &world.weapons.models[n][fam_idx];
        let want_pts = if arch.expansion_bias_bp >= 6_000 {
            (4u8, 1u8, 1u8)
        } else if arch.deterrence_weight_bp >= 8_500 {
            (1u8, 4u8, 1u8)
        } else {
            (2u8, 1u8, 3u8)
        };
        if (model.attack_pts, model.defense_pts, model.mass_prod_pts) != want_pts
            && world.tick_count >= 180
        {
            let family = BrigadeKind::from_u8(fam_idx as u8);
            let name = format!(
                "{} M{}",
                bloc_key_for(catalog, nation).unwrap_or("MX"),
                model.generation
            );
            out.push(SimCommand::DesignWeaponModel {
                nation,
                family,
                name,
                attack_pts: want_pts.0,
                defense_pts: want_pts.1,
                mass_prod_pts: want_pts.2,
            });
            break;
        }
    }

    let used: u16 = world.weapons.lines[n]
        .iter()
        .map(|l| l.assigned_factories)
        .sum();
    if used < total_mil {
        let free = total_mil - used;
        let inf_cur = world.weapons.lines[n][0].assigned_factories;
        let art_cur = world.weapons.lines[n][1].assigned_factories;
        let target_fam = if inf_cur <= art_cur {
            (BrigadeKind::Infantry, inf_cur + free)
        } else {
            (BrigadeKind::Artillery, art_cur + free)
        };
        out.push(SimCommand::SetProductionFactories {
            nation,
            family: target_fam.0,
            factories: target_fam.1,
        });
    }

    // Emergency External Market arms buy during war if Infantry stockpile runs low.
    if at_war && world.weapon_stockpile[n][0][0] < 60 && world.nations.money[n] >= 240 {
        out.push(SimCommand::MarketTrade {
            nation,
            commodity: MarketCommodity::InfantryWeapons,
            is_buy: true,
            batches: 1,
        });
    }
}

fn choose_law_or_building(
    world: &WorldState,
    nation: NationId,
    target_state: StateId,
    arch: &DoctrineArchetype,
    at_war: bool,
    out: &mut Vec<SimCommand>,
) {
    let n = nation.0 as usize;
    if at_war
        && world.country.economy_law[n] < 2
        && world.nations.political_power[n] >= LAW_CHANGE_PP_COST
    {
        out.push(SimCommand::SetLaw {
            nation,
            category: LawCategory::Economy,
            tier: 2,
        });
    }

    if !world.country.queues[n].is_empty() {
        return;
    }
    let money = world.nations.money[n];
    let mat = world.nations.material[n];
    let candidates = [
        (
            BuildingKind::MilFactory,
            eval_curve(
                Fx64::from_bp(if at_war {
                    8_500
                } else {
                    i64::from(arch.expansion_bias_bp).max(4_500)
                }),
                arch.response_curve,
            ),
        ),
        (
            BuildingKind::CivFactory,
            eval_curve(
                Fx64::from_bp(i64::from(arch.trade_priority_bp)),
                arch.response_curve,
            ),
        ),
        (
            BuildingKind::Infrastructure,
            eval_curve(
                Fx64::from_bp(i64::from(arch.infrastructure_bias_bp)),
                arch.response_curve,
            ),
        ),
    ];

    let mut best: Option<(BuildingKind, Fx64)> = None;
    for (b, util) in candidates {
        let (cm, cmat, _) = building_spec(b);
        if money < cm + 150 || mat < cmat + 40 {
            continue;
        }
        if b == BuildingKind::Infrastructure
            && world.states.infra_level[target_state.0 as usize] >= 5
        {
            continue;
        }
        if best.is_none_or(|(_, s)| util > s) {
            best = Some((b, util));
        }
    }
    if let Some((building, _)) = best {
        out.push(SimCommand::QueueBuilding {
            nation,
            state_id: target_state,
            building,
        });
    }
}
