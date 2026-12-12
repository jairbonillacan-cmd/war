#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Client-agnostic asynchronous simulation runtime for Kuro Engine (ADR-009, ADR-013).
//!
//! Owns `SimWorkerThread`, the bounded SPSC `RuntimeMessage` channel, lock-free
//! `ArcSwap<FrameSnapshot>` publication, immutable `Arc<MapStaticData>`, and immutable
//! `Arc<DataCatalog>`. Has ZERO dependencies on Godot, Bevy, wgpu, or any UI framework.

pub mod debug_console;
mod saves_runtime;
mod snapshot;
#[cfg(test)]
mod tests_debug_console;
mod worker;

pub use debug_console::{parse_debug_command, DebugCommandAction};

use arc_swap::ArcSwap;
use crossbeam_channel::{bounded, Sender};
use kuro_core::{ConsoleLog, SimSessionState, WorldState};
use kuro_data::DataCatalog;
use kuro_map::{MapLoadError, MapStaticData, MexicoInsetBounds};
use kuro_types::{
    FrameSnapshot, LocationId, RuntimeControl, RuntimeMessage, SavePreviewView, ScenarioBlocView,
    SimCommand,
};
use snapshot::{build_snapshot, SnapshotCache};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use worker::SimWorker;

const COMMAND_CHANNEL_CAPACITY: usize = 256;

/// Presentation-ready static map and world-overlay metadata exposed by `SimRuntime`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapRuntimeInfo {
    pub width: u32,
    pub height: u32,
    pub location_count: u32,
    pub mexico_location_count: u32,
    pub world_country_count: u32,
    pub state_count: u16,
    pub map_dir: String,
    pub world_dir: String,
    pub world_width: u32,
    pub world_height: u32,
    pub mexico_lon_min_x100: i32,
    pub mexico_lon_max_x100: i32,
    pub mexico_lat_min_x100: i32,
    pub mexico_lat_max_x100: i32,
}

/// Presentation-agnostic handle to the live simulation worker thread.
pub struct SimRuntime {
    cmd_tx: Option<Sender<RuntimeMessage>>,
    shutdown_flag: Arc<AtomicBool>,
    debug_ids_enabled: AtomicBool,
    snapshot: Arc<ArcSwap<FrameSnapshot>>,
    map_static: Arc<MapStaticData>,
    map_dir: String,
    data_catalog: Arc<ArcSwap<DataCatalog>>,
    saves_dir: Option<PathBuf>,
    worker: Option<JoinHandle<()>>,
}

fn resolve_map_load(
    result: Result<(PathBuf, MapStaticData), MapLoadError>,
    console: &mut ConsoleLog,
) -> (String, Arc<MapStaticData>) {
    match result {
        Ok((dir, map)) => (dir.display().to_string(), Arc::new(map)),
        Err(err) => {
            let msg = format!(
                "[kuro][error] compiled map load failed ({err}); falling back to synthetic map"
            );
            eprintln!("{msg}");
            console.push(msg);
            (
                String::new(),
                Arc::new(MapStaticData::synthetic_mexico_placeholder()),
            )
        }
    }
}

fn resolve_initial_catalog(data_root: Option<&Path>, console: &mut ConsoleLog) -> Arc<DataCatalog> {
    let loaded = match data_root {
        Some(dir) => DataCatalog::try_load_reloaded_from(dir, 0),
        None => DataCatalog::try_load_reloaded(0),
    };
    match loaded {
        Ok(cat) => Arc::new(cat),
        Err(err) => {
            let msg = format!(
                "[kuro][error] initial data load failed ({err}); falling back to default catalog"
            );
            eprintln!("{msg}");
            console.push(msg);
            Arc::new(DataCatalog::load_default())
        }
    }
}

impl SimRuntime {
    /// Starts the simulation worker thread (headless/test default: annual disk autosave disabled).
    pub fn try_start_phase0() -> Result<Self, io::Error> {
        Self::try_start_with_saves(None)
    }

    /// Starts an interactive desktop session with persistent `saves/` + annual `.kurosave` autosave.
    pub fn try_start_interactive() -> Result<Self, io::Error> {
        Self::try_start_with_saves(Some(saves_runtime::default_saves_dir()))
    }

    /// Starts the simulation worker thread with an explicit optional saves directory.
    pub fn try_start_with_saves(saves_dir: Option<PathBuf>) -> Result<Self, io::Error> {
        Self::try_start_with_options(
            MapStaticData::load_mexico_compiled(),
            None,
            saves_dir,
            |worker_state| {
                thread::Builder::new()
                    .name("kuro-sim-worker".to_string())
                    .spawn(move || worker_state.run())
            },
        )
    }

    /// Starts the simulation runtime; if worker thread spawning fails, logs loudly and returns
    /// a stopped degraded runtime rather than silently swallowing the error or panicking.
    pub fn start_phase0() -> Self {
        match Self::try_start_phase0() {
            Ok(rt) => rt,
            Err(err) => Self::start_degraded(&err),
        }
    }

    /// Builds a stopped, non-panicking degraded runtime recording a worker-spawn failure.
    pub fn start_degraded(spawn_err: &io::Error) -> Self {
        let mut console = ConsoleLog::default();
        let (map_dir, map_static) =
            resolve_map_load(MapStaticData::load_mexico_compiled(), &mut console);
        let initial_catalog = resolve_initial_catalog(None, &mut console);
        let err_line = format!("[kuro][error] failed to spawn simulation worker: {spawn_err}");
        eprintln!("{err_line}");
        console.push(err_line);

        let data_catalog = Arc::new(ArcSwap::from(Arc::clone(&initial_catalog)));
        let world = WorldState::new_from_scenario(&map_static, &initial_catalog);
        let session = SimSessionState::default();
        let mut cache =
            SnapshotCache::new(&world, &map_static, &initial_catalog, &session, &console);
        let initial_snapshot = build_snapshot(
            &world,
            &map_static,
            &initial_catalog,
            &session,
            &console,
            &mut cache,
        );

        Self {
            cmd_tx: None,
            shutdown_flag: Arc::new(AtomicBool::new(true)),
            debug_ids_enabled: AtomicBool::new(false),
            snapshot: Arc::new(ArcSwap::from_pointee(initial_snapshot)),
            map_static,
            map_dir,
            data_catalog,
            saves_dir: None,
            worker: None,
        }
    }

    pub(crate) fn try_start_with_options<F>(
        map_result: Result<(PathBuf, MapStaticData), MapLoadError>,
        data_root: Option<PathBuf>,
        saves_dir: Option<PathBuf>,
        spawn_worker: F,
    ) -> Result<Self, io::Error>
    where
        F: FnOnce(SimWorker) -> Result<JoinHandle<()>, io::Error>,
    {
        let mut console = ConsoleLog::default();
        let (map_dir, map_static) = resolve_map_load(map_result, &mut console);
        let initial_catalog = resolve_initial_catalog(data_root.as_deref(), &mut console);
        let data_catalog = Arc::new(ArcSwap::from(Arc::clone(&initial_catalog)));
        let world = WorldState::new_from_scenario(&map_static, &initial_catalog);
        let session = SimSessionState::default();
        let world_countries = map_static
            .world_overlay
            .as_ref()
            .map_or(0, |ov| ov.countries.len());
        console.push(format!(
            "Kuro Engine v0.1 (Phase 2) initialized — Mexico ({} states, {} locs) + World ({} nations)",
            map_static.state_count, map_static.location_count, world_countries
        ));
        console.push("Type 'help' in the F1 debug console to list available commands.");

        let mut cache =
            SnapshotCache::new(&world, &map_static, &initial_catalog, &session, &console);
        let initial_snapshot = build_snapshot(
            &world,
            &map_static,
            &initial_catalog,
            &session,
            &console,
            &mut cache,
        );
        let snapshot = Arc::new(ArcSwap::from_pointee(initial_snapshot));
        let (cmd_tx, cmd_rx) = bounded::<RuntimeMessage>(COMMAND_CHANNEL_CAPACITY);
        let shutdown_flag = Arc::new(AtomicBool::new(false));

        let worker_state = SimWorker {
            world,
            map_static: Arc::clone(&map_static),
            session,
            console,
            cache,
            data_catalog: initial_catalog,
            catalog_slot: Arc::clone(&data_catalog),
            data_root,
            saves_dir: saves_dir.clone(),
            cmd_rx,
            snapshot_slot: Arc::clone(&snapshot),
            shutdown_flag: Arc::clone(&shutdown_flag),
        };
        let worker = spawn_worker(worker_state)?;

        Ok(Self {
            cmd_tx: Some(cmd_tx),
            shutdown_flag,
            debug_ids_enabled: AtomicBool::new(false),
            snapshot,
            map_static,
            map_dir,
            data_catalog,
            saves_dir,
            worker: Some(worker),
        })
    }

    /// Returns true if the background simulation worker thread is spawned and active.
    pub fn is_worker_alive(&self) -> bool {
        self.worker.is_some() && !self.shutdown_flag.load(Ordering::Acquire)
    }

    /// Returns whether the runtime F1 `toggle_debug_ids` presentation overlay flag is active.
    pub fn debug_ids_enabled(&self) -> bool {
        self.debug_ids_enabled.load(Ordering::Acquire)
    }

    /// Enqueues any `RuntimeMessage`, `SimCommand`, or `RuntimeControl` non-blockingly.
    pub fn enqueue(&self, msg: impl Into<RuntimeMessage>) -> bool {
        if self.shutdown_flag.load(Ordering::Acquire) {
            return false;
        }
        match &self.cmd_tx {
            Some(tx) => tx.try_send(msg.into()).is_ok(),
            None => false,
        }
    }

    /// Enqueues a deterministic gameplay `SimCommand` non-blockingly.
    pub fn enqueue_sim(&self, cmd: SimCommand) -> bool {
        self.enqueue(RuntimeMessage::Sim(cmd))
    }

    /// Enqueues a local `RuntimeControl` message non-blockingly.
    pub fn enqueue_control(&self, ctrl: RuntimeControl) -> bool {
        self.enqueue(RuntimeMessage::Control(ctrl))
    }

    /// Lock-free nanosecond read of the latest consistent `FrameSnapshot`.
    pub fn load_snapshot(&self) -> Arc<FrameSnapshot> {
        self.snapshot.load_full()
    }

    /// Lock-free read of the current immutable `DataCatalog`.
    pub fn load_data_catalog(&self) -> Arc<DataCatalog> {
        self.data_catalog.load_full()
    }

    /// Returns static map raster dimensions `(width, height, total_location_count)` and resolved asset dir.
    pub fn map_info(&self) -> (u32, u32, u32, &str) {
        (
            self.map_static.width,
            self.map_static.height,
            self.map_static.total_location_count() as u32,
            &self.map_dir,
        )
    }

    /// Returns resolved `data/maps/world_mvp/` directory when the Simple World overlay is loaded.
    #[inline]
    pub fn world_map_dir(&self) -> Option<&Path> {
        self.map_static
            .world_overlay
            .as_ref()
            .and_then(|ov| ov.world_dir.as_deref())
    }

    /// Returns full presentation metadata for Mexico inset + Simple World overlay.
    pub fn map_runtime_info(&self) -> MapRuntimeInfo {
        let defaults = MexicoInsetBounds::default();
        let (world_dir, world_width, world_height, world_country_count, bounds) =
            match &self.map_static.world_overlay {
                Some(ov) => (
                    ov.world_dir
                        .as_ref()
                        .map_or_else(String::new, |p| p.display().to_string()),
                    ov.width,
                    ov.height,
                    ov.countries.len() as u32,
                    ov.mexico_inset,
                ),
                None => (String::new(), 0, 0, 0, defaults),
            };
        MapRuntimeInfo {
            width: self.map_static.width,
            height: self.map_static.height,
            location_count: self.map_static.total_location_count() as u32,
            mexico_location_count: self.map_static.location_count,
            world_country_count,
            state_count: self.map_static.state_count,
            map_dir: self.map_dir.clone(),
            world_dir,
            world_width,
            world_height,
            mexico_lon_min_x100: bounds.lon_min_x100,
            mexico_lon_max_x100: bounds.lon_max_x100,
            mexico_lat_min_x100: bounds.lat_min_x100,
            mexico_lat_max_x100: bounds.lat_max_x100,
        }
    }

    /// Lists `.kurosave` slot previews directly from Block 1+2 headers (`< 5 ms`, zero decompression).
    pub fn list_saves(&self) -> Vec<SavePreviewView> {
        let dir = self
            .saves_dir
            .clone()
            .unwrap_or_else(saves_runtime::default_saves_dir);
        saves_runtime::list_save_views(&dir)
    }

    /// Returns starting dossier summaries for all 8 playable Mexican Regional Blocs from `DataCatalog`.
    pub fn scenario_blocs(&self) -> Vec<ScenarioBlocView> {
        let catalog = self.data_catalog.load();
        saves_runtime::build_scenario_blocs(&self.map_static, &catalog)
    }

    /// Returns cloned localization key-value map for `"en"` or `"es"` without touching the worker.
    pub fn localization_map(&self, lang: &str) -> BTreeMap<String, String> {
        self.data_catalog.load().localization_for(lang).clone()
    }

    /// O(1) lock-free location picking reading immutable `MapStaticData` without touching the worker.
    #[inline]
    pub fn pick_location_bp(&self, u_bp: u32, v_bp: u32) -> Option<LocationId> {
        self.map_static.pick_location_bp(u_bp, v_bp)
    }

    /// O(1) lock-free unified geographic picking (`lon_x100`, `lat_x100` in hundredths of a degree).
    #[inline]
    pub fn pick_location_at_lon_lat_x100(
        &self,
        lon_x100: i32,
        lat_x100: i32,
    ) -> Option<LocationId> {
        self.map_static
            .pick_location_at_lon_lat_x100(lon_x100, lat_x100)
    }

    /// Parses and executes a Jomini-style F1 debug console command in pure Rust.
    pub fn exec_debug_command(&self, line: &str) -> String {
        match parse_debug_command(line) {
            DebugCommandAction::Reply(text) => text,
            DebugCommandAction::Enqueue { message, reply } => {
                if self.enqueue(message) {
                    reply
                } else {
                    "[error] command queue full or runtime stopped; command dropped".to_string()
                }
            }
            DebugCommandAction::ToggleDebugIds => {
                let enabled = !self.debug_ids_enabled.fetch_xor(true, Ordering::AcqRel);
                format!("-> debug_ids = {}", if enabled { "ON" } else { "OFF" })
            }
            DebugCommandAction::PickUvBp {
                u_bp,
                v_bp,
                raw_u,
                raw_v,
            } => {
                let loc = match self.pick_location_bp(u_bp, v_bp) {
                    Some(id) => id.0 as i32,
                    None => -1,
                };
                format!("-> pick_location_at_uv({raw_u}, {raw_v}) = {loc}")
            }
        }
    }

    /// Cleanly signals worker shutdown, disconnects the channel so `recv()` always wakes,
    /// and joins the thread without deadlocking even when the bounded channel is full.
    pub fn shutdown(&mut self) {
        self.shutdown_flag.store(true, Ordering::Release);
        if let Some(tx) = self.cmd_tx.take() {
            let _ = tx.try_send(RuntimeMessage::Control(RuntimeControl::Shutdown));
            drop(tx);
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for SimRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests_controls;
#[cfg(test)]
mod tests_hardening;
#[cfg(test)]
mod tests_proptest;
#[cfg(test)]
mod tests_runtime;
