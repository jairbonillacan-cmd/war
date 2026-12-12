//! Thin Godot `VarDictionary` serializer for `NationEventsView` (3-Tier Narrative UI, `T-20`).

use godot::prelude::*;
use kuro_types::NationEventsView;

pub(crate) fn events_to_dict(ev: &NationEventsView) -> VarDictionary {
    let pending_event = if let Some(pe) = &ev.pending_event {
        let mut options: Array<VarDictionary> = Array::new();
        for opt in &pe.options {
            let mut chips: Array<VarDictionary> = Array::new();
            for c in &opt.chips {
                chips.push(&vdict! {
                    "kind" => i64::from(c.kind as u8),
                    "fmt_key" => c.fmt_key.as_str(),
                    "value" => c.value,
                    "state_key" => c.state_key.as_str(),
                });
            }
            options.push(&vdict! {
                "index" => i64::from(opt.index),
                "id" => opt.id.as_str(),
                "label_key" => opt.label_key.as_str(),
                "chips" => &chips,
            });
        }
        vdict! {
            "event_idx" => i64::from(pe.event_idx),
            "event_id" => pe.event_id.as_str(),
            "title_key" => pe.title_key.as_str(),
            "desc_key" => pe.desc_key.as_str(),
            "category" => i64::from(pe.category.as_u8()),
            "category_key" => pe.category.l10n_key(),
            "era_id" => i64::from(pe.era_id),
            "chain_step" => i64::from(pe.chain_step),
            "chain_total" => i64::from(pe.chain_total),
            "queue_remaining" => i64::from(pe.queue_remaining),
            "focus_state_key" => pe.focus_state_key.as_str(),
            "options" => &options,
        }
    } else {
        VarDictionary::new()
    };

    let pending_news = if let Some(pn) = &ev.pending_news {
        vdict! {
            "dispatch_idx" => i64::from(pn.dispatch_idx),
            "dispatch_id" => pn.dispatch_id.as_str(),
            "era_id" => i64::from(pn.era_id),
            "severity" => i64::from(pn.severity),
            "date_text" => pn.date_text.as_str(),
            "headline_key" => pn.headline_key.as_str(),
            "body_key" => pn.body_key.as_str(),
            "flavor_key" => pn.flavor_key.as_str(),
            "origin_actor" => pn.origin_actor.as_str(),
            "focus_location" => pn.focus_location.map_or(-1i64, |l| i64::from(l.0)),
            "queue_remaining" => i64::from(pn.queue_remaining),
        }
    } else {
        VarDictionary::new()
    };

    let mut ticker: Array<VarDictionary> = Array::new();
    for t in &ev.ticker {
        ticker.push(&vdict! {
            "seq" => i64::from(t.seq),
            "era_id" => i64::from(t.era_id),
            "date_text" => t.date_text.as_str(),
            "headline_key" => t.headline_key.as_str(),
            "focus_location" => t.focus_location.map_or(-1i64, |l| i64::from(l.0)),
        });
    }

    vdict! {
        "pending_event" => &pending_event,
        "pending_news" => &pending_news,
        "ticker" => &ticker,
        "fired_total" => i64::from(ev.fired_total),
    }
}
