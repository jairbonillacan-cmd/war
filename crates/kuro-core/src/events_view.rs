//! Read-only 3-Tier Narrative UI projection (`FrameSnapshot::player_events`, `T-20`).

use crate::events::resolve_actor_focus_location;
use crate::WorldState;
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_script::{CompiledEffect, CompiledEventCatalog};
use kuro_types::{
    EffectChipKind, EffectChipView, EventOptionView, NationEventsView, NewsDispatchView,
    PendingEventView, SimDate, TickerEntryView,
};

fn build_option_chips(
    effects: &[CompiledEffect],
    compiled: &CompiledEventCatalog,
) -> Vec<EffectChipView> {
    let mut chips = Vec::new();
    for &eff in effects {
        let chip = match eff {
            CompiledEffect::AddMoney(v) if v != 0 => Some(EffectChipView {
                kind: if v > 0 {
                    EffectChipKind::Positive
                } else {
                    EffectChipKind::Negative
                },
                fmt_key: "chip_money".to_string(),
                value: v,
                state_key: String::new(),
            }),
            CompiledEffect::AddMaterial(v) if v != 0 => Some(EffectChipView {
                kind: if v > 0 {
                    EffectChipKind::Positive
                } else {
                    EffectChipKind::Negative
                },
                fmt_key: "chip_material".to_string(),
                value: v,
                state_key: String::new(),
            }),
            CompiledEffect::AddManpower(v) if v != 0 => Some(EffectChipView {
                kind: if v > 0 {
                    EffectChipKind::Positive
                } else {
                    EffectChipKind::Negative
                },
                fmt_key: "chip_manpower".to_string(),
                value: v,
                state_key: String::new(),
            }),
            CompiledEffect::AddPoliticalPower(v) if v != 0 => Some(EffectChipView {
                kind: if v > 0 {
                    EffectChipKind::Positive
                } else {
                    EffectChipKind::Negative
                },
                fmt_key: "chip_pp".to_string(),
                value: i64::from(v),
                state_key: String::new(),
            }),
            CompiledEffect::AddStabilityBp(v) if v != 0 => Some(EffectChipView {
                kind: if v > 0 {
                    EffectChipKind::Positive
                } else {
                    EffectChipKind::Negative
                },
                fmt_key: "chip_stability".to_string(),
                value: i64::from(v / 100),
                state_key: String::new(),
            }),
            CompiledEffect::AddStateInfra { state_sym, delta } if delta != 0 => {
                Some(EffectChipView {
                    kind: if delta > 0 {
                        EffectChipKind::Positive
                    } else {
                        EffectChipKind::Negative
                    },
                    fmt_key: "chip_infra".to_string(),
                    value: i64::from(delta),
                    state_key: compiled
                        .state_names
                        .get(state_sym as usize)
                        .cloned()
                        .unwrap_or_default(),
                })
            }
            CompiledEffect::ScheduleEvent { delay_days, .. } => Some(EffectChipView {
                kind: EffectChipKind::Neutral,
                fmt_key: "chip_chain_delay".to_string(),
                value: i64::from(delay_days),
                state_key: String::new(),
            }),
            CompiledEffect::AddTensionBp(v) if v != 0 => Some(EffectChipView {
                kind: EffectChipKind::Neutral,
                fmt_key: "chip_tension".to_string(),
                value: i64::from(v / 100),
                state_key: String::new(),
            }),
            _ => None,
        };
        if let Some(c) = chip {
            chips.push(c);
        }
    }
    chips
}

/// Builds consolidated 3-Tier Narrative UI payload (`FrameSnapshot::player_events`).
pub fn build_nation_events_view(
    world: &WorldState,
    map: &MapStaticData,
    catalog: &DataCatalog,
) -> NationEventsView {
    let compiled = &catalog.compiled_events;

    let pending_event = world.events.pending_events.first().and_then(|pe| {
        let ev = compiled.events.get(pe.event_idx as usize)?;
        let options = ev
            .options
            .iter()
            .enumerate()
            .map(|(i, opt)| EventOptionView {
                index: i as u8,
                id: opt.id.clone(),
                label_key: opt.label_key.clone(),
                chips: build_option_chips(&opt.effects, compiled),
            })
            .collect();
        Some(PendingEventView {
            event_idx: pe.event_idx,
            event_id: ev.id.clone(),
            title_key: ev.title_key.clone(),
            desc_key: ev.desc_key.clone(),
            category: ev.category,
            era_id: ev.era_id,
            chain_step: ev.chain_step,
            chain_total: ev.chain_total,
            queue_remaining: world.events.pending_events.len().saturating_sub(1) as u16,
            focus_state_key: ev.focus_state_key.clone(),
            options,
        })
    });

    let pending_news = world.events.pending_news.first().and_then(|pn| {
        let d = compiled.news.get(pn.dispatch_idx as usize)?;
        Some(NewsDispatchView {
            dispatch_idx: pn.dispatch_idx,
            dispatch_id: d.id.clone(),
            era_id: d.era_id,
            severity: d.severity,
            date_text: SimDate::new(pn.fired_day).to_string(),
            headline_key: d.headline_key.clone(),
            body_key: d.body_key.clone(),
            flavor_key: d.flavor_response_key.clone(),
            origin_actor: d.origin_actor.clone(),
            focus_location: resolve_actor_focus_location(&d.origin_actor, map, catalog, world),
            queue_remaining: world.events.pending_news.len().saturating_sub(1) as u16,
        })
    });

    let ticker = world
        .events
        .ticker
        .iter()
        .rev()
        .filter_map(|t| {
            let d = compiled.news.get(t.dispatch_idx as usize)?;
            Some(TickerEntryView {
                seq: t.seq,
                era_id: t.era_id,
                date_text: SimDate::new(t.fired_day).to_string(),
                headline_key: d.headline_key.clone(),
                focus_location: t.focus_location,
            })
        })
        .collect();

    NationEventsView {
        pending_event,
        pending_news,
        ticker,
        fired_total: world.events.fired_total,
    }
}
