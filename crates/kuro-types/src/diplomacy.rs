//! Diplomacy, Simple Peace Treaties, and Off-Map External Market ABI types (`T-19`, ADR-007).

use crate::{NationId, StateId};
use serde::{Deserialize, Serialize};

/// Tradeable commodities on the Off-Map External Market (`ADR-007`, `SCREEN_BLUEPRINTS.md §6.3`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum MarketCommodity {
    InfantryWeapons = 0,
    ArtilleryWeapons = 1,
    ArmorWeapons = 2,
    IndustrialMaterial = 3,
}

impl MarketCommodity {
    pub const ALL: [Self; 4] = [
        Self::InfantryWeapons,
        Self::ArtilleryWeapons,
        Self::ArmorWeapons,
        Self::IndustrialMaterial,
    ];

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::InfantryWeapons => "infantry_weapons",
            Self::ArtilleryWeapons => "artillery_weapons",
            Self::ArmorWeapons => "armor_weapons",
            Self::IndustrialMaterial => "industrial_material",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "infantry_weapons" => Some(Self::InfantryWeapons),
            "artillery_weapons" => Some(Self::ArtilleryWeapons),
            "armor_weapons" => Some(Self::ArmorWeapons),
            "industrial_material" => Some(Self::IndustrialMaterial),
            _ => None,
        }
    }
}

/// Occupied enemy State eligible for annexation inside a Simple Peace Treaty.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PeaceStateOffer {
    pub state_id: StateId,
    pub state_key: String,
    pub warscore_cost_bp: u16,
}

/// Diplomatic relation row for one foreign Regional Bloc (`SCREEN_BLUEPRINTS.md §6.3`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DiploRelationView {
    pub nation_id: NationId,
    pub bloc_key: String,
    pub trait_key: String,
    pub relations: i16,
    pub at_war: bool,
    pub allied: bool,
    /// Player's warscore against this bloc (`0..=10_000` bp; `>= 7_500` allows capitulation).
    pub warscore_bp: u16,
    pub enemy_capitals_held: u16,
    pub enemy_capitals_total: u16,
    pub can_capitulate: bool,
    pub occupied_states: Vec<PeaceStateOffer>,
}

/// Live External Market buy/sell quote for one commodity batch (`×1`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MarketPriceView {
    pub commodity: MarketCommodity,
    pub unit_amount: i64,
    pub buy_cost_money: i64,
    pub sell_gain_money: i64,
}

/// Consolidated Tab 3 Diplomacy & External Market snapshot (`FrameSnapshot::player_diplomacy`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct NationDiplomacyView {
    pub nation_id: NationId,
    /// Buy price multiplier in bp (`8_500` for Northwest `-15%`, `10_000` default).
    pub market_discount_bp: u16,
    pub blocs: Vec<DiploRelationView>,
    pub market_prices: Vec<MarketPriceView>,
}
