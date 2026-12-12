//! Extracted Diplomacy & External Market `SimCommand` handlers keeping `commands.rs` compact.

use crate::diplomacy::{break_alliance, execute_market_trade, improve_relations, propose_alliance};
use crate::lut::faction_key;
use crate::peace::execute_peace_treaty;
use crate::{SimCommandOutcome, WorldState};
use kuro_data::DataCatalog;
use kuro_types::{MarketCommodity, NationId, StateId};

pub(crate) fn cmd_improve_relations(
    world: &mut WorldState,
    catalog: &DataCatalog,
    nation: NationId,
    target: NationId,
) -> SimCommandOutcome {
    match improve_relations(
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
    }
}

pub(crate) fn cmd_propose_alliance(
    world: &mut WorldState,
    catalog: &DataCatalog,
    nation: NationId,
    target: NationId,
) -> SimCommandOutcome {
    match propose_alliance(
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
    }
}

pub(crate) fn cmd_break_alliance(
    world: &mut WorldState,
    catalog: &DataCatalog,
    nation: NationId,
    target: NationId,
) -> SimCommandOutcome {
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

pub(crate) fn cmd_offer_peace(
    world: &mut WorldState,
    catalog: &DataCatalog,
    attacker: NationId,
    defender: NationId,
    annex_states: &[StateId],
) -> SimCommandOutcome {
    match execute_peace_treaty(world, attacker, defender, annex_states) {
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
    }
}

pub(crate) fn cmd_market_trade(
    world: &mut WorldState,
    catalog: &DataCatalog,
    nation: NationId,
    commodity: MarketCommodity,
    is_buy: bool,
    batches: u8,
) -> SimCommandOutcome {
    match execute_market_trade(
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
    }
}
