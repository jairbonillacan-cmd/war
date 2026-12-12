//! Stateful `proptest` suites for `SimWorker` invariants/determinism and debug console fuzzing.

use crate::debug_console::{parse_debug_command, parse_unit_decimal_to_bp, DebugCommandAction};
use crate::snapshot::{build_snapshot, SnapshotCache};
use crate::worker::SimWorker;
use arc_swap::ArcSwap;
use crossbeam_channel::bounded;
use kuro_core::{ConsoleLog, SimSessionState, WorldState};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{LocationId, RuntimeControl, RuntimeMessage, SimCommand, StateId, UiTab};
use proptest::prelude::*;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Debug)]
enum WorkerOp {
    Sim(SimCommand),
    Control(RuntimeControl),
    StepDay,
}

fn arb_ui_tab() -> impl Strategy<Value = UiTab> {
    prop_oneof![
        Just(UiTab::None),
        Just(UiTab::Country),
        Just(UiTab::WeaponsTech),
        Just(UiTab::Diplomacy),
        Just(UiTab::Army),
    ]
}

fn arb_opt_loc() -> impl Strategy<Value = Option<LocationId>> {
    prop_oneof![
        Just(None),
        (0u32..300).prop_map(|id| Some(LocationId(id))),
        Just(Some(LocationId(u32::MAX))),
    ]
}

fn arb_opt_state() -> impl Strategy<Value = Option<StateId>> {
    prop_oneof![
        Just(None),
        (0u16..48).prop_map(|id| Some(StateId(id))),
        Just(Some(StateId(u16::MAX))),
    ]
}

fn arb_sim_command() -> impl Strategy<Value = SimCommand> {
    prop_oneof![
        (
            prop_oneof![
                any::<i64>(),
                Just(i64::MIN),
                Just(i64::MAX),
                -10_000i64..=10_000i64
            ],
            prop_oneof![
                any::<i64>(),
                Just(i64::MIN),
                Just(i64::MAX),
                -10_000i64..=10_000i64
            ],
        )
            .prop_map(|(money, material)| SimCommand::GiveResources { money, material }),
        "[a-z0-9_]{0,16}".prop_map(|event_id| SimCommand::FireEvent { event_id }),
    ]
}

fn arb_runtime_control() -> impl Strategy<Value = RuntimeControl> {
    prop_oneof![
        any::<bool>().prop_map(|paused| RuntimeControl::SetPaused { paused }),
        Just(RuntimeControl::TogglePause),
        (0u8..=12).prop_map(|speed| RuntimeControl::SetSpeed { speed }),
        (0u8..=6).prop_map(|mode| RuntimeControl::SetMapMode { mode }),
        (arb_ui_tab(), arb_opt_loc(), arb_opt_state()).prop_map(
            |(tab, selected_location, selected_state)| RuntimeControl::SetUiFocus {
                tab,
                selected_location,
                selected_state,
            }
        ),
        arb_opt_loc().prop_map(|location| RuntimeControl::SetHoverLocation { location }),
        any::<u64>().prop_map(|nonce| RuntimeControl::Ping { nonce }),
        Just(RuntimeControl::ToggleObserve),
        Just(RuntimeControl::DumpChecksum),
    ]
}

fn arb_worker_op() -> impl Strategy<Value = WorkerOp> {
    prop_oneof![
        3 => arb_sim_command().prop_map(WorkerOp::Sim),
        5 => arb_runtime_control().prop_map(WorkerOp::Control),
        3 => Just(WorkerOp::StepDay),
    ]
}

fn make_test_worker(map: Arc<MapStaticData>, catalog: Arc<DataCatalog>) -> SimWorker {
    let world = WorldState::new_from_map(&map, 8, true);
    let session = SimSessionState::default();
    let console = ConsoleLog::default();
    let mut cache = SnapshotCache::new(&world, &map, &catalog, &session, &console);
    let initial_snap = build_snapshot(&world, &map, &catalog, &session, &console, &mut cache);
    let snapshot_slot = Arc::new(ArcSwap::from_pointee(initial_snap));
    let catalog_slot = Arc::new(ArcSwap::from(Arc::clone(&catalog)));
    let (_tx, cmd_rx) = bounded::<RuntimeMessage>(16);

    SimWorker {
        world,
        map_static: map,
        session,
        console,
        cache,
        data_catalog: catalog,
        catalog_slot,
        data_root: None,
        saves_dir: None,
        cmd_rx,
        snapshot_slot,
        shutdown_flag: Arc::new(AtomicBool::new(false)),
    }
}

fn apply_op(worker: &mut SimWorker, op: &WorkerOp) {
    match op {
        WorkerOp::Sim(cmd) => {
            let out = worker.apply_message(RuntimeMessage::Sim(cmd.clone()));
            if out.mutated {
                worker.publish_snapshot();
            }
        }
        WorkerOp::Control(ctrl) => {
            let out = worker.apply_message(RuntimeMessage::Control(ctrl.clone()));
            if out.mutated {
                worker.publish_snapshot();
            }
        }
        WorkerOp::StepDay => {
            worker.step_one_day();
            worker.publish_snapshot();
        }
    }
}

fn compiled_mexico_world_cached() -> Arc<MapStaticData> {
    static MAP: OnceLock<Arc<MapStaticData>> = OnceLock::new();
    Arc::clone(
        MAP.get_or_init(|| match MapStaticData::load_mexico_compiled() {
            Ok((_dir, m)) => Arc::new(m),
            Err(err) => panic!("failed to load compiled Mexico+World for runtime proptest: {err}"),
        }),
    )
}

fn assert_focus_invariants(snap: &kuro_types::FrameSnapshot, map: &MapStaticData) {
    let total = map.total_location_count();
    assert_eq!(snap.map_lut.len(), total * 3 * 4);
    assert_eq!(
        snap.selected_location.is_some(),
        snap.selected_location_view.is_some(),
        "R2-05: selected_location ({:?}) and selected_location_view presence diverged",
        snap.selected_location
    );
    if let Some(loc) = snap.selected_location {
        assert!((loc.0 as usize) < total);
        if loc.0 >= map.location_count {
            assert_eq!(snap.selected_state, None);
        }
    }
    if let Some(hov) = snap.hovered_location {
        assert!((hov.0 as usize) < total);
    }
    if let Some(st) = snap.selected_state {
        assert!((st.0 as usize) < (map.state_count as usize));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn worker_command_sequences_preserve_invariants_and_determinism(
        ops in prop::collection::vec(arb_worker_op(), 0..=48)
    ) {
        let map = Arc::new(MapStaticData::synthetic_mexico_placeholder());
        let catalog = Arc::new(DataCatalog::load_default());
        let mut w1 = make_test_worker(Arc::clone(&map), Arc::clone(&catalog));
        let mut w2 = make_test_worker(Arc::clone(&map), Arc::clone(&catalog));
        let mut w_sim_only = make_test_worker(Arc::clone(&map), Arc::clone(&catalog));

        for op in &ops {
            apply_op(&mut w1, op);
            apply_op(&mut w2, op);
            // `ToggleObserve` intentionally transfers `NationId(0)` to/from `kuro-ai`;
            // every other `RuntimeControl` is pure UI/session and must never perturb `WorldState`.
            if !matches!(op, WorkerOp::Control(_))
                || matches!(op, WorkerOp::Control(RuntimeControl::ToggleObserve))
            {
                apply_op(&mut w_sim_only, op);
            }
            prop_assert!(w1.world.verify_invariants().is_ok());
            prop_assert_eq!(w1.world.locations.len(), map.location_count as usize);
            prop_assert_eq!(w1.world.states.len(), map.state_count as usize);
            let snap = w1.snapshot_slot.load_full();
            assert_focus_invariants(&snap, &map);
        }

        let chk1 = w1.world.compute_checksum();
        let chk2 = w2.world.compute_checksum();
        let chk_sim = w_sim_only.world.compute_checksum();
        prop_assert_eq!(chk1, chk2, "Identical command sequences diverged");
        prop_assert_eq!(
            chk1,
            chk_sim,
            "RuntimeControl messages perturbed deterministic WorldState checksum"
        );
    }

    #[test]
    fn worker_with_world_overlay_preserves_focus_and_view_invariants(
        ops in prop::collection::vec(arb_worker_op(), 0..=48)
    ) {
        let map = compiled_mexico_world_cached();
        prop_assert!(map.world_overlay.is_some());
        prop_assert_eq!(map.total_location_count(), 280);
        let catalog = Arc::new(DataCatalog::load_default());
        let mut w1 = make_test_worker(Arc::clone(&map), Arc::clone(&catalog));
        let mut w_sim_only = make_test_worker(Arc::clone(&map), Arc::clone(&catalog));

        for op in &ops {
            apply_op(&mut w1, op);
            if !matches!(op, WorkerOp::Control(_))
                || matches!(op, WorkerOp::Control(RuntimeControl::ToggleObserve))
            {
                apply_op(&mut w_sim_only, op);
            }
            prop_assert!(w1.world.verify_invariants().is_ok());
            let snap = w1.snapshot_slot.load_full();
            assert_focus_invariants(&snap, &map);
        }

        prop_assert_eq!(w1.world.compute_checksum(), w_sim_only.world.compute_checksum());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn parse_debug_command_arbitrary_strings_never_panic_and_enforce_bounds(input in ".*") {
        let action = parse_debug_command(&input);
        match action {
            DebugCommandAction::PickUvBp { u_bp, v_bp, .. } => {
                prop_assert!(u_bp <= 10_000);
                prop_assert!(v_bp <= 10_000);
            }
            DebugCommandAction::Enqueue {
                message: RuntimeMessage::Control(RuntimeControl::SetSpeed { speed }),
                ..
            } => {
                prop_assert!(speed <= 5);
            }
            _ => {}
        }
    }

    #[test]
    fn parse_unit_decimal_to_bp_never_panics_and_stays_within_unit_bounds(input in ".*") {
        if let Some(bp) = parse_unit_decimal_to_bp(&input) {
            prop_assert!(bp <= 10_000);
        }
    }

    #[test]
    fn parse_debug_command_rejects_structured_malformed_near_misses(
        bad_token in "[a-zA-Z_+.-]{1,12}",
        extra in "[a-z0-9]{1,8}",
    ) {
        let is_digits_only = !bad_token.is_empty() && bad_token.bytes().all(|b| b.is_ascii_digit());
        if !is_digits_only {
            let line = format!("speed {bad_token}");
            prop_assert!(matches!(
                parse_debug_command(&line),
                DebugCommandAction::Reply(ref s) if s.starts_with("Usage:")
            ));
            let ping_line = format!("ping {bad_token}");
            prop_assert!(matches!(
                parse_debug_command(&ping_line),
                DebugCommandAction::Reply(ref s) if s.starts_with("Usage:")
            ));
        }

        let is_signed_int = {
            let digits = bad_token.strip_prefix('-').unwrap_or(&bad_token);
            !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
        };
        if !is_signed_int {
            let res_line = format!("give_resources {bad_token} 100");
            prop_assert!(matches!(
                parse_debug_command(&res_line),
                DebugCommandAction::Reply(ref s) if s.starts_with("Usage:")
            ));
        }

        for zero_arg in [
            "help",
            "observe",
            "reload_data",
            "dump_checksum",
            "pause",
            "toggle_debug_ids",
        ] {
            let line = format!("{zero_arg} {extra}");
            prop_assert!(matches!(
                parse_debug_command(&line),
                DebugCommandAction::Reply(ref s) if s.starts_with("Usage:")
            ));
        }

        // Near-miss malformed decimals must never be accepted by pick.
        for bad_dec in ["+", "++0.5", "+.", ".", "-0.5", "1.0001", "2.0", "0.5.1"] {
            let pick_line = format!("pick {bad_dec} 0.5");
            prop_assert!(matches!(
                parse_debug_command(&pick_line),
                DebugCommandAction::Reply(ref s) if s.starts_with("Usage:")
            ));
        }
    }
}
