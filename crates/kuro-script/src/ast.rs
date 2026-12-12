//! Declarative `.ron` AST matching `docs/history/SCHEMA_SPEC.md` (`data/lore/events/` & `data/lore/news/`).
#![allow(dead_code)]

use kuro_types::EventCategory;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct EventsShardFile {
    pub events: Vec<EventDef>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct EventDef {
    pub id: String,
    pub title_key: String,
    pub desc_key: String,
    pub era_key: String,
    pub category: EventCategory,
    pub reference_year: i32,
    #[serde(default)]
    pub actor_tags: Vec<String>,
    pub cooldown_days: u32,
    pub weight: u32,
    #[serde(default)]
    pub is_chain_followup: bool,
    #[serde(default)]
    pub news_dispatch_id: Option<String>,
    pub trigger: RawTrigger,
    pub options: Vec<EventOption>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct EventOption {
    pub id: String,
    pub label_key: String,
    pub ai_weight_bp: u16,
    #[serde(default)]
    pub effects: Vec<RawEffect>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) enum RawTrigger {
    AllOf(Vec<RawTrigger>),
    AnyOf(Vec<RawTrigger>),
    Not(Box<RawTrigger>),
    Always,
    HasFlag(String),
    HasGlobalFlag(String),
    HasCapability(String),
    IsActor(String),
    EraAtLeast(String),
    EraIs(String),
    DateAtLeast(String),
    ControlsState(String),
    TreasuryAtLeast(i64),
    StabilityBelow(u16),
    StabilityBelowBp(u16),
    StabilityAtLeast(u16),
    StabilityAtLeastBp(u16),
    AtWar,
    AtWarWith(String),
    WorldTensionAtLeast(i32),
    WorldTensionAtLeastBp(i32),
    ChokepointDisrupted(String),
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) enum RawEffect {
    AddMoney(i64),
    AddMaterial(i64),
    AddManpower(i64),
    AddPoliticalPower(i32),
    AddStability(i32),
    AddStabilityBp(i32),
    SetFlag(String),
    ClearFlag(String),
    SetGlobalFlag(String),
    ClearGlobalFlag(String),
    AddStateInfra(String, i32),
    ScheduleEvent {
        id: String,
        delay_days: u32,
    },
    AddGlobalModifier {
        stat: String,
        value_bp: i32,
        duration_days: u32,
    },
    AddTension(i32),
    AddWorldTensionBp(i32),
    AddSituationProgress {
        id: String,
        delta_bp: i32,
    },
    DisruptChokepoint {
        id: String,
        severity_bp: u16,
        duration_days: u32,
    },
    ShiftEdge {
        source: String,
        target: String,
        relation: String,
        delta_bp: i32,
    },
    UnlockCapability(String),
    StartSituation(String),
    EndSituation(String),
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct NewsShardFile {
    pub dispatches: Vec<NewsDispatchDef>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Deserialize)]
pub(crate) enum RawNewsSeverity {
    Flash,
    Urgent,
    Major,
    Bulletin,
    Routine,
    Feature,
}

impl RawNewsSeverity {
    pub(crate) const fn as_u8(self) -> u8 {
        match self {
            Self::Flash => 0,
            Self::Urgent => 1,
            Self::Major => 2,
            Self::Bulletin => 3,
            Self::Routine => 4,
            Self::Feature => 5,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct NewsDispatchDef {
    pub id: String,
    pub severity: RawNewsSeverity,
    pub era_key: String,
    pub reference_year: i32,
    pub headline_key: String,
    pub body_key: String,
    pub flavor_response_key: String,
    pub origin_actor: String,
}
