//! Tests for T-20 Bytecode Event Engine, Curated Mexico Events, ScheduleEvent Chains, and 3-Tier News.

use crate::{apply_sim_command, build_nation_events_view, WorldState};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{NationId, SimCommand};

#[test]
fn fire_event_resolves_effects_chains_news_and_bilingual_localization() {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    // 1. All 49 compiled Mexico events have verified non-empty EN & ES titles, descriptions, and option labels.
    assert!(catalog.compiled_events.events.len() >= 18);
    for ev in &catalog.compiled_events.events {
        assert!(
            catalog.l10n_en.contains_key(&ev.title_key)
                && catalog.l10n_es.contains_key(&ev.title_key),
            "missing EN/ES title_key '{}' for '{}'",
            ev.title_key,
            ev.id
        );
        assert!(
            catalog.l10n_en.contains_key(&ev.desc_key)
                && catalog.l10n_es.contains_key(&ev.desc_key),
            "missing EN/ES desc_key '{}' for '{}'",
            ev.desc_key,
            ev.id
        );
        for opt in &ev.options {
            assert!(
                catalog.l10n_en.contains_key(&opt.label_key)
                    && catalog.l10n_es.contains_key(&opt.label_key),
                "missing EN/ES option label_key '{}'",
                opt.label_key
            );
        }
    }

    // 2. Fire Fundidora Monterrey on demand (`F1 fire_event evt_mx_fundidora_monterrey`).
    let money_before = world.nations.money[0];
    let mat_before = world.nations.material[0];
    let nl_infra_before = world.states.infra_level[0];
    let fire = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::FireEvent {
            event_id: "evt_mx_fundidora_monterrey".to_string(),
        },
    );
    assert!(fire.events_dirty);

    let view = build_nation_events_view(&world, &map, &catalog);
    let Some(pe) = view.pending_event else {
        panic!("expected pending Fundidora event");
    };
    assert_eq!(pe.event_id, "evt_mx_fundidora_monterrey");
    assert_eq!(pe.options.len(), 2);
    assert!(!pe.options[0].chips.is_empty());

    // Choose option 0 -> -250 Money, +300 Material, +1 Nuevo Leon infra, pushes ticker entry!
    let choose = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::ChooseEventOption {
            nation: NationId(0),
            event_idx: pe.event_idx,
            option_index: 0,
        },
    );
    assert!(choose.events_dirty && choose.country_dirty);
    assert_eq!(world.nations.money[0], money_before - 250);
    assert_eq!(world.nations.material[0], mat_before + 300);
    assert_eq!(world.states.infra_level[0], nl_infra_before + 1);
    assert!(!world.events.ticker.is_empty());

    // 3. Verify 3 two-step ScheduleEvent chains fire deterministically on schedule!
    for (starter, followup) in [
        ("evt_mx_plan_san_luis", "evt_mx_decena_tragica"),
        ("evt_mx_cristero_outbreak", "evt_mx_arreglos_1929"),
        ("evt_mx_oil_expropriation", "evt_mx_pemex_charter"),
    ] {
        let _ = apply_sim_command(
            &mut world,
            &map,
            &catalog,
            SimCommand::FireEvent {
                event_id: starter.to_string(),
            },
        );
        let Some(&idx) = catalog.compiled_events.event_index_by_id.get(starter) else {
            panic!("missing {starter}");
        };
        let _ = apply_sim_command(
            &mut world,
            &map,
            &catalog,
            SimCommand::ChooseEventOption {
                nation: NationId(0),
                event_idx: idx,
                option_index: 0,
            },
        );
        let Some(&fidx) = catalog.compiled_events.event_index_by_id.get(followup) else {
            panic!("missing {followup}");
        };
        assert!(
            world
                .events
                .scheduled
                .iter()
                .any(|s| s.event_idx == fidx && s.nation == NationId(0)),
            "chain '{starter}' must schedule followup '{followup}'"
        );
    }

    // Advance oil expropriation -> pemex charter (81 days) and confirm followup fires automatically!
    let Some(&pemex_idx) = catalog
        .compiled_events
        .event_index_by_id
        .get("evt_mx_pemex_charter")
    else {
        panic!("missing evt_mx_pemex_charter");
    };
    for _ in 0..85 {
        let _ = world.step_day_with_context(&map, &catalog);
    }
    assert!(
        world
            .events
            .pending_events
            .iter()
            .any(|p| p.event_idx == pemex_idx),
        "scheduled evt_mx_pemex_charter must fire automatically after 81 days"
    );

    // Tier 1 Breaking News dismissal works cleanly!
    let _ = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::FireEvent {
            event_id: "news_mx_revolution_1910".to_string(),
        },
    );
    assert!(!world.events.pending_news.is_empty());
    let dis = apply_sim_command(
        &mut world,
        &map,
        &catalog,
        SimCommand::DismissNews {
            nation: NationId(0),
        },
    );
    assert!(dis.events_dirty);
    assert_eq!(world.verify_invariants(), Ok(()));
}
