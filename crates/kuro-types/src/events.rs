//! Bytecode event, option effect chip, and 3-tier news ABI types (`T-20`, ADR-006).

use crate::LocationId;
use serde::{Deserialize, Serialize};

/// Canonical event category matching `docs/history/SCHEMA_SPEC.md` and `NEWS_AND_EVENTS_SYSTEM.md`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum EventCategory {
    #[default]
    Political = 0,
    Military = 1,
    Economic = 2,
    Infrastructure = 3,
    Disaster = 4,
    Diplomatic = 5,
    Technology = 6,
    Social = 7,
}

impl EventCategory {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn l10n_key(self) -> &'static str {
        match self {
            Self::Political => "evt_cat_political",
            Self::Military => "evt_cat_military",
            Self::Economic => "evt_cat_economic",
            Self::Infrastructure => "evt_cat_infrastructure",
            Self::Disaster => "evt_cat_disaster",
            Self::Diplomatic => "evt_cat_diplomatic",
            Self::Technology => "evt_cat_technology",
            Self::Social => "evt_cat_social",
        }
    }
}

/// Visual chip polarity (`NEWS_AND_EVENTS_SYSTEM.md §3.3`).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum EffectChipKind {
    #[default]
    Positive = 0,
    Negative = 1,
    Neutral = 2,
}

/// Player-visible effect summary chip rendered on every Event Option button BEFORE clicking.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct EffectChipView {
    pub kind: EffectChipKind,
    /// Localization format key (e.g. `chip_money`, `chip_stability`, `chip_chain_delay`).
    pub fmt_key: String,
    pub value: i64,
    pub state_key: String,
}

/// Player-facing option inside a Tier 2 Decision Event modal.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct EventOptionView {
    pub index: u8,
    pub id: String,
    pub label_key: String,
    pub chips: Vec<EffectChipView>,
}

/// Tier 2 Presidential Decision Event payload (`NEWS_AND_EVENTS_SYSTEM.md §3`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PendingEventView {
    pub event_idx: u16,
    pub event_id: String,
    pub title_key: String,
    pub desc_key: String,
    pub category: EventCategory,
    pub era_id: u8,
    pub chain_step: u8,
    pub chain_total: u8,
    pub queue_remaining: u16,
    pub focus_state_key: String,
    pub options: Vec<EventOptionView>,
}

/// Tier 1 Breaking News Dispatch payload (*The Horizon Dispatch / El Horizonte*, §2).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct NewsDispatchView {
    pub dispatch_idx: u16,
    pub dispatch_id: String,
    pub era_id: u8,
    pub severity: u8,
    pub date_text: String,
    pub headline_key: String,
    pub body_key: String,
    pub flavor_key: String,
    pub origin_actor: String,
    pub focus_location: Option<LocationId>,
    pub queue_remaining: u16,
}

/// Tier 3 Live News Ticker row (`NEWS_AND_EVENTS_SYSTEM.md §4`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TickerEntryView {
    pub seq: u32,
    pub era_id: u8,
    pub date_text: String,
    pub headline_key: String,
    pub focus_location: Option<LocationId>,
}

/// Consolidated 3-Tier Narrative UI snapshot (`FrameSnapshot::player_events`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct NationEventsView {
    pub pending_event: Option<PendingEventView>,
    pub pending_news: Option<NewsDispatchView>,
    pub ticker: Vec<TickerEntryView>,
    pub fired_total: u32,
}
