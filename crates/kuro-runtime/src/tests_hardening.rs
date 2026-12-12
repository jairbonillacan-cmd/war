//! Hardening regression tests for R-03 (shutdown deadlock), R-04 (error handling), and R-09 (Supply LUT).

use crate::snapshot::{build_snapshot, SnapshotCache};
use crate::worker::SimWorker;
use crate::SimRuntime;
use arc_swap::ArcSwap;
use crossbeam_channel::bounded;
use kuro_core::{ConsoleLog, SimSessionState, WorldState};
use kuro_data::{find_data_dir, DataCatalog};
use kuro_map::{MapLoadError, MapStaticData};
use kuro_types::{FrameSnapshot, MapMode, RuntimeControl, RuntimeMessage};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(1);

fn wait_until<F: Fn(&FrameSnapshot) -> bool>(
    rt: &SimRuntime,
    timeout: Duration,
    pred: F,
) -> Option<Arc<FrameSnapshot>> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let snap = rt.load_snapshot();
        if pred(&snap) {
            return Some(snap);
        }
        thread::sleep(Duration::from_millis(1));
    }
    None
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn find_repo_data_dir() -> Option<PathBuf> {
    find_data_dir().or_else(|| {
        let candidate = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data");
        candidate
            .join("terrain")
            .join("terrains.ron")
            .is_file()
            .then_some(candidate)
    })
}

fn make_temp_data_copy() -> Option<PathBuf> {
    let src = find_repo_data_dir()?;
    let id = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dst = std::env::temp_dir().join(format!("kuro_runtime_r04_{}_{}", std::process::id(), id));
    let _ = fs::remove_dir_all(&dst);
    copy_dir_recursive(&src, &dst).ok()?;
    Some(dst)
}

#[test]
fn r03_shutdown_does_not_deadlock_when_command_channel_is_full() {
    let map = Arc::new(MapStaticData::synthetic_mexico_placeholder());
    let catalog = Arc::new(DataCatalog::load_default());
    let world = WorldState::new_from_scenario(&map, &catalog);
    let session = SimSessionState::default();
    let console = ConsoleLog::default();
    let mut cache = SnapshotCache::new(&world, &map, &catalog, &session, &console);
    let initial_snap = build_snapshot(&world, &map, &catalog, &session, &console, &mut cache);
    let snapshot = Arc::new(ArcSwap::from_pointee(initial_snap));
    let data_catalog = Arc::new(ArcSwap::from(Arc::clone(&catalog)));
    let (cmd_tx, cmd_rx) = bounded::<RuntimeMessage>(crate::COMMAND_CHANNEL_CAPACITY);
    let shutdown_flag = Arc::new(AtomicBool::new(false));
    let (gate_tx, gate_rx) = bounded::<()>(1);

    let worker_state = SimWorker {
        world,
        map_static: Arc::clone(&map),
        session,
        console,
        cache,
        data_catalog: catalog,
        catalog_slot: Arc::clone(&data_catalog),
        data_root: None,
        saves_dir: None,
        cmd_rx,
        snapshot_slot: Arc::clone(&snapshot),
        shutdown_flag: Arc::clone(&shutdown_flag),
    };
    let worker = thread::Builder::new()
        .name("r03-test-worker".to_string())
        .spawn(move || {
            let _ = gate_rx.recv();
            worker_state.run();
        })
        .ok();

    let mut rt = SimRuntime {
        cmd_tx: Some(cmd_tx),
        shutdown_flag,
        debug_ids_enabled: AtomicBool::new(false),
        snapshot,
        map_static: map,
        map_dir: String::new(),
        data_catalog,
        saves_dir: None,
        worker,
    };

    for i in 0..crate::COMMAND_CHANNEL_CAPACITY {
        assert!(
            rt.enqueue_control(RuntimeControl::Ping { nonce: i as u64 }),
            "Channel filled prematurely at slot {i}"
        );
    }
    assert!(
        !rt.enqueue_control(RuntimeControl::Ping { nonce: 999 }),
        "Expected bounded(256) channel to be completely full"
    );

    let (done_tx, done_rx) = bounded::<()>(1);
    let _join_guard = thread::spawn(move || {
        rt.shutdown();
        let _ = done_tx.send(());
    });

    thread::sleep(Duration::from_millis(25));
    let _ = gate_tx.send(());

    let completed = done_rx.recv_timeout(Duration::from_millis(500));
    assert!(
        completed.is_ok(),
        "R-03 deadlock: SimRuntime::shutdown() blocked > 500ms on a full command channel"
    );
}

#[test]
fn r04_reload_data_malformed_ron_preserves_catalog_and_logs_location() {
    let Some(temp_dir) = make_temp_data_copy() else {
        panic!("Failed to create temporary data directory copy for R-04 test");
    };

    let mut rt = match SimRuntime::try_start_with_options(
        MapStaticData::load_mexico_compiled(),
        Some(temp_dir.clone()),
        None,
        |worker| {
            thread::Builder::new()
                .name("r04-reload-test".to_string())
                .spawn(move || worker.run())
        },
    ) {
        Ok(rt) => rt,
        Err(err) => {
            let _ = fs::remove_dir_all(&temp_dir);
            panic!("Failed to start runtime with temp data dir: {err}");
        }
    };

    let before_cat = rt.load_data_catalog();
    let before_snap = rt.load_snapshot();
    assert_eq!(before_cat.reload_generation, 1);
    assert!(!before_cat.scenarios.is_empty());

    // Corrupt terrains.ron on line 2 with invalid RON syntax.
    let terrains_path = temp_dir.join("terrain").join("terrains.ron");
    let orig_terrains = fs::read_to_string(&terrains_path).unwrap_or_default();
    let write_res = fs::write(&terrains_path, "(\n    terrains: [BROKEN_SYNTAX\n)\n");
    assert!(write_res.is_ok(), "Failed to write malformed terrains.ron");

    assert!(rt.enqueue_control(RuntimeControl::ReloadData));
    let failed_snap = wait_until(&rt, Duration::from_millis(300), |s| {
        s.console_lines
            .iter()
            .any(|l| l.contains("data reload failed"))
    });
    assert!(
        failed_snap.is_some(),
        "R-04: malformed RON reload error was not pushed to ConsoleLog"
    );

    let after_cat = rt.load_data_catalog();
    assert!(
        Arc::ptr_eq(&before_cat, &after_cat),
        "R-04: failed reload replaced previous valid Arc<DataCatalog>"
    );
    assert_eq!(after_cat.reload_generation, 1);
    if let Some(snap) = failed_snap {
        assert_eq!(snap.lut_version, before_snap.lut_version);
        assert_eq!(snap.labels_version, before_snap.labels_version);
        let err_line = snap
            .console_lines
            .iter()
            .find(|l| l.contains("data reload failed"));
        assert!(
            err_line.is_some_and(|l| l.contains("terrains.ron")
                && l.contains("line")
                && l.contains("col")),
            "R-04: reload error missing file/line/col details: {err_line:?}"
        );
    }

    // Restoring valid RON allows subsequent reload to succeed and advance generation.
    assert!(fs::write(&terrains_path, orig_terrains).is_ok());
    assert!(rt.enqueue_control(RuntimeControl::ReloadData));
    let ok_snap = wait_until(&rt, Duration::from_millis(300), |s| {
        s.console_lines
            .iter()
            .any(|l| l.contains("data reloaded (gen 2)"))
    });
    assert!(
        ok_snap.is_some(),
        "Recovery reload after fix did not succeed"
    );
    assert_eq!(rt.load_data_catalog().reload_generation, 2);

    rt.shutdown();
    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn r04_failed_map_load_clears_map_dir_and_logs_error() {
    let err = MapLoadError::Invalid {
        path: "fake/map_meta.ron".to_string(),
        message: "simulated corrupt map".to_string(),
    };
    let mut rt = match SimRuntime::try_start_with_options(Err(err), None, None, |worker| {
        thread::Builder::new()
            .name("r04-map-fallback-test".to_string())
            .spawn(move || worker.run())
    }) {
        Ok(rt) => rt,
        Err(e) => panic!("Unexpected spawn error: {e}"),
    };

    let (_w, _h, loc_count, map_dir) = rt.map_info();
    assert!(
        map_dir.is_empty(),
        "R-04 split-brain: map_dir must be empty on synthetic fallback, got '{map_dir}'"
    );
    assert_eq!(loc_count, 80);
    let snap = rt.load_snapshot();
    assert!(
        snap.console_lines
            .iter()
            .any(|l| l.contains("compiled map load failed") && l.contains("simulated corrupt map")),
        "R-04: map fallback error missing from ConsoleLog: {:?}",
        snap.console_lines
    );
    rt.shutdown();
}

#[test]
fn r04_worker_spawn_failure_propagates_and_degraded_runtime_logs_loudly() {
    let res = SimRuntime::try_start_with_options(
        MapStaticData::load_mexico_compiled(),
        None,
        None,
        |_worker| Err(io::Error::other("simulated os thread limit")),
    );
    assert!(
        res.is_err(),
        "R-04: worker thread spawn error was swallowed instead of propagated"
    );

    let err = io::Error::other("simulated os thread limit");
    let degraded = SimRuntime::start_degraded(&err);
    assert!(!degraded.is_worker_alive());
    assert!(!degraded.enqueue_control(RuntimeControl::Ping { nonce: 1 }));
    let snap = degraded.load_snapshot();
    assert!(
        snap.console_lines
            .iter()
            .any(|l| l.contains("failed to spawn simulation worker")
                && l.contains("simulated os thread limit")),
        "R-04: degraded runtime did not log spawn failure: {:?}",
        snap.console_lines
    );
}

#[test]
fn r09_step_one_day_bumps_lut_version_when_supply_changes_in_supply_mode() {
    let map = Arc::new(MapStaticData::synthetic_mexico_placeholder());
    let catalog = Arc::new(DataCatalog::load_default());
    let world = WorldState::new_from_map(&map, 8, true);
    let session = SimSessionState {
        map_mode: MapMode::Supply,
        ..SimSessionState::default()
    };
    let console = ConsoleLog::default();
    let mut cache = SnapshotCache::new(&world, &map, &catalog, &session, &console);
    let initial_snap = build_snapshot(&world, &map, &catalog, &session, &console, &mut cache);
    let snapshot_slot = Arc::new(ArcSwap::from_pointee(initial_snap));
    let catalog_slot = Arc::new(ArcSwap::from(Arc::clone(&catalog)));
    let (_tx, cmd_rx) = bounded::<RuntimeMessage>(16);

    let mut worker = SimWorker {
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
        snapshot_slot: Arc::clone(&snapshot_slot),
        shutdown_flag: Arc::new(AtomicBool::new(false)),
    };

    let before = snapshot_slot.load_full();
    worker.step_one_day();
    worker.publish_snapshot();
    let after = snapshot_slot.load_full();

    assert!(
        after.lut_version > before.lut_version,
        "R-09: lut_version stayed {} after supply changed in Supply mode",
        after.lut_version
    );
    assert!(
        !Arc::ptr_eq(&before.map_lut, &after.map_lut),
        "R-09: cached map_lut Arc was not rebuilt after supply changed in Supply mode"
    );

    // In Political mode, supply-only ticks must NOT needlessly bump lut_version.
    worker.session.map_mode = MapMode::Political;
    let pol_lut_before = worker.session.lut_version;
    worker.step_one_day();
    assert_eq!(worker.session.lut_version, pol_lut_before);
}
