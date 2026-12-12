//! Stateful property tests for `WorldState` + `SimCommand` sequences (determinism & invariants).

use super::*;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{CorpsId, NationId, SimCommand, StateId};
use proptest::prelude::*;

#[derive(Clone, Debug)]
enum CoreAction {
    StepDay,
    GiveResources {
        money: i64,
        material: i64,
    },
    FireEvent(u8),
    WakeSupply {
        loc: u8,
        supply_bp: u16,
    },
    WakeControl {
        state: u8,
        control_bp: u16,
    },
    Occupy {
        loc: u8,
        controller: u8,
    },
    MoveCorps {
        corps_idx: u8,
        target: u8,
        append: bool,
    },
    HaltCorps {
        corps_idx: u8,
    },
}

fn action_strategy() -> impl Strategy<Value = CoreAction> {
    prop_oneof![
        4 => Just(CoreAction::StepDay),
        2 => (-10_000i64..=10_000i64, -10_000i64..=10_000i64)
            .prop_map(|(money, material)| CoreAction::GiveResources { money, material }),
        1 => any::<u8>().prop_map(CoreAction::FireEvent),
        2 => (0u8..80u8, 0u16..=MAX_BP)
            .prop_map(|(loc, supply_bp)| CoreAction::WakeSupply { loc, supply_bp }),
        2 => (0u8..32u8, 0u16..=MAX_BP)
            .prop_map(|(state, control_bp)| CoreAction::WakeControl { state, control_bp }),
        1 => (0u8..80u8, 0u8..8u8)
            .prop_map(|(loc, controller)| CoreAction::Occupy { loc, controller }),
        2 => (0u8..2u8, 0u8..80u8, any::<bool>())
            .prop_map(|(corps_idx, target, append)| CoreAction::MoveCorps { corps_idx, target, append }),
        1 => (0u8..2u8).prop_map(|corps_idx| CoreAction::HaltCorps { corps_idx }),
    ]
}

fn apply_actions(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    actions: &[CoreAction],
) -> Result<(), String> {
    for action in actions {
        match *action {
            CoreAction::StepDay => {
                world.step_day();
            }
            CoreAction::GiveResources { money, material } => {
                let _ = apply_sim_command(
                    world,
                    map,
                    catalog,
                    SimCommand::GiveResources { money, material },
                );
            }
            CoreAction::FireEvent(id) => {
                let _ = apply_sim_command(
                    world,
                    map,
                    catalog,
                    SimCommand::FireEvent {
                        event_id: format!("ev_{id}"),
                    },
                );
            }
            CoreAction::WakeSupply { loc, supply_bp } => {
                let idx = usize::from(loc);
                if idx < world.locations.len() && !world.locations.impassable[idx] {
                    world.locations.supply_bp[idx] = supply_bp;
                    world
                        .locations
                        .wake_location(LocationId(u32::from(loc)), ACTIVE_SUPPLY);
                }
            }
            CoreAction::WakeControl { state, control_bp } => {
                let s = usize::from(state);
                if s < world.states.len() {
                    world.states.control_bp[s] = control_bp;
                    world.states.wake_control(StateId(u16::from(state)));
                    world.state_mods.dirty[s] = true;
                }
            }
            CoreAction::Occupy { loc, controller } => {
                let idx = usize::from(loc);
                if idx < world.locations.len() && !world.locations.impassable[idx] {
                    world.locations.controller[idx] = NationId(u16::from(controller));
                    world
                        .locations
                        .wake_location(LocationId(u32::from(loc)), ACTIVE_OCCUPATION);
                }
            }
            CoreAction::MoveCorps {
                corps_idx,
                target,
                append,
            } => {
                let _ = apply_sim_command(
                    world,
                    map,
                    catalog,
                    SimCommand::MoveCorps {
                        corps_id: CorpsId(u32::from(corps_idx)),
                        target: LocationId(u32::from(target)),
                        append_queue: append,
                    },
                );
            }
            CoreAction::HaltCorps { corps_idx } => {
                let _ = apply_sim_command(
                    world,
                    map,
                    catalog,
                    SimCommand::HaltCorps {
                        corps_id: CorpsId(u32::from(corps_idx)),
                    },
                );
            }
        }
        world.verify_invariants()?;
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn arbitrary_sim_sequences_preserve_invariants_and_determinism(
        actions in prop::collection::vec(action_strategy(), 1..60)
    ) {
        let map = MapStaticData::synthetic_mexico_placeholder();
        let catalog = DataCatalog::default();
        let mut w1 = WorldState::new_phase0_demo(&map);
        let mut w2 = WorldState::new_phase0_demo(&map);
        let _ = w1.corps.spawn(NationId(0), LocationId(0), [3, 1, 1], MAX_ENTRENCH_BP);
        let _ = w1.corps.spawn(NationId(1), LocationId(10), [3, 1, 0], 500);
        let _ = w2.corps.spawn(NationId(0), LocationId(0), [3, 1, 1], MAX_ENTRENCH_BP);
        let _ = w2.corps.spawn(NationId(1), LocationId(10), [3, 1, 0], 500);

        prop_assert_eq!(apply_actions(&mut w1, &map, &catalog, &actions), Ok(()));
        prop_assert_eq!(apply_actions(&mut w2, &map, &catalog, &actions), Ok(()));
        prop_assert_eq!(w1.compute_checksum(), w2.compute_checksum());
    }
}
