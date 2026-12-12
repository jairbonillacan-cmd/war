//! Compiled integer effect application for the Bytecode Event Engine (`T-20`, ADR-006).

use crate::country::MAX_INFRA_LEVEL;
use crate::events::ScheduledEvent;
use crate::tables::MAX_BP;
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_script::{bitset_clear, bitset_set, CompiledEffect};
use kuro_types::NationId;

/// Applies compiled integer effects of one chosen `EventOption` to `WorldState`.
pub fn apply_compiled_effects(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    nation: NationId,
    effects: &[CompiledEffect],
) -> (bool, bool) {
    let n = nation.0 as usize;
    let mut country_dirty = false;
    let mut mods_dirty = false;
    for &eff in effects {
        match eff {
            CompiledEffect::AddMoney(v) => {
                if let Some(m) = world.nations.money.get_mut(n) {
                    *m = m.saturating_add(v).max(0);
                }
            }
            CompiledEffect::AddMaterial(v) => {
                if let Some(m) = world.nations.material.get_mut(n) {
                    *m = m.saturating_add(v).max(0);
                }
            }
            CompiledEffect::AddManpower(v) => {
                if let Some(m) = world.nations.manpower.get_mut(n) {
                    *m = m.saturating_add(v).max(0);
                }
            }
            CompiledEffect::AddPoliticalPower(v) => {
                if let Some(p) = world.nations.political_power.get_mut(n) {
                    *p = p.saturating_add(v);
                }
            }
            CompiledEffect::AddStabilityBp(v) => {
                if let Some(s) = world.nations.stability_bp.get_mut(n) {
                    let next = (i32::from(*s) + v).clamp(0, i32::from(MAX_BP)) as u16;
                    *s = next;
                    mods_dirty = true;
                }
            }
            CompiledEffect::SetFlag(sym) => {
                if let Some(f) = world.events.nation_flags.get_mut(n) {
                    bitset_set(f, sym);
                }
            }
            CompiledEffect::ClearFlag(sym) => {
                if let Some(f) = world.events.nation_flags.get_mut(n) {
                    bitset_clear(f, sym);
                }
            }
            CompiledEffect::SetGlobalFlag(sym) => bitset_set(&mut world.events.global_flags, sym),
            CompiledEffect::ClearGlobalFlag(sym) => {
                bitset_clear(&mut world.events.global_flags, sym);
            }
            CompiledEffect::AddStateInfra { state_sym, delta } => {
                if let Some(st_key) = catalog.compiled_events.state_names.get(state_sym as usize) {
                    if let Some(sid) = map.find_state_by_key(st_key) {
                        let s = sid.0 as usize;
                        if s < world.states.infra_level.len() {
                            let next = (i16::from(world.states.infra_level[s]) + i16::from(delta))
                                .clamp(0, i16::from(MAX_INFRA_LEVEL))
                                as u8;
                            world.states.infra_level[s] = next;
                            world.state_mods.dirty[s] = true;
                            for (li, &lsid) in world.locations.state_id.iter().enumerate() {
                                if lsid == sid {
                                    world.locations.infra_level[li] = next;
                                }
                            }
                            if let Some(d) = world.supply_dirty_nations.get_mut(n) {
                                *d = true;
                            }
                            country_dirty = true;
                        }
                    }
                }
            }
            CompiledEffect::ScheduleEvent {
                event_idx,
                delay_days,
            } => {
                let fire_day = world
                    .date
                    .day_index
                    .saturating_add(i64::from(delay_days.max(1)));
                world.events.scheduled.push(ScheduledEvent {
                    fire_day,
                    nation,
                    event_idx,
                });
            }
            CompiledEffect::AddTensionBp(v) => {
                world.events.world_tension_bp = world
                    .events
                    .world_tension_bp
                    .saturating_add(v)
                    .clamp(0, 10_000);
            }
            CompiledEffect::UnlockCapability(sym) => {
                bitset_set(&mut world.events.capabilities, sym);
            }
            CompiledEffect::Noop => {}
        }
    }
    if mods_dirty {
        if let Some(d) = world.nation_mods.dirty.get_mut(n) {
            *d = true;
        }
        country_dirty = true;
    }
    (country_dirty, mods_dirty)
}
