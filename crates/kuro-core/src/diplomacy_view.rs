//! Read-only Diplomacy & External Market UI view projection (`T-19`).

use crate::combat::is_at_war;
use crate::diplomacy::{market_quote, CAPITULATION_WARSCORE_BP};
use crate::lut::{faction_key, faction_trait_key};
use crate::peace::{compute_warscore_bp, state_annex_cost_bp};
use crate::tables::MAX_BP;
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{
    DiploRelationView, MarketCommodity, MarketPriceView, NationDiplomacyView, NationId,
    PeaceStateOffer, StateId,
};

/// Builds consolidated Tab 3 Diplomacy & External Market snapshot (`FrameSnapshot::player_diplomacy`).
pub fn build_nation_diplomacy_view(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    nation: NationId,
) -> NationDiplomacyView {
    let n = nation.0 as usize;
    let discount_bp = world
        .diplomacy
        .market_discount_bp
        .get(n)
        .copied()
        .unwrap_or(MAX_BP);

    let mut blocs = Vec::with_capacity(world.nations.len().saturating_sub(1));
    for other_idx in 0..world.nations.len() {
        let other = NationId(other_idx as u16);
        if other == nation {
            continue;
        }
        let at_war = is_at_war(&world.wars, nation, other);
        let allied = world.diplomacy.is_allied(nation, other);
        let relations = world.diplomacy.relation(nation, other);

        let (warscore_bp, enemy_capitals_held, enemy_capitals_total, occupied_states) = if at_war {
            let (ws, held, total) = compute_warscore_bp(
                &world.states.owner,
                &world.states.capital,
                &world.locations.owner,
                &world.locations.controller,
                &world.locations.impassable,
                nation,
                other,
            );
            let cost = state_annex_cost_bp(total);
            let mut offers = Vec::new();
            for (s, &owner) in world.states.owner.iter().enumerate() {
                if owner != other {
                    continue;
                }
                let cap_idx = world.states.capital[s].0 as usize;
                if cap_idx < world.locations.controller.len()
                    && world.locations.controller[cap_idx] == nation
                {
                    offers.push(PeaceStateOffer {
                        state_id: StateId(s as u16),
                        state_key: map
                            .state_keys
                            .get(s)
                            .cloned()
                            .unwrap_or_else(|| format!("state_{s}")),
                        warscore_cost_bp: cost,
                    });
                }
            }
            (ws, held, total, offers)
        } else {
            (0, 0, 0, Vec::new())
        };

        blocs.push(DiploRelationView {
            nation_id: other,
            bloc_key: faction_key(catalog, other),
            trait_key: faction_trait_key(catalog, other),
            relations,
            at_war,
            allied,
            warscore_bp,
            enemy_capitals_held,
            enemy_capitals_total,
            can_capitulate: at_war && warscore_bp >= CAPITULATION_WARSCORE_BP,
            occupied_states,
        });
    }

    // Sort strictly per SCREEN_BLUEPRINTS.md §6.3: At War -> Allied -> Relations descending -> NationId.
    blocs.sort_by(|a, b| {
        b.at_war
            .cmp(&a.at_war)
            .then_with(|| b.allied.cmp(&a.allied))
            .then_with(|| b.relations.cmp(&a.relations))
            .then_with(|| a.nation_id.cmp(&b.nation_id))
    });

    let market_prices = MarketCommodity::ALL
        .iter()
        .map(|&commodity| {
            let (unit_amount, buy_cost_money, sell_gain_money) =
                market_quote(commodity, &catalog.external_market, discount_bp);
            MarketPriceView {
                commodity,
                unit_amount,
                buy_cost_money,
                sell_gain_money,
            }
        })
        .collect();

    NationDiplomacyView {
        nation_id: nation,
        market_discount_bp: discount_bp,
        blocs,
        market_prices,
    }
}
