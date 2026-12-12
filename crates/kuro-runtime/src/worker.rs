//! Dedicated simulation worker thread and fixed-deadline / Speed 5 scheduler.

use crate::snapshot::{build_snapshot, SnapshotCache};
use arc_swap::ArcSwap;
use crossbeam_channel::{Receiver, RecvTimeoutError};
use kuro_core::{apply_sim_command, ConsoleLog, SimSessionState, WorldState};
use kuro_data::DataCatalog;
use kuro_map::MapStaticData;
use kuro_types::{FrameSnapshot, MapMode, RuntimeControl, RuntimeMessage, SimSpeed};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MAX_DRAIN_PER_ITER: usize = 64;
const SPEED5_BATCH_BUDGET: Duration = Duration::from_millis(14);

#[derive(Copy, Clone, Debug, Default)]
pub(crate) struct ApplyOutcome {
    pub(crate) shutdown: bool,
    pub(crate) clock_changed: bool,
    pub(crate) mutated: bool,
}

impl ApplyOutcome {
    const fn mutated() -> Self {
        Self {
            shutdown: false,
            clock_changed: false,
            mutated: true,
        }
    }
}

pub(crate) struct SimWorker {
    pub(crate) world: WorldState,
    pub(crate) map_static: Arc<MapStaticData>,
    pub(crate) session: SimSessionState,
    pub(crate) console: ConsoleLog,
    pub(crate) cache: SnapshotCache,
    pub(crate) data_catalog: Arc<DataCatalog>,
    pub(crate) catalog_slot: Arc<ArcSwap<DataCatalog>>,
    pub(crate) data_root: Option<PathBuf>,
    pub(crate) cmd_rx: Receiver<RuntimeMessage>,
    pub(crate) snapshot_slot: Arc<ArcSwap<FrameSnapshot>>,
    pub(crate) shutdown_flag: Arc<AtomicBool>,
}

impl SimWorker {
    #[inline]
    fn is_shutdown_requested(&self) -> bool {
        self.shutdown_flag.load(Ordering::Acquire)
    }

    pub(crate) fn apply_message(&mut self, msg: RuntimeMessage) -> ApplyOutcome {
        match msg {
            RuntimeMessage::Sim(cmd) => {
                let outcome =
                    apply_sim_command(&mut self.world, &self.map_static, &self.data_catalog, cmd);
                if outcome.lut_dirty {
                    self.session.lut_version = self.session.lut_version.saturating_add(1);
                }
                if outcome.labels_dirty {
                    self.session.labels_version = self.session.labels_version.saturating_add(1);
                }
                if outcome.corps_dirty {
                    self.session.corps_version = self.session.corps_version.saturating_add(1);
                }
                if outcome.battles_dirty {
                    self.session.battles_version = self.session.battles_version.saturating_add(1);
                }
                if outcome.production_dirty {
                    self.session.production_version =
                        self.session.production_version.saturating_add(1);
                }
                if outcome.tech_dirty {
                    self.session.tech_version = self.session.tech_version.saturating_add(1);
                }
                if outcome.country_dirty {
                    self.session.country_version = self.session.country_version.saturating_add(1);
                }
                if let Some(line) = outcome.log_message {
                    self.console.push(line);
                }
                ApplyOutcome::mutated()
            }
            RuntimeMessage::Control(ctrl) => self.apply_control(ctrl),
        }
    }

    fn apply_control(&mut self, ctrl: RuntimeControl) -> ApplyOutcome {
        match ctrl {
            RuntimeControl::SetPaused { paused } => {
                let prev = (self.session.paused, self.session.speed);
                self.session.paused = paused;
                if !paused && self.session.speed == SimSpeed::Paused {
                    self.session.speed = SimSpeed::Speed1;
                }
                let changed = prev != (self.session.paused, self.session.speed);
                ApplyOutcome {
                    shutdown: false,
                    clock_changed: changed,
                    mutated: changed,
                }
            }
            RuntimeControl::TogglePause => {
                self.session.paused = !self.session.paused;
                if !self.session.paused && self.session.speed == SimSpeed::Paused {
                    self.session.speed = SimSpeed::Speed1;
                }
                ApplyOutcome {
                    shutdown: false,
                    clock_changed: true,
                    mutated: true,
                }
            }
            RuntimeControl::SetSpeed { speed } => {
                let prev = (self.session.paused, self.session.speed);
                let new_speed = SimSpeed::from_u8(speed);
                self.session.speed = new_speed;
                self.session.paused = new_speed == SimSpeed::Paused;
                let changed = prev != (self.session.paused, self.session.speed);
                ApplyOutcome {
                    shutdown: false,
                    clock_changed: changed,
                    mutated: changed,
                }
            }
            RuntimeControl::SetMapMode { mode } => {
                let new_mode = MapMode::from_u8(mode);
                if self.session.map_mode != new_mode {
                    self.session.map_mode = new_mode;
                    self.session.lut_version = self.session.lut_version.saturating_add(1);
                    ApplyOutcome::mutated()
                } else {
                    ApplyOutcome::default()
                }
            }
            RuntimeControl::SetUiFocus {
                tab,
                selected_location,
                selected_state,
            } => {
                let total_locs = self.map_static.total_location_count();
                let mex_locs = self.map_static.location_count as usize;
                let state_count = self.map_static.state_count as usize;
                let normalized_loc = selected_location.filter(|loc| (loc.0 as usize) < total_locs);
                let resolved_state = match normalized_loc {
                    Some(loc) if (loc.0 as usize) < mex_locs => selected_state
                        .filter(|st| (st.0 as usize) < state_count)
                        .or_else(|| self.map_static.loc_state.get(loc.0 as usize).copied()),
                    Some(_) => None,
                    None => selected_state.filter(|st| (st.0 as usize) < state_count),
                };
                let prev = (
                    self.session.active_tab,
                    self.session.selected_location,
                    self.session.selected_state,
                );
                let next = (tab, normalized_loc, resolved_state);
                if prev != next {
                    let sel_changed = self.session.selected_location != normalized_loc;
                    self.session.active_tab = tab;
                    self.session.selected_location = normalized_loc;
                    self.session.selected_state = resolved_state;
                    if sel_changed {
                        self.session.lut_version = self.session.lut_version.saturating_add(1);
                    }
                    ApplyOutcome::mutated()
                } else {
                    ApplyOutcome::default()
                }
            }
            RuntimeControl::SetHoverLocation { location } => {
                let total_locs = self.map_static.total_location_count();
                let normalized = location.filter(|loc| (loc.0 as usize) < total_locs);
                if self.session.hovered_location != normalized {
                    self.session.hovered_location = normalized;
                    self.session.lut_version = self.session.lut_version.saturating_add(1);
                    ApplyOutcome::mutated()
                } else {
                    ApplyOutcome::default()
                }
            }
            RuntimeControl::SelectCorps { corps_ids } => {
                let mut valid = Vec::with_capacity(corps_ids.len());
                for cid in corps_ids {
                    if self.world.corps.index_of(cid).is_some() && !valid.contains(&cid) {
                        valid.push(cid);
                    }
                }
                if self.session.selected_corps != valid {
                    self.session.selected_corps = valid;
                    self.session.corps_version = self.session.corps_version.saturating_add(1);
                    ApplyOutcome::mutated()
                } else {
                    ApplyOutcome::default()
                }
            }
            RuntimeControl::Ping { nonce } => {
                self.session.ping_nonce = nonce;
                self.console
                    .push(format!("[kuro] pong #{nonce} ({})", self.world.date));
                ApplyOutcome::mutated()
            }
            RuntimeControl::ToggleObserve => {
                self.session.observe_mode = !self.session.observe_mode;
                self.console.push(format!(
                    "[kuro] observe_mode = {}",
                    if self.session.observe_mode {
                        "ON"
                    } else {
                        "OFF"
                    }
                ));
                ApplyOutcome::mutated()
            }
            RuntimeControl::ReloadData => {
                let prev_gen = self.data_catalog.reload_generation;
                let reload_result = match &self.data_root {
                    Some(dir) => DataCatalog::try_load_reloaded_from(dir, prev_gen),
                    None => DataCatalog::try_load_reloaded(prev_gen),
                };
                match reload_result {
                    Ok(catalog) => {
                        let next = Arc::new(catalog);
                        let gen = next.reload_generation;
                        self.catalog_slot.store(Arc::clone(&next));
                        self.data_catalog = next;
                        self.world.mark_all_modifiers_dirty();
                        self.session.lut_version = self.session.lut_version.saturating_add(1);
                        self.session.labels_version = self.session.labels_version.saturating_add(1);
                        self.console
                            .push(format!("[kuro] data reloaded (gen {gen})"));
                    }
                    Err(err) => {
                        self.console
                            .push(format!("[kuro][error] data reload failed: {err}"));
                    }
                }
                ApplyOutcome::mutated()
            }
            RuntimeControl::DumpChecksum => {
                let hex = self.cache.refresh_checksum(&self.world).to_string();
                self.console.push(format!(
                    "[kuro] checksum={} date={} tick={}",
                    hex, self.world.date, self.world.tick_count
                ));
                ApplyOutcome::mutated()
            }
            RuntimeControl::Shutdown => ApplyOutcome {
                shutdown: true,
                clock_changed: false,
                mutated: false,
            },
        }
    }

    fn drain_queued(&mut self) -> ApplyOutcome {
        let mut combined = ApplyOutcome::default();
        for _ in 0..MAX_DRAIN_PER_ITER {
            if self.is_shutdown_requested() {
                combined.shutdown = true;
                break;
            }
            let Ok(queued) = self.cmd_rx.try_recv() else {
                break;
            };
            let res = self.apply_message(queued);
            combined.clock_changed |= res.clock_changed;
            combined.mutated |= res.mutated;
            if res.shutdown {
                combined.shutdown = true;
                break;
            }
        }
        combined
    }

    fn next_deadline(&self, now: Instant) -> Option<Instant> {
        if self.session.paused || matches!(self.session.speed, SimSpeed::Paused | SimSpeed::Speed5)
        {
            None
        } else {
            let ms = self.session.speed.ms_per_day().unwrap_or(60);
            Some(now + Duration::from_millis(ms))
        }
    }

    pub(crate) fn step_one_day(&mut self) {
        let t0 = Instant::now();
        let metrics = self
            .world
            .step_day_with_context(&self.map_static, &self.data_catalog);
        self.session.last_tick_us = t0.elapsed().as_micros() as u64;
        if metrics.lut_dirty
            || (self.session.map_mode == MapMode::Supply && metrics.active_locations_processed > 0)
        {
            self.session.lut_version = self.session.lut_version.saturating_add(1);
        }
        if metrics.corps_dirty || metrics.active_corps_processed > 0 {
            self.session.corps_version = self.session.corps_version.saturating_add(1);
        }
        if metrics.battles_dirty || metrics.active_battles_processed > 0 {
            self.session.battles_version = self.session.battles_version.saturating_add(1);
        }
        if metrics.production_dirty {
            self.session.production_version = self.session.production_version.saturating_add(1);
        }
        if metrics.tech_dirty {
            self.session.tech_version = self.session.tech_version.saturating_add(1);
        }
        if metrics.country_dirty {
            self.session.country_version = self.session.country_version.saturating_add(1);
        }
    }

    pub(crate) fn publish_snapshot(&mut self) {
        self.session.snapshot_version = self.session.snapshot_version.saturating_add(1);
        let snap = build_snapshot(
            &self.world,
            &self.map_static,
            &self.data_catalog,
            &self.session,
            &self.console,
            &mut self.cache,
        );
        self.snapshot_slot.store(Arc::new(snap));
    }

    pub(crate) fn run(mut self) {
        let mut next_tick_deadline: Option<Instant> = None;

        loop {
            if self.is_shutdown_requested() {
                break;
            }

            if self.session.paused || self.session.speed == SimSpeed::Paused {
                next_tick_deadline = None;
                let Ok(msg) = self.cmd_rx.recv() else {
                    break;
                };
                if self.is_shutdown_requested() {
                    break;
                }
                let first = self.apply_message(msg);
                if first.shutdown || self.is_shutdown_requested() {
                    break;
                }
                let drained = self.drain_queued();
                if drained.shutdown {
                    break;
                }
                if first.clock_changed || drained.clock_changed {
                    next_tick_deadline = self.next_deadline(Instant::now());
                }
                if first.mutated || drained.mutated {
                    self.publish_snapshot();
                }
                continue;
            }

            if self.session.speed == SimSpeed::Speed5 {
                next_tick_deadline = None;
                let batch_start = Instant::now();
                let mut dirty = false;
                while batch_start.elapsed() < SPEED5_BATCH_BUDGET {
                    let drained = self.drain_queued();
                    dirty |= drained.mutated;
                    if drained.shutdown {
                        return;
                    }
                    if self.session.paused || self.session.speed != SimSpeed::Speed5 {
                        if drained.clock_changed {
                            next_tick_deadline = self.next_deadline(Instant::now());
                        }
                        break;
                    }
                    self.step_one_day();
                    dirty = true;
                }
                if dirty {
                    self.publish_snapshot();
                }
                continue;
            }

            let interval = Duration::from_millis(self.session.speed.ms_per_day().unwrap_or(60));
            let deadline = *next_tick_deadline.get_or_insert_with(|| Instant::now() + interval);
            let mut dirty = false;

            match self.cmd_rx.recv_deadline(deadline) {
                Err(RecvTimeoutError::Disconnected) => break,
                Ok(msg) => {
                    if self.is_shutdown_requested() {
                        break;
                    }
                    let first = self.apply_message(msg);
                    if first.shutdown || self.is_shutdown_requested() {
                        break;
                    }
                    let drained = self.drain_queued();
                    if drained.shutdown {
                        break;
                    }
                    if first.clock_changed || drained.clock_changed {
                        next_tick_deadline = self.next_deadline(Instant::now());
                    }
                    dirty |= first.mutated || drained.mutated;
                }
                Err(RecvTimeoutError::Timeout) => {}
            }

            if self.is_shutdown_requested() {
                break;
            }

            if !self.session.paused
                && !matches!(self.session.speed, SimSpeed::Paused | SimSpeed::Speed5)
            {
                if let Some(dl) = next_tick_deadline {
                    if Instant::now() >= dl {
                        self.step_one_day();
                        dirty = true;

                        let cur_interval =
                            Duration::from_millis(self.session.speed.ms_per_day().unwrap_or(60));
                        let next = dl + cur_interval;
                        let now = Instant::now();
                        next_tick_deadline =
                            Some(if next < now { now + cur_interval } else { next });
                    }
                }
            }

            if dirty {
                self.publish_snapshot();
            }
        }
    }
}
