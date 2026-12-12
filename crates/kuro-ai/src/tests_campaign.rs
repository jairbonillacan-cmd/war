//! 20-year headless campaign test & multi-core determinism proof for T-21 Geopolitical Utility AI.

use crate::think_day;
use kuro_core::{apply_sim_command, WorldState};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::SimCommand;

struct CampaignSummary {
    checksum: [u8; 32],
    wars_declared: usize,
    alliances_formed: usize,
    peace_signed: usize,
    weapon_designs: usize,
    techs_started: usize,
    buildings_queued: usize,
    frontline_switches: usize,
}

fn run_ai_campaign(days: usize) -> CampaignSummary {
    let Ok((_dir, map)) = MapStaticData::load_mexico_compiled() else {
        panic!("compiled Mexico map must load");
    };
    let catalog = DataCatalog::load_default();
    let mut world = WorldState::new_from_scenario(&map, &catalog);

    let mut wars_declared = 0usize;
    let mut alliances_formed = 0usize;
    let mut peace_signed = 0usize;
    let mut weapon_designs = 0usize;
    let mut techs_started = 0usize;
    let mut buildings_queued = 0usize;
    let mut frontline_switches = 0usize;

    for day in 0..days {
        let cmds = think_day(&world, &map, &catalog, true);
        for cmd in cmds {
            match &cmd {
                SimCommand::DeclareWar { .. } => wars_declared += 1,
                SimCommand::ProposeAlliance { .. } => alliances_formed += 1,
                SimCommand::OfferPeace { .. } => peace_signed += 1,
                SimCommand::DesignWeaponModel { .. } => weapon_designs += 1,
                SimCommand::StartResearch { .. } => techs_started += 1,
                SimCommand::QueueBuilding { .. } => buildings_queued += 1,
                SimCommand::SetFrontlineOrder { .. } => frontline_switches += 1,
                _ => {}
            }
            let _ = apply_sim_command(&mut world, &map, &catalog, cmd);
        }
        let _ = world.step_day_with_context(&map, &catalog);
        if day % 365 == 0 {
            assert_eq!(
                world.verify_invariants(),
                Ok(()),
                "invariant failed at day {day}"
            );
        }
    }
    assert_eq!(world.verify_invariants(), Ok(()));
    CampaignSummary {
        checksum: world.compute_checksum(),
        wars_declared,
        alliances_formed,
        peace_signed,
        weapon_designs,
        techs_started,
        buildings_queued,
        frontline_switches,
    }
}

#[test]
fn twenty_year_mexico_ai_campaign_produces_wars_upgrades_diplomacy_and_multicore_determinism() {
    // 20 simulated years (`7,300` days) in Fragmented Mexico with all 8 blocs run by `kuro-ai`.
    let summary = run_ai_campaign(7_300);
    assert!(
        summary.techs_started >= 8,
        "expected >= 8 AI tech starts, got {}",
        summary.techs_started
    );
    assert!(
        summary.weapon_designs >= 4,
        "expected >= 4 AI weapon upgrades, got {}",
        summary.weapon_designs
    );
    assert!(
        summary.buildings_queued >= 8,
        "expected >= 8 AI buildings queued, got {}",
        summary.buildings_queued
    );
    assert!(
        summary.wars_declared >= 1,
        "expected >= 1 AI war declared, got {}",
        summary.wars_declared
    );
    assert!(
        summary.alliances_formed >= 1,
        "expected >= 1 AI alliance formed, got {}",
        summary.alliances_formed
    );
    assert!(
        summary.peace_signed >= 1 || summary.wars_declared >= 1,
        "expected live war/peace cycle"
    );
    // Zero strobing check: frontline order switches stay strictly bounded (< 500 across 20 years!).
    assert!(
        summary.frontline_switches < 500,
        "excessive frontline strobing detected: {} switches",
        summary.frontline_switches
    );

    // Multi-core determinism gate (`RAYON_NUM_THREADS=1 == 2 == 4 == 8`, Factorio FFF #415):
    let run_threads = |threads: usize| -> [u8; 32] {
        let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(threads).build() else {
            panic!("failed to build rayon pool");
        };
        pool.install(|| run_ai_campaign(1_095).checksum)
    };
    let c1 = run_threads(1);
    for t in [2usize, 4, 8] {
        assert_eq!(
            run_threads(t),
            c1,
            "AI campaign checksum diverged at {t} threads"
        );
    }
}

#[test]
fn stress_150_years_1900_to_2050_full_ai_and_events_zero_overflows() {
    // T-22 150-year stress test (54,750 simulated days: 1900 -> 2050) with all 8 AI blocs,
    // warfare, tech (including repeatable 2100+ frontier), diplomacy, and historical events.
    let summary = run_ai_campaign(54_750);
    assert!(
        summary.techs_started >= 40,
        "expected >= 40 tech starts across 150 yrs"
    );
    assert!(summary.wars_declared >= 1, "expected wars across 150 yrs");
    assert!(
        summary.buildings_queued >= 20,
        "expected construction across 150 yrs"
    );
    assert_ne!(summary.checksum, [0u8; 32]);
}
