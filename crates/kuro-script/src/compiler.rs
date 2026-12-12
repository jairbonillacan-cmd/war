//! Bytecode trigger & effect compiler from declarative `.ron` lore shards (`T-20`, ADR-006).

use crate::ast::{
    EventDef, EventsShardFile, NewsDispatchDef, NewsShardFile, RawEffect, RawTrigger,
};
use crate::{
    CompiledEffect, CompiledEvent, CompiledEventCatalog, CompiledNewsDispatch, CompiledOption,
    ScriptError, TriggerOp,
};
use std::collections::BTreeMap;

/// Maps canonical era keys from `data/eras/eras.ron` (`SCHEMA_SPEC.md §1.2`) to dense `u8` IDs.
pub fn era_key_to_id(key: &str) -> Option<u8> {
    match key {
        "industrial_empires" => Some(0),
        "total_war" => Some(1),
        "cold_war" => Some(2),
        "modern_era" => Some(3),
        "near_future" => Some(4),
        "endless_horizon" => Some(5),
        _ => None,
    }
}

/// Converts `"YYYY-MM-DD"` to `SimDate::day_index` (`1900-01-01 == 0`) via Hinnant's civil formula.
pub fn parse_ymd_day_index(s: &str) -> Option<i64> {
    let mut parts = s.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y_adj = y - if m <= 2 { 1 } else { 0 };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = (y_adj - era * 400) as u64;
    let mp = (if m > 2 { m - 3 } else { m + 9 }) as u64;
    let doy = (153 * mp + 2) / 5 + (d as u64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let civil = era * 146_097 + (doe as i64);
    Some(civil - 693_901)
}

struct SymbolInterner {
    by_name: BTreeMap<String, u16>,
    names: Vec<String>,
}

impl SymbolInterner {
    fn new() -> Self {
        Self {
            by_name: BTreeMap::new(),
            names: Vec::new(),
        }
    }

    fn intern(&mut self, sym: &str) -> u16 {
        if let Some(&id) = self.by_name.get(sym) {
            return id;
        }
        let id = self.names.len() as u16;
        let owned = sym.to_string();
        self.names.push(owned.clone());
        self.by_name.insert(owned, id);
        id
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_trigger(
    trig: &RawTrigger,
    path: &str,
    event_id: &str,
    flags: &mut SymbolInterner,
    gflags: &mut SymbolInterner,
    caps: &mut SymbolInterner,
    states: &mut SymbolInterner,
    out: &mut Vec<TriggerOp>,
) -> Result<(), ScriptError> {
    match trig {
        RawTrigger::Always => out.push(TriggerOp::PushTrue),
        RawTrigger::Not(inner) => {
            emit_trigger(inner, path, event_id, flags, gflags, caps, states, out)?;
            out.push(TriggerOp::Not);
        }
        RawTrigger::AllOf(list) => {
            if list.is_empty() {
                out.push(TriggerOp::PushTrue);
            } else {
                for sub in list {
                    emit_trigger(sub, path, event_id, flags, gflags, caps, states, out)?;
                }
                out.push(TriggerOp::And(list.len() as u16));
            }
        }
        RawTrigger::AnyOf(list) => {
            if list.is_empty() {
                out.push(TriggerOp::PushFalse);
            } else {
                for sub in list {
                    emit_trigger(sub, path, event_id, flags, gflags, caps, states, out)?;
                }
                out.push(TriggerOp::Or(list.len() as u16));
            }
        }
        RawTrigger::HasFlag(k) => out.push(TriggerOp::HasFlag(flags.intern(k))),
        RawTrigger::HasGlobalFlag(k) => out.push(TriggerOp::HasGlobalFlag(gflags.intern(k))),
        RawTrigger::HasCapability(k) => out.push(TriggerOp::HasCapability(caps.intern(k))),
        RawTrigger::EraIs(k) => {
            let id = era_key_to_id(k).ok_or_else(|| ScriptError::Compile {
                path: path.to_string(),
                message: format!("event '{event_id}': unknown era_key '{k}'"),
            })?;
            out.push(TriggerOp::EraIs(id));
        }
        RawTrigger::EraAtLeast(k) => {
            let id = era_key_to_id(k).ok_or_else(|| ScriptError::Compile {
                path: path.to_string(),
                message: format!("event '{event_id}': unknown era_key '{k}'"),
            })?;
            out.push(TriggerOp::EraAtLeast(id));
        }
        RawTrigger::DateAtLeast(d) => {
            let idx = parse_ymd_day_index(d).ok_or_else(|| ScriptError::Compile {
                path: path.to_string(),
                message: format!("event '{event_id}': invalid DateAtLeast '{d}'"),
            })?;
            out.push(TriggerOp::DateAtLeast(idx));
        }
        RawTrigger::ControlsState(s) => out.push(TriggerOp::ControlsState(states.intern(s))),
        RawTrigger::TreasuryAtLeast(v) => out.push(TriggerOp::TreasuryAtLeast(*v)),
        RawTrigger::StabilityBelow(v) | RawTrigger::StabilityBelowBp(v) => {
            out.push(TriggerOp::StabilityBelow(*v));
        }
        RawTrigger::StabilityAtLeast(v) | RawTrigger::StabilityAtLeastBp(v) => {
            out.push(TriggerOp::StabilityAtLeast(*v));
        }
        RawTrigger::AtWar | RawTrigger::AtWarWith(_) => out.push(TriggerOp::AtWar),
        RawTrigger::WorldTensionAtLeast(v) | RawTrigger::WorldTensionAtLeastBp(v) => {
            out.push(TriggerOp::WorldTensionAtLeast(*v));
        }
        RawTrigger::IsActor(_) | RawTrigger::ChokepointDisrupted(_) => {
            out.push(TriggerOp::PushTrue);
        }
    }
    Ok(())
}

/// Compiles `.ron` event & news shards into a flat integer-bytecode `CompiledEventCatalog`.
pub fn compile_events_and_news_str(
    events_path: &str,
    events_src: &str,
    news_path: &str,
    news_src: &str,
) -> Result<CompiledEventCatalog, ScriptError> {
    let raw_events: EventsShardFile =
        ron::from_str(events_src).map_err(|e| ScriptError::RonParse {
            path: events_path.to_string(),
            line: e.span.start.line,
            col: e.span.start.col,
            message: e.code.to_string(),
        })?;
    let raw_news: NewsShardFile = ron::from_str(news_src).map_err(|e| ScriptError::RonParse {
        path: news_path.to_string(),
        line: e.span.start.line,
        col: e.span.start.col,
        message: e.code.to_string(),
    })?;

    let mut news = Vec::with_capacity(raw_news.dispatches.len());
    let mut news_index_by_id = BTreeMap::new();
    for (i, d) in raw_news.dispatches.iter().enumerate() {
        let idx = i as u16;
        news_index_by_id.insert(d.id.clone(), idx);
        news.push(compile_news_entry(news_path, d)?);
    }

    let mut event_index_by_id = BTreeMap::new();
    for (i, ev) in raw_events.events.iter().enumerate() {
        event_index_by_id.insert(ev.id.clone(), i as u16);
    }

    let mut flags = SymbolInterner::new();
    let mut gflags = SymbolInterner::new();
    let mut caps = SymbolInterner::new();
    let mut states = SymbolInterner::new();

    let mut events = Vec::with_capacity(raw_events.events.len());
    for ev in &raw_events.events {
        events.push(compile_event_entry(
            events_path,
            ev,
            &event_index_by_id,
            &news_index_by_id,
            &mut flags,
            &mut gflags,
            &mut caps,
            &mut states,
        )?);
    }

    // Compute chain step metadata (chain_step / chain_total) from ScheduleEvent links!
    let mut parent_of = vec![None::<usize>; events.len()];
    for (i, ev) in events.iter().enumerate() {
        for opt in &ev.options {
            for eff in &opt.effects {
                if let CompiledEffect::ScheduleEvent { event_idx, .. } = *eff {
                    let target = event_idx as usize;
                    if target < parent_of.len() && parent_of[target].is_none() {
                        parent_of[target] = Some(i);
                    }
                }
            }
        }
    }
    let mut chain_depth = vec![1u8; events.len()];
    let mut has_child = vec![false; events.len()];
    for (i, p) in parent_of.iter().enumerate() {
        if let Some(mut cur) = *p {
            has_child[cur] = true;
            let mut steps = 2u8;
            while let Some(up) = parent_of[cur] {
                steps = steps.saturating_add(1);
                cur = up;
                if steps >= 8 {
                    break;
                }
            }
            chain_depth[i] = steps;
        }
    }
    for i in 0..events.len() {
        if has_child[i] || parent_of[i].is_some() {
            events[i].chain_step = chain_depth[i];
            events[i].chain_total = chain_depth[i].max(if has_child[i] { 2 } else { 1 });
        }
    }
    // Propagate max chain length back along chain parents so step 1/2 knows total = 2 (or 4).
    for i in (0..events.len()).rev() {
        if let Some(p) = parent_of[i] {
            let child_tot = events[i].chain_total;
            if child_tot > events[p].chain_total {
                events[p].chain_total = child_tot;
            }
        }
    }

    Ok(CompiledEventCatalog {
        events,
        news,
        flag_names: flags.names,
        global_flag_names: gflags.names,
        capability_names: caps.names,
        state_names: states.names,
        event_index_by_id,
        news_index_by_id,
    })
}

fn compile_news_entry(
    path: &str,
    d: &NewsDispatchDef,
) -> Result<CompiledNewsDispatch, ScriptError> {
    let era_id = era_key_to_id(&d.era_key).ok_or_else(|| ScriptError::Compile {
        path: path.to_string(),
        message: format!("news '{}': unknown era_key '{}'", d.id, d.era_key),
    })?;
    Ok(CompiledNewsDispatch {
        id: d.id.clone(),
        severity: d.severity.as_u8(),
        era_id,
        reference_year: d.reference_year,
        headline_key: d.headline_key.clone(),
        body_key: d.body_key.clone(),
        flavor_response_key: d.flavor_response_key.clone(),
        origin_actor: d.origin_actor.clone(),
    })
}

#[allow(clippy::too_many_arguments)]
fn compile_event_entry(
    path: &str,
    ev: &EventDef,
    event_index_by_id: &BTreeMap<String, u16>,
    news_index_by_id: &BTreeMap<String, u16>,
    flags: &mut SymbolInterner,
    gflags: &mut SymbolInterner,
    caps: &mut SymbolInterner,
    states: &mut SymbolInterner,
) -> Result<CompiledEvent, ScriptError> {
    let era_id = era_key_to_id(&ev.era_key).ok_or_else(|| ScriptError::Compile {
        path: path.to_string(),
        message: format!("event '{}': unknown era_key '{}'", ev.id, ev.era_key),
    })?;
    let mut trigger_code = Vec::new();
    emit_trigger(
        &ev.trigger,
        path,
        &ev.id,
        flags,
        gflags,
        caps,
        states,
        &mut trigger_code,
    )?;

    let news_dispatch_idx = match &ev.news_dispatch_id {
        Some(nid) => news_index_by_id.get(nid).copied(),
        None => None,
    };
    let focus_state_key = ev
        .actor_tags
        .iter()
        .find_map(|t| t.strip_prefix("state:").map(str::to_string))
        .unwrap_or_default();

    let mut options = Vec::with_capacity(ev.options.len());
    for opt in &ev.options {
        let mut effects = Vec::with_capacity(opt.effects.len());
        for eff in &opt.effects {
            let ce = match eff {
                RawEffect::AddMoney(v) => CompiledEffect::AddMoney(*v),
                RawEffect::AddMaterial(v) => CompiledEffect::AddMaterial(*v),
                RawEffect::AddManpower(v) => CompiledEffect::AddManpower(*v),
                RawEffect::AddPoliticalPower(v) => CompiledEffect::AddPoliticalPower(*v),
                RawEffect::AddStability(v) | RawEffect::AddStabilityBp(v) => {
                    CompiledEffect::AddStabilityBp(*v)
                }
                RawEffect::SetFlag(k) => CompiledEffect::SetFlag(flags.intern(k)),
                RawEffect::ClearFlag(k) => CompiledEffect::ClearFlag(flags.intern(k)),
                RawEffect::SetGlobalFlag(k) => CompiledEffect::SetGlobalFlag(gflags.intern(k)),
                RawEffect::ClearGlobalFlag(k) => CompiledEffect::ClearGlobalFlag(gflags.intern(k)),
                RawEffect::AddStateInfra(s, d) => CompiledEffect::AddStateInfra {
                    state_sym: states.intern(s),
                    delta: (*d).clamp(-5, 5) as i8,
                },
                RawEffect::ScheduleEvent { id, delay_days } => {
                    let target_idx =
                        event_index_by_id
                            .get(id)
                            .copied()
                            .ok_or_else(|| ScriptError::Compile {
                                path: path.to_string(),
                                message: format!(
                                    "event '{}' ScheduleEvent unknown target '{id}'",
                                    ev.id
                                ),
                            })?;
                    CompiledEffect::ScheduleEvent {
                        event_idx: target_idx,
                        delay_days: *delay_days,
                    }
                }
                RawEffect::AddTension(v) | RawEffect::AddWorldTensionBp(v) => {
                    CompiledEffect::AddTensionBp(*v)
                }
                RawEffect::UnlockCapability(k) => CompiledEffect::UnlockCapability(caps.intern(k)),
                RawEffect::AddGlobalModifier { .. }
                | RawEffect::AddSituationProgress { .. }
                | RawEffect::DisruptChokepoint { .. }
                | RawEffect::ShiftEdge { .. }
                | RawEffect::StartSituation(_)
                | RawEffect::EndSituation(_) => CompiledEffect::Noop,
            };
            effects.push(ce);
        }
        options.push(CompiledOption {
            id: opt.id.clone(),
            label_key: opt.label_key.clone(),
            ai_weight_bp: opt.ai_weight_bp,
            effects,
        });
    }

    Ok(CompiledEvent {
        id: ev.id.clone(),
        title_key: ev.title_key.clone(),
        desc_key: ev.desc_key.clone(),
        era_id,
        category: ev.category,
        reference_year: ev.reference_year,
        cooldown_days: ev.cooldown_days,
        weight: ev.weight,
        is_chain_followup: ev.is_chain_followup,
        chain_step: 0,
        chain_total: 0,
        focus_state_key,
        news_dispatch_idx,
        trigger_code,
        options,
    })
}
