//! Deterministic `SimCommand` execution against `WorldState`.

use crate::combat::register_war;
use crate::corps::{halt_corps, order_move_corps};
use crate::country::{queue_building, set_national_law};
use crate::diplomacy::{break_alliance, execute_market_trade, improve_relations, propose_alliance};
use crate::frontline::set_frontline_order;
use crate::lut::faction_key;
use crate::peace::execute_peace_treaty;
use crate::tech::{recruit_corps, start_research};
use crate::weapons::{design_weapon_model, set_production_factories};
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{AlertKind, AlertPriority, LocationId, SimCommand};

/// Side-effect signals emitted by `apply_sim_command` so `kuro-runtime` can bump view versions cleanly.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SimCommandOutcome {
    pub log_message: Option<String>,
    pub lut_dirty: bool,
    pub labels_dirty: bool,
    pub corps_dirty: bool,
    pub battles_dirty: bool,
    pub production_dirty: bool,
    pub tech_dirty: bool,
    pub country_dirty: bool,
    pub diplomacy_dirty: bool,
}

/// Validates and applies a deterministic gameplay `SimCommand` from a human player, AI actor, or debug tool.
pub fn apply_sim_command(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    cmd: SimCommand,
) -> SimCommandOutcome {
    match cmd {
        SimCommand::GiveResources { money, material } => {
            if let Some(m) = world.nations.money.first_mut() {
                *m = m.saturating_add(money);
            }
            if let Some(mat) = world.nations.material.first_mut() {
                *mat = mat.saturating_add(material);
            }
            SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] resources updated: money={} material={}",
                    world.player_money(),
                    world.player_material()
                )),
                ..SimCommandOutcome::default()
            }
        }
        SimCommand::FireEvent { event_id } => SimCommandOutcome {
            log_message: Some(format!(
                "[kuro] event queued: '{event_id}' (full bytecode runtime activates in T-20)"
            )),
            ..SimCommandOutcome::default()
        },
        SimCommand::MoveCorps {
            corps_id,
            target,
            append_queue,
        } => match order_move_corps(
            &mut world.corps,
            &world.locations.impassable,
            map,
            corps_id,
            target,
            append_queue,
        ) {
            Ok(_hops) => SimCommandOutcome {
                corps_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] move order rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::HaltCorps { corps_id } => {
            let changed = halt_corps(&mut world.corps, corps_id);
            SimCommandOutcome {
                corps_dirty: changed,
                ..SimCommandOutcome::default()
            }
        }
        SimCommand::DeclareWar { attacker, defender } => {
            let n = world.nations.len();
            if (attacker.0 as usize) >= n || (defender.0 as usize) >= n || attacker == defender {
                return SimCommandOutcome {
                    log_message: Some(format!(
                        "[kuro] invalid war declaration {} vs {}",
                        attacker.0, defender.0
                    )),
                    ..SimCommandOutcome::default()
                };
            }
            if register_war(&mut world.wars, attacker, defender) {
                world.diplomacy.remove_alliance(attacker, defender);
                world.diplomacy.adjust_relations(attacker, defender, -60);
                let def_cap = world
                    .states
                    .owner
                    .iter()
                    .position(|&o| o == defender)
                    .and_then(|s| world.states.capital.get(s).copied())
                    .unwrap_or(LocationId(0));
                world.combat.push_alert(
                    AlertKind::WarDeclared,
                    AlertPriority::P0Critical,
                    "alert_war_declared",
                    faction_key(catalog, defender),
                    def_cap,
                    0,
                    15,
                );
                if let Some(d) = world.supply_dirty_nations.get_mut(attacker.0 as usize) {
                    *d = true;
                }
                if let Some(d) = world.supply_dirty_nations.get_mut(defender.0 as usize) {
                    *d = true;
                }
                SimCommandOutcome {
                    log_message: Some(format!(
                        "[kuro] war declared: {} vs {}",
                        faction_key(catalog, attacker),
                        faction_key(catalog, defender)
                    )),
                    lut_dirty: true,
                    battles_dirty: true,
                    diplomacy_dirty: true,
                    ..SimCommandOutcome::default()
                }
            } else {
                SimCommandOutcome::default()
            }
        }
        SimCommand::SetFortLevel { location, level } => {
            let idx = location.0 as usize;
            if idx < world.locations.fort_level.len() && !world.locations.impassable[idx] {
                world.locations.fort_level[idx] = level.min(3);
                SimCommandOutcome {
                    log_message: Some(format!(
                        "[kuro] fortification set: loc {} -> lv {}",
                        location.0,
                        level.min(3)
                    )),
                    battles_dirty: true,
                    ..SimCommandOutcome::default()
                }
            } else {
                SimCommandOutcome::default()
            }
        }
        SimCommand::SetFrontlineOrder { corps_id, order } => {
            let changed = set_frontline_order(&mut world.corps, corps_id, order);
            SimCommandOutcome {
                log_message: if changed {
                    Some(format!(
                        "[kuro] corps {} frontline order -> {:?}",
                        corps_id.0, order
                    ))
                } else {
                    None
                },
                corps_dirty: changed,
                ..SimCommandOutcome::default()
            }
        }
        SimCommand::DesignWeaponModel {
            nation,
            family,
            name,
            attack_pts,
            defense_pts,
            mass_prod_pts,
        } => match design_weapon_model(
            &mut world.weapons,
            &mut world.weapon_stockpile,
            &world.nations.base_prod_eff_bp,
            catalog,
            nation,
            family,
            &name,
            attack_pts,
            defense_pts,
            mass_prod_pts,
        ) {
            Ok(clean) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] weapon model saved: {family:?} '{clean}' ({attack_pts}/{defense_pts}/{mass_prod_pts} DP)"
                )),
                production_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] weapon design rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::SetProductionFactories {
            nation,
            family,
            factories,
        } => match set_production_factories(
            &mut world.weapons,
            &world.states.owner,
            &world.states.mil_factories,
            nation,
            family,
            factories,
        ) {
            Ok(applied) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] production assigned: {family:?} -> {applied} mil factories"
                )),
                production_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] factory assignment rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::StartResearch { nation, tech_id } => {
            match start_research(&mut world.tech, catalog, nation, tech_id) {
                Ok(()) => SimCommandOutcome {
                    log_message: Some(format!("[kuro] research started: tech #{tech_id}")),
                    tech_dirty: true,
                    ..SimCommandOutcome::default()
                },
                Err(err) => SimCommandOutcome {
                    log_message: Some(format!("[kuro] research rejected: {err}")),
                    ..SimCommandOutcome::default()
                },
            }
        }
        SimCommand::RecruitCorps {
            nation,
            location,
            brigades,
        } => match recruit_corps(
            &mut world.corps,
            &world.locations.controller,
            &world.locations.impassable,
            &mut world.nations.money,
            &mut world.nations.manpower,
            &mut world.weapon_stockpile,
            nation,
            location,
            brigades,
        ) {
            Ok(cid) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] corps #{} recruited at loc {} ({}/{}/{})",
                    cid.0, location.0, brigades[0], brigades[1], brigades[2]
                )),
                corps_dirty: true,
                production_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] recruit rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::SetLaw {
            nation,
            category,
            tier,
        } => match set_national_law(
            &mut world.country,
            &mut world.nations.political_power,
            &mut world.nations.tax_rate_bp,
            &mut world.nations.conscription_bp,
            &mut world.nations.stability_bp,
            &mut world.nations.mil_output_bp,
            &world.states.owner,
            &mut world.nation_mods,
            &mut world.state_mods,
            nation,
            category,
            tier,
        ) {
            Ok(()) => SimCommandOutcome {
                log_message: Some(format!("[kuro] law enacted: {category:?} -> tier {tier}")),
                country_dirty: true,
                production_dirty: category == kuro_types::LawCategory::Economy,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] law rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::QueueBuilding {
            nation,
            state_id,
            building,
        } => match queue_building(
            &mut world.country,
            &mut world.nations.money,
            &mut world.nations.material,
            &world.states.owner,
            &world.states.capital,
            &world.states.infra_level,
            &world.locations.fort_level,
            nation,
            state_id,
            building,
        ) {
            Ok(()) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] queued {building:?} in state {}",
                    state_id.0
                )),
                country_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] build rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::ImproveRelations { nation, target } => match improve_relations(
            &mut world.diplomacy,
            &world.wars,
            &mut world.nations.political_power,
            nation,
            target,
        ) {
            Ok(rel) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] relations improved with {} -> {rel:+}",
                    faction_key(catalog, target)
                )),
                diplomacy_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] improve relations rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::ProposeAlliance { nation, target } => match propose_alliance(
            &mut world.diplomacy,
            &world.wars,
            &mut world.nations.political_power,
            nation,
            target,
        ) {
            Ok(()) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] military alliance signed with {}",
                    faction_key(catalog, target)
                )),
                diplomacy_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] alliance rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::BreakAlliance { nation, target } => {
            match break_alliance(&mut world.diplomacy, nation, target) {
                Ok(()) => SimCommandOutcome {
                    log_message: Some(format!(
                        "[kuro] alliance dissolved with {}",
                        faction_key(catalog, target)
                    )),
                    diplomacy_dirty: true,
                    ..SimCommandOutcome::default()
                },
                Err(err) => SimCommandOutcome {
                    log_message: Some(format!("[kuro] break alliance rejected: {err}")),
                    ..SimCommandOutcome::default()
                },
            }
        }
        SimCommand::OfferPeace {
            attacker,
            defender,
            annex_states,
        } => match execute_peace_treaty(world, attacker, defender, &annex_states) {
            Ok(annexed) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] peace signed with {} ({annexed} states annexed)",
                    faction_key(catalog, defender)
                )),
                lut_dirty: true,
                labels_dirty: true,
                corps_dirty: true,
                battles_dirty: true,
                country_dirty: true,
                diplomacy_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] peace treaty rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::MarketTrade {
            nation,
            commodity,
            is_buy,
            batches,
        } => match execute_market_trade(
            &world.diplomacy,
            &mut world.nations.money,
            &mut world.nations.material,
            &mut world.weapon_stockpile,
            &catalog.external_market,
            nation,
            commodity,
            is_buy,
            batches,
        ) {
            Ok(money_delta) => SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] market trade {commodity:?} x{batches} (money {money_delta:+})"
                )),
                production_dirty: true,
                diplomacy_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] market trade rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
    }
}
