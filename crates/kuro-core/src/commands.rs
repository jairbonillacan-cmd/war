//! Deterministic `SimCommand` execution against `WorldState`.

use crate::corps::{halt_corps, order_move_corps};
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::SimCommand;

/// Side-effect signals emitted by `apply_sim_command` so `kuro-runtime` can bump view versions cleanly.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SimCommandOutcome {
    pub log_message: Option<String>,
    pub lut_dirty: bool,
    pub labels_dirty: bool,
    pub corps_dirty: bool,
}

/// Validates and applies a deterministic gameplay `SimCommand` from a human player, AI actor, or debug tool.
pub fn apply_sim_command(
    world: &mut WorldState,
    map: &MapStaticData,
    _catalog: &DataCatalog,
    cmd: SimCommand,
) -> SimCommandOutcome {
    match cmd {
        SimCommand::GiveResources { money, material } => {
            if let Some(m) = world.nations.money.first_mut() {
                *m = m.saturating_add(money);
            }
            if let Some(mat) = world.nations.material.first_mut() {
                *mat = mat.saturating_add(material);
            }
            SimCommandOutcome {
                log_message: Some(format!(
                    "[kuro] resources updated: money={} material={}",
                    world.player_money(),
                    world.player_material()
                )),
                ..SimCommandOutcome::default()
            }
        }
        SimCommand::FireEvent { event_id } => SimCommandOutcome {
            log_message: Some(format!(
                "[kuro] event queued: '{event_id}' (full bytecode runtime activates in T-20)"
            )),
            ..SimCommandOutcome::default()
        },
        SimCommand::MoveCorps {
            corps_id,
            target,
            append_queue,
        } => match order_move_corps(
            &mut world.corps,
            &world.locations.impassable,
            map,
            corps_id,
            target,
            append_queue,
        ) {
            Ok(_hops) => SimCommandOutcome {
                corps_dirty: true,
                ..SimCommandOutcome::default()
            },
            Err(err) => SimCommandOutcome {
                log_message: Some(format!("[kuro] move order rejected: {err}")),
                ..SimCommandOutcome::default()
            },
        },
        SimCommand::HaltCorps { corps_id } => {
            let changed = halt_corps(&mut world.corps, corps_id);
            SimCommandOutcome {
                corps_dirty: changed,
                ..SimCommandOutcome::default()
            }
        }
    }
}
