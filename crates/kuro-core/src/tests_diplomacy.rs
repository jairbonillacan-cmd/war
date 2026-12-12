//! Tests for T-19 On-Map Diplomacy, Simple Peace Treaties, and Off-Map External Market.

use crate::{
    apply_sim_command, build_nation_diplomacy_view, is_at_war, market_quote, WorldState,
    ANNEXED_CONTROL_BP, CAPITULATION_WARSCORE_BP,
};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{MarketCommodity, NationId, SimCommand, StateId};

#[test]
fn diplomacy_seeds_from_lore_edges_allies_trades_market_and_annexes_in_peace_treaty() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    // 1. Lore graph edges seed real starting relations (e.g. Northeast <-> Central Highlands rivalry < 0,
    //    North <-> Northeast rail link > 0) and Northwest receives -15% External Market discount.
    assert!(
        !catalog.mexico_graph_edges.is_empty(),
        "edges_mexico.ron must load"
    );
    assert!(
        world.diplomacy.relation(NationId(0), NationId(1)) < 0,
        "Northeast <-> Central Highlands fiscal rivalry must start negative"
    );
    assert!(
        world.diplomacy.relation(NationId(0), NationId(3)) > 0,
        "North <-> Northeast rail corridor must start positive"
    );
    assert_eq!(world.diplomacy.market_discount_bp[6], 8_500);

    // Verify no infinite-money arbitrage across every commodity & discount (including Northwest -15%).
    for &c in &MarketCommodity::ALL {
        for disc in [8_500u16, 10_000u16] {
            let (_u, buy, sell) = market_quote(c, &catalog.external_market, disc);
            assert!(
                sell < buy,
                "arbitrage detected for {c:?} at disc {disc}: sell {sell} >= buy {buy}"
            );
        }
    }

    // 2. Improve Relations + Military Alliance with North (NationId(3)).
    world.nations.political_power[0] = 100;
    let imp = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::ImproveRelations {
            nation: NationId(0),
            target: NationId(3),
        },
    );
    assert!(imp.diplomacy_dirty);
    assert!(world.diplomacy.relation(NationId(0), NationId(3)) >= 25);

    let ally = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::ProposeAlliance {
            nation: NationId(0),
            target: NationId(3),
        },
    );
    assert!(ally.diplomacy_dirty);
    assert!(world.diplomacy.is_allied(NationId(0), NationId(3)));

    // 3. External Market emergency arms purchase: Northwest pays strictly less than Northeast!
    world.nations.money[0] = 2_000;
    world.nations.money[6] = 2_000;
    let rifles_before = world.weapon_stockpile[0][0][0];
    let buy_ne = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MarketTrade {
            nation: NationId(0),
            commodity: MarketCommodity::InfantryWeapons,
            is_buy: true,
            batches: 5,
        },
    );
    let buy_nw = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::MarketTrade {
            nation: NationId(6),
            commodity: MarketCommodity::InfantryWeapons,
            is_buy: true,
            batches: 5,
        },
    );
    assert!(buy_ne.production_dirty && buy_nw.production_dirty);
    assert_eq!(world.weapon_stockpile[0][0][0], rifles_before + 100);
    assert!(
        world.nations.money[6] > world.nations.money[0],
        "Northwest (-15% trait) must pay less than Northeast on External Market"
    );

    // 4. Declare War on Yucatan (NationId(7)), occupy its state capitals -> >=75% capitulation -> Annex!
    let war_res = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DeclareWar {
            attacker: NationId(0),
            defender: NationId(7),
        },
    );
    assert!(war_res.diplomacy_dirty && is_at_war(&world.wars, NationId(0), NationId(7)));

    let yuc_states: Vec<StateId> = world
        .states
        .owner
        .iter()
        .enumerate()
        .filter_map(|(s, &o)| (o == NationId(7)).then_some(StateId(s as u16)))
        .collect();
    assert!(!yuc_states.is_empty());
    for &sid in &yuc_states {
        let cap = world.states.capital[sid.0 as usize];
        world.locations.controller[cap.0 as usize] = NationId(0);
    }

    let view_war = build_nation_diplomacy_view(&world, &map, &catalog, NationId(0));
    let Some(yuc_row) = view_war.blocs.iter().find(|b| b.nation_id == NationId(7)) else {
        panic!("yucatan must appear in diplomacy view");
    };
    assert!(yuc_row.at_war);
    assert!(yuc_row.warscore_bp >= CAPITULATION_WARSCORE_BP);
    assert!(yuc_row.can_capitulate);
    assert_eq!(yuc_row.occupied_states.len(), yuc_states.len());

    // Annex first occupied state via Simple Peace Treaty!
    let annexed_state = yuc_states[0];
    let peace = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::OfferPeace {
            attacker: NationId(0),
            defender: NationId(7),
            annex_states: vec![annexed_state],
        },
    );
    assert!(peace.diplomacy_dirty && peace.lut_dirty && peace.labels_dirty && peace.country_dirty);
    assert!(!is_at_war(&world.wars, NationId(0), NationId(7)));
    assert_eq!(world.states.owner[annexed_state.0 as usize], NationId(0));
    assert_eq!(
        world.states.control_bp[annexed_state.0 as usize],
        ANNEXED_CONTROL_BP
    );
    assert_eq!(world.verify_invariants(), Ok(()));
}
