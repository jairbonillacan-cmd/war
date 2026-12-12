//! Deterministic Bytecode Event Engine, Pacing Director, Delayed Chains, and 3-Tier News (`T-20`).
//!
//! Architecture invariants (ADR-006, ADR-013):
//! - Zero floats, zero `HashMap`, zero heap allocations on non-pulse days when no chains are scheduled.
//! - Uses `kuro-script` compiled integer bytecode (`eval_trigger_bytecode`) directly.

use crate::events_effects::apply_compiled_effects;
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_script::{eval_trigger_bytecode, TriggerEvalCtx};
use kuro_types::{DeterministicRng, LocationId, NationId, SimDate};
use serde::{Deserialize, Serialize};

pub const PACING_COOLDOWN_DAYS: i64 = 90;
pub const MAX_TICKER_ENTRIES: usize = 16;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScheduledEvent {
    pub fire_day: i64,
    pub nation: NationId,
    pub event_idx: u16,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PendingEvent {
    pub nation: NationId,
    pub event_idx: u16,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredNews {
    pub dispatch_idx: u16,
    pub fired_day: i64,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredTicker {
    pub seq: u32,
    pub dispatch_idx: u16,
    pub era_id: u8,
    pub fired_day: i64,
    pub focus_location: Option<LocationId>,
}

/// Persistent deterministic Event & News state inside `WorldState` (`T-20`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EventState {
    pub nation_flags: Vec<Vec<u64>>,
    pub global_flags: Vec<u64>,
    pub capabilities: Vec<u64>,
    pub world_tension_bp: i32,
    /// Per-nation last monthly pulse day (`i64::MIN` = never pulsed yet).
    pub last_pulse_day: Vec<i64>,
    /// Sparse `(nation, event_idx, unlock_day_index)` cooldown entries.
    pub cooldowns: Vec<(NationId, u16, i64)>,
    pub scheduled: Vec<ScheduledEvent>,
    pub pending_events: Vec<PendingEvent>,
    pub pending_news: Vec<StoredNews>,
    pub ticker: Vec<StoredTicker>,
    pub next_ticker_seq: u32,
    pub fired_total: u32,
}

impl EventState {
    pub fn new_for_nations(n_count: usize) -> Self {
        let mut nation_flags = Vec::with_capacity(n_count);
        for _ in 0..n_count {
            nation_flags.push(Vec::with_capacity(2));
        }
        Self {
            nation_flags,
            global_flags: Vec::with_capacity(2),
            capabilities: Vec::with_capacity(2),
            world_tension_bp: 0,
            last_pulse_day: vec![i64::MIN / 2; n_count],
            cooldowns: Vec::with_capacity(64),
            scheduled: Vec::with_capacity(16),
            pending_events: Vec::with_capacity(8),
            pending_news: Vec::with_capacity(8),
            ticker: Vec::with_capacity(MAX_TICKER_ENTRIES),
            next_ticker_seq: 1,
            fired_total: 0,
        }
    }

    pub fn is_on_cooldown(&self, nation: NationId, event_idx: u16, day: i64) -> bool {
        self.cooldowns
            .iter()
            .any(|&(n, e, until)| n == nation && e == event_idx && day < until)
    }

    pub fn set_cooldown(&mut self, nation: NationId, event_idx: u16, until_day: i64) {
        if let Some(entry) = self
            .cooldowns
            .iter_mut()
            .find(|(n, e, _)| *n == nation && *e == event_idx)
        {
            entry.2 = until_day;
        } else {
            self.cooldowns.push((nation, event_idx, until_day));
        }
    }
}

/// Resolves current canonical era ID (`0..=5`) from simulation year via `DataCatalog::eras`.
pub fn current_era_id(date: SimDate, catalog: &DataCatalog) -> u8 {
    let (year, _, _) = date.to_ymd();
    for era in &catalog.eras {
        let after_start = year >= era.start_year;
        let before_end = era.end_year.is_none_or(|end| year <= end);
        if after_start && before_end {
            return era.id;
        }
    }
    catalog.eras.last().map_or(0, |e| e.id)
}

/// Resolves an actor tag (`state:state_*` or `bloc:bloc_*`) to a map focus `LocationId`.
pub fn resolve_actor_focus_location(
    actor_tag: &str,
    map: &MapStaticData,
    catalog: &DataCatalog,
    world: &WorldState,
) -> Option<LocationId> {
    if let Some(st_key) = actor_tag.strip_prefix("state:") {
        let sid = map.find_state_by_key(st_key)?;
        return world.states.capital.get(sid.0 as usize).copied();
    }
    if let Some(bloc_key) = actor_tag.strip_prefix("bloc:") {
        let f = catalog
            .scenarios
            .first()?
            .factions
            .iter()
            .find(|f| f.key == bloc_key)?;
        return world
            .nations
            .capital_location
            .get(f.nation_id.0 as usize)
            .copied();
    }
    world.nations.capital_location.first().copied()
}

fn push_news_dispatch(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    dispatch_idx: u16,
    force_modal: bool,
) -> bool {
    let Some(disp) = catalog.compiled_events.news.get(dispatch_idx as usize) else {
        return false;
    };
    if !force_modal
        && world
            .events
            .ticker
            .iter()
            .any(|t| t.dispatch_idx == dispatch_idx)
    {
        return false;
    }
    let focus = resolve_actor_focus_location(&disp.origin_actor, map, catalog, world);
    let seq = world.events.next_ticker_seq;
    world.events.next_ticker_seq = seq.saturating_add(1);
    if world.events.ticker.len() >= MAX_TICKER_ENTRIES {
        world.events.ticker.remove(0);
    }
    world.events.ticker.push(StoredTicker {
        seq,
        dispatch_idx,
        era_id: disp.era_id,
        fired_day: world.date.day_index,
        focus_location: focus,
    });
    // Tier 1 Breaking News modal for Flash/Urgent/Major dispatches (rate-limited per §1 unless forced).
    let last_modal_day = world
        .events
        .pending_news
        .last()
        .map_or(i64::MIN / 2, |n| n.fired_day);
    let modal_rate_ok = force_modal || world.date.day_index >= last_modal_day.saturating_add(360);
    if (force_modal || (disp.severity <= 2 && modal_rate_ok))
        && !world
            .events
            .pending_news
            .iter()
            .any(|n| n.dispatch_idx == dispatch_idx)
    {
        world.events.pending_news.push(StoredNews {
            dispatch_idx,
            fired_day: world.date.day_index,
        });
    }
    true
}

fn deliver_event_to_nation(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    nation: NationId,
    event_idx: u16,
) -> bool {
    let Some(ev) = catalog.compiled_events.events.get(event_idx as usize) else {
        return false;
    };
    let until = world
        .date
        .day_index
        .saturating_add(i64::from(ev.cooldown_days.max(30)));
    world.events.set_cooldown(nation, event_idx, until);
    world.events.fired_total = world.events.fired_total.saturating_add(1);

    if nation == NationId(0) {
        if !world
            .events
            .pending_events
            .iter()
            .any(|p| p.nation == nation && p.event_idx == event_idx)
        {
            world
                .events
                .pending_events
                .push(PendingEvent { nation, event_idx });
        }
        return true;
    }

    // AI nations resolve deterministically via `ai_weight_bp` immediately.
    let mut ui_dirty = false;
    if !ev.options.is_empty() {
        let mut rng = DeterministicRng::from_tick_entity(
            world.world_seed,
            world.tick_count,
            u64::from(nation.0) * 4096 + u64::from(event_idx),
        );
        let total_w: u64 = ev
            .options
            .iter()
            .map(|o| u64::from(o.ai_weight_bp.max(1)))
            .sum();
        let roll = rng.next_u64() % total_w.max(1);
        let mut acc = 0u64;
        let mut chosen = 0usize;
        for (i, o) in ev.options.iter().enumerate() {
            acc += u64::from(o.ai_weight_bp.max(1));
            if roll < acc {
                chosen = i;
                break;
            }
        }
        let _ = apply_compiled_effects(world, map, catalog, nation, &ev.options[chosen].effects);
        if let Some(didx) = ev.news_dispatch_idx {
            ui_dirty |= push_news_dispatch(world, map, catalog, didx, false);
        }
    }
    ui_dirty
}

/// Fires any event ID (`evt_*`) or news dispatch ID (`news_*`) on demand (`F1 fire_event <id>`).
pub fn fire_event_by_id(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    id: &str,
) -> Result<String, String> {
    if let Some(&eidx) = catalog.compiled_events.event_index_by_id.get(id) {
        deliver_event_to_nation(world, map, catalog, NationId(0), eidx);
        return Ok(format!("[kuro] fired event '{id}' (#{eidx})"));
    }
    if let Some(&didx) = catalog.compiled_events.news_index_by_id.get(id) {
        push_news_dispatch(world, map, catalog, didx, true);
        return Ok(format!("[kuro] fired news dispatch '{id}' (#{didx})"));
    }
    Err(format!("unknown event or news id '{id}'"))
}

/// Resolves player's chosen option on a pending Tier 2 event and dispatches linked Tier 1/3 news.
pub fn choose_event_option(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
    nation: NationId,
    event_idx: u16,
    option_index: u8,
) -> Result<(String, bool), String> {
    let Some(pos) = world
        .events
        .pending_events
        .iter()
        .position(|p| p.nation == nation && p.event_idx == event_idx)
    else {
        return Err(format!("event #{event_idx} is not pending"));
    };
    let Some(ev) = catalog.compiled_events.events.get(event_idx as usize) else {
        return Err(format!("invalid event_idx {event_idx}"));
    };
    let Some(opt) = ev.options.get(option_index as usize) else {
        return Err(format!("invalid option_index {option_index}"));
    };
    let effects = opt.effects.clone();
    let opt_id = opt.id.clone();
    let ev_id = ev.id.clone();
    let news_idx = ev.news_dispatch_idx;

    world.events.pending_events.remove(pos);
    let (country_dirty, _) = apply_compiled_effects(world, map, catalog, nation, &effects);
    if let Some(didx) = news_idx {
        push_news_dispatch(world, map, catalog, didx, false);
    }
    Ok((
        format!("[kuro] event '{ev_id}' resolved with '{opt_id}'"),
        country_dirty,
    ))
}

/// Dismisses the front Tier 1 Breaking News dispatch for the player.
pub fn dismiss_news(world: &mut WorldState) -> bool {
    if world.events.pending_news.is_empty() {
        return false;
    }
    world.events.pending_news.remove(0);
    true
}

/// Daily scheduled-chain delivery + monthly Pacing Director evaluation (`0` allocs on quiet days).
pub fn step_events_with_context(
    world: &mut WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> bool {
    if catalog.compiled_events.events.is_empty() {
        return false;
    }
    let day = world.date.day_index;
    let has_due_scheduled = world.events.scheduled.iter().any(|s| s.fire_day <= day);
    if !has_due_scheduled && !world.date.is_first_of_month() {
        return false;
    }

    let mut dirty = false;
    if has_due_scheduled {
        let mut i = 0;
        while i < world.events.scheduled.len() {
            if world.events.scheduled[i].fire_day <= day {
                let s = world.events.scheduled.remove(i);
                dirty |= deliver_event_to_nation(world, map, catalog, s.nation, s.event_idx);
            } else {
                i += 1;
            }
        }
    }

    if world.date.is_first_of_month() {
        let era_id = current_era_id(world.date, catalog);
        let n_count = world.nations.len();
        let mut state_sym_by_state = [u16::MAX; 64];
        let state_limit = world.states.len().min(state_sym_by_state.len());
        for (sym_i, st_name) in catalog.compiled_events.state_names.iter().enumerate() {
            if let Some(sid) = map.find_state_by_key(st_name) {
                if (sid.0 as usize) < state_limit {
                    state_sym_by_state[sid.0 as usize] = sym_i as u16;
                }
            }
        }
        for n in 0..n_count {
            let nation = NationId(n as u16);
            if day < world.events.last_pulse_day[n].saturating_add(PACING_COOLDOWN_DAYS) {
                continue;
            }
            if nation == NationId(0) && !world.events.pending_events.is_empty() {
                continue;
            }
            let mut owned_syms = [0u64; 4];
            for (s, &own) in world.states.owner.iter().take(state_limit).enumerate() {
                let sym = state_sym_by_state[s];
                if own == nation && sym != u16::MAX {
                    let word = (sym as usize) / 64;
                    let shift = (sym as usize) % 64;
                    if word < owned_syms.len() {
                        owned_syms[word] |= 1u64 << shift;
                    }
                }
            }
            let at_war = world.wars.iter().any(|&(a, b)| a == nation || b == nation);
            let ctx = TriggerEvalCtx {
                day_index: day,
                era_id,
                treasury: world.nations.money[n],
                stability_bp: world.nations.stability_bp[n],
                at_war,
                world_tension_bp: world.events.world_tension_bp,
                nation_flags: &world.events.nation_flags[n],
                global_flags: &world.events.global_flags,
                capabilities: &world.events.capabilities,
                owned_state_syms: &owned_syms,
            };

            let mut best_event: Option<(u16, u64)> = None;
            let mut total_w = 0u64;
            for (idx, ev) in catalog.compiled_events.events.iter().enumerate() {
                if ev.is_chain_followup || world.events.is_on_cooldown(nation, idx as u16, day) {
                    continue;
                }
                if eval_trigger_bytecode(&ev.trigger_code, &ctx) {
                    let w = u64::from(ev.weight.max(1));
                    total_w += w;
                    let mut rng = DeterministicRng::from_tick_entity(
                        world.world_seed,
                        world.tick_count.wrapping_add(idx as u64),
                        u64::from(nation.0) + 17,
                    );
                    if (rng.next_u64() % total_w.max(1)) < w {
                        best_event = Some((idx as u16, w));
                    }
                }
            }
            if let Some((eidx, _)) = best_event {
                world.events.last_pulse_day[n] = day;
                dirty |= deliver_event_to_nation(world, map, catalog, nation, eidx);
            }
        }
    }
    dirty
}
