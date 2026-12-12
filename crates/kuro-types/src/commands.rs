//! Deterministic `SimCommand` vs. local `RuntimeControl` channel protocol (`ADR-009`, `ADR-013`).
//!
//! `kuro-ai` emits ONLY `SimCommand`, making runtime control emission type-impossible.

use crate::{
    BrigadeKind, BuildingKind, CorpsId, FrontlineOrder, LawCategory, LocationId, MarketCommodity,
    NationId, StateId, UiTab,
};
use serde::{Deserialize, Serialize};

/// Deterministic gameplay commands that mutate `WorldState` (shared by humans and `kuro-ai`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SimCommand {
    GiveResources {
        money: i64,
        material: i64,
    },
    FireEvent {
        event_id: String,
    },
    MoveCorps {
        corps_id: CorpsId,
        target: LocationId,
        #[serde(default)]
        append_queue: bool,
    },
    HaltCorps {
        corps_id: CorpsId,
    },
    DeclareWar {
        attacker: NationId,
        defender: NationId,
    },
    SetFortLevel {
        location: LocationId,
        level: u8,
    },
    SetFrontlineOrder {
        corps_id: CorpsId,
        order: FrontlineOrder,
    },
    DesignWeaponModel {
        nation: NationId,
        family: BrigadeKind,
        name: String,
        attack_pts: u8,
        defense_pts: u8,
        mass_prod_pts: u8,
    },
    SetProductionFactories {
        nation: NationId,
        family: BrigadeKind,
        factories: u16,
    },
    StartResearch {
        nation: NationId,
        tech_id: u8,
    },
    RecruitCorps {
        nation: NationId,
        location: LocationId,
        brigades: [u8; 3],
    },
    SetLaw {
        nation: NationId,
        category: LawCategory,
        tier: u8,
    },
    QueueBuilding {
        nation: NationId,
        state_id: StateId,
        building: BuildingKind,
    },
    ImproveRelations {
        nation: NationId,
        target: NationId,
    },
    ProposeAlliance {
        nation: NationId,
        target: NationId,
    },
    BreakAlliance {
        nation: NationId,
        target: NationId,
    },
    OfferPeace {
        attacker: NationId,
        defender: NationId,
        #[serde(default)]
        annex_states: Vec<StateId>,
    },
    MarketTrade {
        nation: NationId,
        commodity: MarketCommodity,
        is_buy: bool,
        batches: u8,
    },
    ChooseEventOption {
        nation: NationId,
        event_idx: u16,
        option_index: u8,
    },
    DismissNews {
        nation: NationId,
    },
}

/// Local client and worker-thread controls that affect `SimSessionState` or runtime execution
/// without mutating deterministic simulation rules.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuntimeControl {
    SetPaused {
        paused: bool,
    },
    TogglePause,
    SetSpeed {
        speed: u8,
    },
    SetMapMode {
        mode: u8,
    },
    SetUiFocus {
        tab: UiTab,
        selected_location: Option<LocationId>,
        selected_state: Option<StateId>,
    },
    SetHoverLocation {
        location: Option<LocationId>,
    },
    SelectCorps {
        corps_ids: Vec<CorpsId>,
    },
    Ping {
        nonce: u64,
    },
    ToggleObserve,
    NewCampaign {
        player_nation: NationId,
        observe_mode: bool,
    },
    SaveGame {
        slot_name: String,
    },
    LoadGame {
        slot_name: String,
    },
    ReloadData,
    DumpChecksum,
    Shutdown,
}

/// Unified message envelope sent over the bounded SPSC channel to `SimWorkerThread`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RuntimeMessage {
    Sim(SimCommand),
    Control(RuntimeControl),
}

impl From<SimCommand> for RuntimeMessage {
    fn from(cmd: SimCommand) -> Self {
        Self::Sim(cmd)
    }
}

impl From<RuntimeControl> for RuntimeMessage {
    fn from(ctrl: RuntimeControl) -> Self {
        Self::Control(ctrl)
    }
}
