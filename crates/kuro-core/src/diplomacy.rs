//! On-Map Diplomacy, Simple Peace Treaties, and Off-Map External Market (`T-19`, ADR-007).
//!
//! Architecture invariants (ADR-002, ADR-013):
//! - Zero floats, zero `HashMap`, deterministic canonical `(min, max)` alliance pairs.
//! - Initial bloc relations and External Market spreads seed directly from `data/lore/graph/`.

use crate::combat::is_at_war;
use crate::tables::MAX_BP;
use kuro_data::{DataCatalog, ExternalMarketConfig};
use kuro_types::{MarketCommodity, NationId};
use serde::{Deserialize, Serialize};

pub const IMPROVE_RELATIONS_PP_COST: i32 = 15;
pub const ALLIANCE_PP_COST: i32 = 25;
pub const ALLIANCE_MIN_RELATIONS: i16 = 25;
pub const CAPITULATION_WARSCORE_BP: u16 = 7_500;
pub const ANNEXED_CONTROL_BP: u16 = 4_500;

/// Persistent bilateral diplomatic relations, military alliances, and market tariff discounts (`T-19`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DiplomacyTable {
    /// Symmetric `n x n` bilateral relations in `[-100, +100]`, with `0` on the diagonal.
    pub relations: Vec<Vec<i16>>,
    /// Canonical sorted unique mutual Military Alliance pairs `(min_id, max_id)`.
    pub alliances: Vec<(NationId, NationId)>,
    /// External Market buy multiplier in bp (`8_500` for Northwest `-15%`, `10_000` default).
    pub market_discount_bp: Vec<u16>,
}

impl DiplomacyTable {
    pub fn new_for_nations(nation_count: usize) -> Self {
        Self {
            relations: vec![vec![0; nation_count]; nation_count],
            alliances: Vec::new(),
            market_discount_bp: vec![MAX_BP; nation_count],
        }
    }

    pub fn canonical_pair(a: NationId, b: NationId) -> (NationId, NationId) {
        if a <= b {
            (a, b)
        } else {
            (b, a)
        }
    }

    pub fn relation(&self, a: NationId, b: NationId) -> i16 {
        self.relations
            .get(a.0 as usize)
            .and_then(|row| row.get(b.0 as usize))
            .copied()
            .unwrap_or(0)
    }

    pub fn adjust_relations(&mut self, a: NationId, b: NationId, delta: i16) {
        let ai = a.0 as usize;
        let bi = b.0 as usize;
        if ai == bi || ai >= self.relations.len() || bi >= self.relations.len() {
            return;
        }
        let next = self.relations[ai][bi]
            .saturating_add(delta)
            .clamp(-100, 100);
        self.relations[ai][bi] = next;
        self.relations[bi][ai] = next;
    }

    pub fn is_allied(&self, a: NationId, b: NationId) -> bool {
        if a == b {
            return false;
        }
        let pair = Self::canonical_pair(a, b);
        self.alliances.binary_search(&pair).is_ok()
    }

    pub fn add_alliance(&mut self, a: NationId, b: NationId) -> bool {
        if a == b {
            return false;
        }
        let pair = Self::canonical_pair(a, b);
        match self.alliances.binary_search(&pair) {
            Ok(_) => false,
            Err(pos) => {
                self.alliances.insert(pos, pair);
                true
            }
        }
    }

    pub fn remove_alliance(&mut self, a: NationId, b: NationId) -> bool {
        let pair = Self::canonical_pair(a, b);
        if let Ok(pos) = self.alliances.binary_search(&pair) {
            self.alliances.remove(pos);
            true
        } else {
            false
        }
    }

    /// Seeds symmetric bilateral starting relations directly from `data/lore/graph/edges_mexico.ron`.
    pub fn seed_from_lore_edges(&mut self, catalog: &DataCatalog) {
        let Some(scenario) = catalog.scenarios.first() else {
            return;
        };
        let lookup_bloc = |node_id: &str| -> Option<NationId> {
            let key = node_id.strip_prefix("bloc:")?;
            scenario
                .factions
                .iter()
                .find(|f| f.key == key)
                .map(|f| f.nation_id)
        };
        for edge in &catalog.mexico_graph_edges {
            let (Some(src), Some(dst)) = (lookup_bloc(&edge.source), lookup_bloc(&edge.target))
            else {
                continue;
            };
            if src == dst {
                continue;
            }
            let delta = edge.kind.initial_relation_delta(edge.weight_bp);
            if delta != 0 {
                self.adjust_relations(src, dst, delta);
            }
        }
    }
}

/// Deterministic External Market `(unit_amount, buy_cost_money, sell_gain_money)` per `×1` batch.
/// Strictly guarantees `sell_gain_money < buy_cost_money` so infinite-money arbitrage is impossible.
pub fn market_quote(
    commodity: MarketCommodity,
    cfg: &ExternalMarketConfig,
    discount_bp: u16,
) -> (i64, i64, i64) {
    let (units, base_mid, spread_bp) = match commodity {
        MarketCommodity::InfantryWeapons => (20i64, 80i64, i64::from(cfg.arms_price_spread_bp)),
        MarketCommodity::ArtilleryWeapons => (10i64, 130i64, i64::from(cfg.arms_price_spread_bp)),
        MarketCommodity::ArmorWeapons => (8i64, 180i64, i64::from(cfg.arms_price_spread_bp)),
        MarketCommodity::IndustrialMaterial => {
            (25i64, 100i64, i64::from(cfg.material_price_spread_bp))
        }
    };
    let clamped_spread = spread_bp.clamp(200, 4_000);
    let raw_buy = (base_mid * (10_000 + clamped_spread) + 5_000) / 10_000;
    let eff_discount = i64::from(discount_bp.clamp(7_000, 12_000));
    let buy_cost = ((raw_buy * eff_discount) / 10_000).max(10);
    let raw_sell = (base_mid * (10_000 - clamped_spread)) / 10_000;
    let sell_gain = raw_sell.min(buy_cost.saturating_sub(5)).max(1);
    (units, buy_cost, sell_gain)
}

/// Executes `SimCommand::ImproveRelations` (`15 PP` -> `+20` relations; forbidden at war).
pub fn improve_relations(
    diplomacy: &mut DiplomacyTable,
    wars: &[(NationId, NationId)],
    nation_pp: &mut [i32],
    nation: NationId,
    target: NationId,
) -> Result<i16, String> {
    let n = nation.0 as usize;
    let t = target.0 as usize;
    if n >= nation_pp.len() || t >= nation_pp.len() || nation == target {
        return Err("invalid diplomatic target".to_string());
    }
    if is_at_war(wars, nation, target) {
        return Err("cannot improve relations while at war".to_string());
    }
    if nation_pp[n] < IMPROVE_RELATIONS_PP_COST {
        return Err("insufficient political power (15 PP required)".to_string());
    }
    nation_pp[n] = nation_pp[n].saturating_sub(IMPROVE_RELATIONS_PP_COST);
    diplomacy.adjust_relations(nation, target, 20);
    Ok(diplomacy.relation(nation, target))
}

/// Executes `SimCommand::ProposeAlliance` (`25 PP`, `!at_war`, `relations >= 25`).
pub fn propose_alliance(
    diplomacy: &mut DiplomacyTable,
    wars: &[(NationId, NationId)],
    nation_pp: &mut [i32],
    nation: NationId,
    target: NationId,
) -> Result<(), String> {
    let n = nation.0 as usize;
    let t = target.0 as usize;
    if n >= nation_pp.len() || t >= nation_pp.len() || nation == target {
        return Err("invalid alliance target".to_string());
    }
    if is_at_war(wars, nation, target) {
        return Err("cannot ally while at war".to_string());
    }
    if diplomacy.is_allied(nation, target) {
        return Err("already allied".to_string());
    }
    if diplomacy.relation(nation, target) < ALLIANCE_MIN_RELATIONS {
        return Err("relations must be at least +25 to form alliance".to_string());
    }
    if nation_pp[n] < ALLIANCE_PP_COST {
        return Err("insufficient political power (25 PP required)".to_string());
    }
    nation_pp[n] = nation_pp[n].saturating_sub(ALLIANCE_PP_COST);
    diplomacy.add_alliance(nation, target);
    diplomacy.adjust_relations(nation, target, 15);
    Ok(())
}

/// Executes `SimCommand::BreakAlliance`.
pub fn break_alliance(
    diplomacy: &mut DiplomacyTable,
    nation: NationId,
    target: NationId,
) -> Result<(), String> {
    if !diplomacy.remove_alliance(nation, target) {
        return Err("no active alliance to break".to_string());
    }
    diplomacy.adjust_relations(nation, target, -20);
    Ok(())
}

/// Executes an instant Off-Map External Market buy or sell trade (`ADR-007`).
#[allow(clippy::too_many_arguments)]
pub fn execute_market_trade(
    diplomacy: &DiplomacyTable,
    nation_money: &mut [i64],
    nation_material: &mut [i64],
    weapon_stockpile: &mut [[[i32; 3]; 3]],
    market_cfg: &ExternalMarketConfig,
    nation: NationId,
    commodity: MarketCommodity,
    is_buy: bool,
    batches: u8,
) -> Result<i64, String> {
    let n = nation.0 as usize;
    if n >= nation_money.len() {
        return Err("invalid nation".to_string());
    }
    let count = i64::from(match batches {
        1 => 1u8,
        5 => 5u8,
        10 => 10u8,
        _ => return Err("batch size must be 1, 5, or 10".to_string()),
    });
    let discount = diplomacy
        .market_discount_bp
        .get(n)
        .copied()
        .unwrap_or(MAX_BP);
    let (units_per_batch, buy_price, sell_price) = market_quote(commodity, market_cfg, discount);
    let total_units = units_per_batch.saturating_mul(count);

    if is_buy {
        let total_cost = buy_price.saturating_mul(count);
        if nation_money[n] < total_cost {
            return Err(format!(
                "insufficient money ({total_cost} required, have {})",
                nation_money[n]
            ));
        }
        nation_money[n] = nation_money[n].saturating_sub(total_cost);
        match commodity {
            MarketCommodity::InfantryWeapons => {
                weapon_stockpile[n][0][0] =
                    weapon_stockpile[n][0][0].saturating_add(total_units as i32);
            }
            MarketCommodity::ArtilleryWeapons => {
                weapon_stockpile[n][1][0] =
                    weapon_stockpile[n][1][0].saturating_add(total_units as i32);
            }
            MarketCommodity::ArmorWeapons => {
                weapon_stockpile[n][2][0] =
                    weapon_stockpile[n][2][0].saturating_add(total_units as i32);
            }
            MarketCommodity::IndustrialMaterial => {
                nation_material[n] = nation_material[n].saturating_add(total_units);
            }
        }
        Ok(-total_cost)
    } else {
        let total_gain = sell_price.saturating_mul(count);
        match commodity {
            MarketCommodity::InfantryWeapons
            | MarketCommodity::ArtilleryWeapons
            | MarketCommodity::ArmorWeapons => {
                let fam = commodity as usize;
                let need = total_units as i32;
                let avail = weapon_stockpile[n][fam][0]
                    .saturating_add(weapon_stockpile[n][fam][1])
                    .saturating_add(weapon_stockpile[n][fam][2]);
                if avail < need {
                    return Err(format!(
                        "insufficient stockpile ({need} needed, have {avail})"
                    ));
                }
                let mut rem = need;
                for tier in [2usize, 1, 0] {
                    let take = weapon_stockpile[n][fam][tier].min(rem);
                    weapon_stockpile[n][fam][tier] -= take;
                    rem -= take;
                }
            }
            MarketCommodity::IndustrialMaterial => {
                if nation_material[n] < total_units {
                    return Err(format!(
                        "insufficient industrial material ({total_units} needed, have {})",
                        nation_material[n]
                    ));
                }
                nation_material[n] = nation_material[n].saturating_sub(total_units);
            }
        }
        nation_money[n] = nation_money[n].saturating_add(total_gain);
        Ok(total_gain)
    }
}
