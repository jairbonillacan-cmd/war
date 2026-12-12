//! Thin `SimCommand` builders invoked by `KuroBridge` so `lib.rs` remains compact (`< 450 LOC`).

use crate::bridge_core::BridgeCore;
use godot::prelude::*;
use kuro_types::{
    BrigadeKind, BuildingKind, LawCategory, LocationId, MarketCommodity, NationId, RuntimeMessage,
    SimCommand, StateId,
};

pub(crate) fn design_weapon(
    core: &BridgeCore,
    family: i32,
    name: GString,
    atk: i32,
    def: i32,
    mass: i32,
) -> bool {
    core.enqueue(RuntimeMessage::Sim(SimCommand::DesignWeaponModel {
        nation: core.snapshot().player_nation,
        family: BrigadeKind::from_u8(family.clamp(0, 2) as u8),
        name: name.to_string(),
        attack_pts: atk.clamp(0, 5) as u8,
        defense_pts: def.clamp(0, 5) as u8,
        mass_prod_pts: mass.clamp(0, 5) as u8,
    }))
}

pub(crate) fn set_factories(core: &BridgeCore, family: i32, factories: i32) -> bool {
    core.enqueue(RuntimeMessage::Sim(SimCommand::SetProductionFactories {
        nation: core.snapshot().player_nation,
        family: BrigadeKind::from_u8(family.clamp(0, 2) as u8),
        factories: factories.clamp(0, 500) as u16,
    }))
}

pub(crate) fn start_research(core: &BridgeCore, tech_id: i32) -> bool {
    if tech_id < 0 {
        return false;
    }
    core.enqueue(RuntimeMessage::Sim(SimCommand::StartResearch {
        nation: core.snapshot().player_nation,
        tech_id: tech_id.min(255) as u8,
    }))
}

pub(crate) fn recruit_corps(
    core: &BridgeCore,
    location: i32,
    inf: i32,
    art: i32,
    arm: i32,
) -> bool {
    if location < 0 {
        return false;
    }
    core.enqueue(RuntimeMessage::Sim(SimCommand::RecruitCorps {
        nation: core.snapshot().player_nation,
        location: LocationId(location as u32),
        brigades: [
            inf.clamp(0, 5) as u8,
            art.clamp(0, 5) as u8,
            arm.clamp(0, 5) as u8,
        ],
    }))
}

pub(crate) fn set_law(core: &BridgeCore, category: i32, tier: i32) -> bool {
    core.enqueue(RuntimeMessage::Sim(SimCommand::SetLaw {
        nation: core.snapshot().player_nation,
        category: LawCategory::from_u8(category.clamp(0, 2) as u8),
        tier: tier.clamp(0, 2) as u8,
    }))
}

pub(crate) fn queue_building(core: &BridgeCore, state_id: i32, building: i32) -> bool {
    if state_id < 0 {
        return false;
    }
    core.enqueue(RuntimeMessage::Sim(SimCommand::QueueBuilding {
        nation: core.snapshot().player_nation,
        state_id: StateId(state_id as u16),
        building: BuildingKind::from_u8(building.clamp(0, 3) as u8),
    }))
}

pub(crate) fn improve_relations(core: &BridgeCore, target: i32) -> bool {
    if target < 0 {
        return false;
    }
    core.enqueue(RuntimeMessage::Sim(SimCommand::ImproveRelations {
        nation: core.snapshot().player_nation,
        target: NationId(target as u16),
    }))
}

pub(crate) fn propose_alliance(core: &BridgeCore, target: i32) -> bool {
    if target < 0 {
        return false;
    }
    core.enqueue(RuntimeMessage::Sim(SimCommand::ProposeAlliance {
        nation: core.snapshot().player_nation,
        target: NationId(target as u16),
    }))
}

pub(crate) fn break_alliance(core: &BridgeCore, target: i32) -> bool {
    if target < 0 {
        return false;
    }
    core.enqueue(RuntimeMessage::Sim(SimCommand::BreakAlliance {
        nation: core.snapshot().player_nation,
        target: NationId(target as u16),
    }))
}

pub(crate) fn offer_peace(core: &BridgeCore, defender: i32, annex: PackedInt32Array) -> bool {
    if defender < 0 {
        return false;
    }
    let annex_states = annex
        .as_slice()
        .iter()
        .filter(|&&s| s >= 0)
        .map(|&s| StateId(s as u16))
        .collect();
    core.enqueue(RuntimeMessage::Sim(SimCommand::OfferPeace {
        attacker: core.snapshot().player_nation,
        defender: NationId(defender as u16),
        annex_states,
    }))
}

pub(crate) fn market_trade(
    core: &BridgeCore,
    commodity_key: GString,
    is_buy: bool,
    batches: i32,
) -> bool {
    let Some(commodity) = MarketCommodity::from_key(&commodity_key.to_string()) else {
        return false;
    };
    core.enqueue(RuntimeMessage::Sim(SimCommand::MarketTrade {
        nation: core.snapshot().player_nation,
        commodity,
        is_buy,
        batches: batches.clamp(1, 10) as u8,
    }))
}

pub(crate) fn choose_event_option(core: &BridgeCore, event_idx: i32, option_index: i32) -> bool {
    if event_idx < 0 || option_index < 0 {
        return false;
    }
    core.enqueue(RuntimeMessage::Sim(SimCommand::ChooseEventOption {
        nation: core.snapshot().player_nation,
        event_idx: event_idx.min(i32::from(u16::MAX)) as u16,
        option_index: option_index.min(255) as u8,
    }))
}

pub(crate) fn dismiss_news(core: &BridgeCore) -> bool {
    core.enqueue(RuntimeMessage::Sim(SimCommand::DismissNews {
        nation: core.snapshot().player_nation,
    }))
}
