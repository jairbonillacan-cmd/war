//! Tests for T-18 3-Resource Economy, 4 Buildings Construction Queue, and 3 One-Click Laws.

use crate::{apply_sim_command, build_nation_country_view, WorldState, LAW_CHANGE_PP_COST};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{BuildingKind, LawCategory, NationId, SimCommand, StateId};

#[test]
fn laws_modify_economy_and_four_buildings_complete_deterministically() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    // West (`NationId(4)`) receives `+15%` construction speed trait (`PRD §4.2`).
    assert_eq!(world.country.construction_speed_bp[4], 11_500);

    // Day 0 paused projection MUST immediately show real non-zero monthly outputs before first tick!
    let day0_view = build_nation_country_view(&world, &map, &catalog, NationId(0));
    assert!(
        day0_view.monthly_money_net > 0
            && day0_view.monthly_material_net > 0
            && day0_view.monthly_manpower_net > 0,
        "Day 0 paused country view must show real monthly projections: {day0_view:?}"
    );

    // 1. Switch Economy Law to War Economy (costs 50 PP, boosts mil_output_bp by +20%!).
    world.nations.political_power[0] = 150;
    let mil_before = world.nations.mil_output_bp[0];
    let law_res = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetLaw {
            nation: NationId(0),
            category: LawCategory::Economy,
            tier: 2,
        },
    );
    assert!(law_res.country_dirty);
    assert!(law_res.production_dirty);
    assert_eq!(world.nations.political_power[0], 150 - LAW_CHANGE_PP_COST);
    assert_eq!(world.nations.mil_output_bp[0], mil_before + 2_000);

    // Switch Taxes to High (tier 2) -> raises tax_rate_bp to 2_200 and marks state modifiers dirty.
    let tax_res = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::SetLaw {
            nation: NationId(0),
            category: LawCategory::Taxes,
            tier: 2,
        },
    );
    assert!(tax_res.country_dirty);
    assert_eq!(world.nations.tax_rate_bp[0], 2_200);
    let post_tax_view = build_nation_country_view(&world, &map, &catalog, NationId(0));
    assert!(
        post_tax_view.monthly_money_net > day0_view.monthly_money_net,
        "raising taxes while paused must immediately update monthly tax projection"
    );

    // 2. Queue all 4 buildings in Nuevo Leon (StateId(0)): CivFactory, MilFactory, Infrastructure, Fortification.
    world.nations.money[0] = 3_000;
    world.nations.material[0] = 1_000;
    let civ_before = world.states.civ_factories[0];
    let mil_fac_before = world.states.mil_factories[0];
    let infra_before = world.states.infra_level[0];
    let cap_idx = world.states.capital[0].0 as usize;
    let fort_before = world.locations.fort_level[cap_idx];

    for b in [
        BuildingKind::CivFactory,
        BuildingKind::MilFactory,
        BuildingKind::Infrastructure,
        BuildingKind::Fortification,
    ] {
        let q = apply_sim_command(
            &mut world,
            &map,
            &catalog,
            SimCommand::QueueBuilding {
                nation: NationId(0),
                state_id: StateId(0),
                building: b,
            },
        );
        assert!(q.country_dirty, "building {b:?} should enqueue cleanly");
    }
    assert_eq!(world.country.queues[0].len(), 4);

    // Advance 220 days -> all 4 buildings finish sequentially in deterministic FIFO order!
    for _ in 0..220 {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    assert!(world.country.queues[0].is_empty());
    assert_eq!(world.states.civ_factories[0], civ_before + 1);
    assert_eq!(world.states.mil_factories[0], mil_fac_before + 1);
    assert_eq!(world.states.infra_level[0], (infra_before + 1).min(5));
    assert_eq!(world.locations.fort_level[cap_idx], fort_before + 1);

    // 3. Country view pins states < 100% control to top cleanly.
    world.states.control_bp[1] = 4_200;
    let view = build_nation_country_view(&world, &map, &catalog, NationId(0));
    assert_eq!(view.states.len(), 2);
    assert_eq!(view.states[0].state_id, StateId(1));
    assert_eq!(view.states[0].control_bp, 4_200);
    assert_eq!(world.verify_invariants(), Ok(()));
}
