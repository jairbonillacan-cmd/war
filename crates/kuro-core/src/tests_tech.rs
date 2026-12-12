//! Tests for T-17 10-Node Tech Tree (incl. Repeatable 2100+ Horizon Frontier) & Corps Recruitment.

use crate::{apply_sim_command, build_nation_tech_view, WorldState};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, NationId, SimCommand, TechNodeState};

#[test]
fn tech_tree_unlocks_weapon_generations_and_repeatable_2100_frontier_and_recruits_corps() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    assert_eq!(catalog.tech_nodes.len(), 10);
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    // Central Highlands (`NationId(1)`) receives `+20%` research speed trait (`PRD §4.2`).
    assert_eq!(world.tech.research_speed_bp[1], 12_000);

    // Horizon Frontier (id=9) is locked until at least one Tier-3 node is completed!
    let locked_frontier = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::StartResearch {
            nation: NationId(0),
            tech_id: 9,
        },
    );
    assert!(!locked_frontier.tech_dirty);

    // Complete Infantry branch 0 -> 1 -> 2, verifying weapon generation increments at each tier!
    for (tid, exp_gen) in [(0u8, 1u8), (1, 2), (2, 3)] {
        let start = apply_sim_command(
            &mut world,
            &map,
            &catalog,
            SimCommand::StartResearch {
                nation: NationId(0),
                tech_id: tid,
            },
        );
        assert!(start.tech_dirty);
        for _ in 0..210 {
            let _ = world.step_day_with_context(&map, &catalog);
            if world.tech.is_completed(NationId(0), tid) {
                break;
            }
        }
        assert!(world.tech.is_completed(NationId(0), tid));
        assert_eq!(world.weapons.models[0][0].generation, exp_gen);
    }

    // Now Repeatable 2100+ Horizon Frontier (id=9) is AVAILABLE and can be completed twice!
    let view_before = build_nation_tech_view(NationId(0), &world.tech, &catalog);
    assert_eq!(view_before.nodes[9].state, TechNodeState::Available);
    for expected_lvl in [1u16, 2] {
        let mil_before = world.nations.mil_output_bp[0];
        let start = apply_sim_command(
            &mut world,
            &map,
            &catalog,
            SimCommand::StartResearch {
                nation: NationId(0),
                tech_id: 9,
            },
        );
        assert!(start.tech_dirty);
        for _ in 0..240 {
            let _ = world.step_day_with_context(&map, &catalog);
            if world.tech.frontier_level[0] == expected_lvl {
                break;
            }
        }
        assert_eq!(world.tech.frontier_level[0], expected_lvl);
        assert!(world.nations.mil_output_bp[0] > mil_before);
    }

    // Recruit a new 5-brigade Armored Corps at Monterrey (LocationId(0)).
    let corps_before = world.corps.len();
    let money_before = world.nations.money[0];
    let rec = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::RecruitCorps {
            nation: NationId(0),
            location: LocationId(0),
            brigades: [2, 1, 2],
        },
    );
    assert!(rec.corps_dirty);
    assert_eq!(world.corps.len(), corps_before + 1);
    assert!(world.nations.money[0] < money_before);
    assert_eq!(world.verify_invariants(), Ok(()));
}
