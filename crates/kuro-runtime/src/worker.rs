//! Dedicated simulation worker thread, cached snapshot builder, and fixed-deadline / Speed 5 scheduler.

use arc_swap::ArcSwap;
use crossbeam_channel::{Receiver, RecvTimeoutError};
use kuro_core::{apply_sim_command, ConsoleLog, SimSessionState, WorldState};
use kuro_data::DataCatalog;
use kuro_types::{FrameSnapshot, MapMode, RuntimeControl, RuntimeMessage, SimSpeed};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MAX_DRAIN_PER_ITER: usize = 64;
const SPEED5_BATCH_BUDGET: Duration = Duration::from_millis(14);

/// Worker-local cache eliminating per-snapshot LUT allocations, console clones, and BLAKE3 hashing.
pub(crate) struct SnapshotCache {
    lut_version: u64,
    map_lut: Arc<Vec<u8>>,
    console_version: u64,
    console_lines: Arc<Vec<String>>,
    checksum_short: String,
}

impl SnapshotCache {
    pub(crate) fn new(world: &WorldState, session: &SimSessionState, console: &ConsoleLog) -> Self {
        Self {
            lut_version: session.lut_version,
            map_lut: Arc::new(world.build_color_lut_rgba8(session.map_mode)),
            console_version: console.version(),
            console_lines: Arc::new(console.to_vec()),
            checksum_short: world.compute_checksum_short_hex(),
        }
    }

    fn refresh_checksum(&mut self, world: &WorldState) -> &str {
        self.checksum_short = world.compute_checksum_short_hex();
        &self.checksum_short
    }
}

pub(crate) fn build_snapshot(
    world: &WorldState,
    session: &SimSessionState,
    console: &ConsoleLog,
    cache: &mut SnapshotCache,
) -> FrameSnapshot {
    if cache.lut_version != session.lut_version {
        cache.map_lut = Arc::new(world.build_color_lut_rgba8(session.map_mode));
        cache.lut_version = session.lut_version;
    }
    if cache.console_version != console.version() {
        cache.console_lines = Arc::new(console.to_vec());
        cache.console_version = console.version();
    }

    FrameSnapshot {
        snapshot_version: session.snapshot_version,
        date: world.date,
        date_text: world.date.to_string(),
        tick_count: world.tick_count,
        paused: session.paused,
        speed: session.speed,
        observe_mode: session.observe_mode,
        map_mode: session.map_mode,
        last_tick_us: session.last_tick_us,
        checksum_short: cache.checksum_short.clone(),
        lut_version: session.lut_version,
        map_lut: Arc::clone(&cache.map_lut),
        labels_version: session.labels_version,
        player_money: world.player_money(),
        player_material: world.player_material(),
        player_manpower: world.player_manpower(),
        player_stability: world.player_stability_pct(),
        player_political_power: world.player_political_power(),
        active_tab: session.active_tab,
        selected_location: session.selected_location,
        selected_state: session.selected_state,
        ping_nonce: session.ping_nonce,
        console_lines: Arc::clone(&cache.console_lines),
    }
}

#[derive(Copy, Clone, Debug, Default)]
struct ApplyOutcome {
    shutdown: bool,
    clock_changed: bool,
}

pub(crate) struct SimWorker {
    pub(crate) world: WorldState,
    pub(crate) session: SimSessionState,
    pub(crate) console: ConsoleLog,
    pub(crate) cache: SnapshotCache,
    pub(crate) data_catalog: Arc<DataCatalog>,
    pub(crate) catalog_slot: Arc<ArcSwap<DataCatalog>>,
    pub(crate) cmd_rx: Receiver<RuntimeMessage>,
    pub(crate) snapshot_slot: Arc<ArcSwap<FrameSnapshot>>,
}

impl SimWorker {
    fn apply_message(&mut self, msg: RuntimeMessage) -> ApplyOutcome {
        match msg {
            RuntimeMessage::Sim(cmd) => {
                let outcome = apply_sim_command(&mut self.world, &self.data_catalog, cmd);
                if outcome.lut_dirty {
                    self.session.lut_version = self.session.lut_version.saturating_add(1);
                }
                if outcome.labels_dirty {
                    self.session.labels_version = self.session.labels_version.saturating_add(1);
                }
                if let Some(line) = outcome.log_message {
                    self.console.push(line);
                }
                ApplyOutcome::default()
            }
            RuntimeMessage::Control(ctrl) => self.apply_control(ctrl),
        }
    }

    fn apply_control(&mut self, ctrl: RuntimeControl) -> ApplyOutcome {
        match ctrl {
            RuntimeControl::SetPaused { paused } => {
                let prev = (self.session.paused, self.session.speed);
                self.session.paused = paused;
                if paused {
                    self.session.speed = SimSpeed::Paused;
                } else if self.session.speed == SimSpeed::Paused {
                    self.session.speed = SimSpeed::Speed1;
                }
                ApplyOutcome {
                    shutdown: false,
                    clock_changed: prev != (self.session.paused, self.session.speed),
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
                }
            }
            RuntimeControl::SetSpeed { speed } => {
                let prev = (self.session.paused, self.session.speed);
                let new_speed = SimSpeed::from_u8(speed);
                self.session.speed = new_speed;
                self.session.paused = new_speed == SimSpeed::Paused;
                ApplyOutcome {
                    shutdown: false,
                    clock_changed: prev != (self.session.paused, self.session.speed),
                }
            }
            RuntimeControl::SetMapMode { mode } => {
                let new_mode = MapMode::from_u8(mode);
                if self.session.map_mode != new_mode {
                    self.session.map_mode = new_mode;
                    self.session.lut_version = self.session.lut_version.saturating_add(1);
                }
                ApplyOutcome::default()
            }
            RuntimeControl::SetUiFocus {
                tab,
                selected_location,
                selected_state,
            } => {
                self.session.active_tab = tab;
                self.session.selected_location = selected_location;
                self.session.selected_state = selected_state;
                ApplyOutcome::default()
            }
            RuntimeControl::Ping { nonce } => {
                self.session.ping_nonce = nonce;
                self.console
                    .push(format!("[kuro] pong #{nonce} ({})", self.world.date));
                ApplyOutcome::default()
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
                ApplyOutcome::default()
            }
            RuntimeControl::ReloadData => {
                let next = Arc::new(DataCatalog::load_reloaded(
                    self.data_catalog.reload_generation,
                ));
                let gen = next.reload_generation;
                self.catalog_slot.store(Arc::clone(&next));
                self.data_catalog = next;
                self.world.mark_all_modifiers_dirty();
                self.session.lut_version = self.session.lut_version.saturating_add(1);
                self.console
                    .push(format!("[kuro] data reloaded (gen {gen})"));
                ApplyOutcome::default()
            }
            RuntimeControl::DumpChecksum => {
                let hex = self.cache.refresh_checksum(&self.world).to_string();
                self.console.push(format!(
                    "[kuro] checksum={} date={} tick={}",
                    hex, self.world.date, self.world.tick_count
                ));
                ApplyOutcome::default()
            }
            RuntimeControl::Shutdown => ApplyOutcome {
                shutdown: true,
                clock_changed: false,
            },
        }
    }

    fn drain_queued(&mut self) -> ApplyOutcome {
        let mut combined = ApplyOutcome::default();
        for _ in 0..MAX_DRAIN_PER_ITER {
            let Ok(queued) = self.cmd_rx.try_recv() else {
                break;
            };
            let res = self.apply_message(queued);
            combined.clock_changed |= res.clock_changed;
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

    fn step_one_day(&mut self) {
        let t0 = Instant::now();
        self.world.step_day();
        self.session.last_tick_us = t0.elapsed().as_micros() as u64;
    }

    fn publish_snapshot(&mut self) {
        self.session.snapshot_version = self.session.snapshot_version.saturating_add(1);
        let snap = build_snapshot(&self.world, &self.session, &self.console, &mut self.cache);
        self.snapshot_slot.store(Arc::new(snap));
    }

    pub(crate) fn run(mut self) {
        let mut next_tick_deadline: Option<Instant> = None;

        loop {
            // Case 1: Paused — block on `recv()` for 0% idle CPU usage (ADR-009).
            if self.session.paused || self.session.speed == SimSpeed::Paused {
                next_tick_deadline = None;
                let Ok(msg) = self.cmd_rx.recv() else {
                    break;
                };
                let first = self.apply_message(msg);
                if first.shutdown {
                    break;
                }
                let drained = self.drain_queued();
                if drained.shutdown {
                    break;
                }
                if first.clock_changed || drained.clock_changed {
                    next_tick_deadline = self.next_deadline(Instant::now());
                }
                self.publish_snapshot();
                continue;
            }

            // Case 2: Speed 5 — run a tight batch for ~14 ms before publishing 1 snapshot.
            if self.session.speed == SimSpeed::Speed5 {
                next_tick_deadline = None;
                let batch_start = Instant::now();
                while batch_start.elapsed() < SPEED5_BATCH_BUDGET {
                    let drained = self.drain_queued();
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
                }
                self.publish_snapshot();
                continue;
            }

            // Case 3: Speeds 1–4 — fixed deadline wait prevents UI commands from starving ticks.
            let interval = Duration::from_millis(self.session.speed.ms_per_day().unwrap_or(60));
            let deadline = *next_tick_deadline.get_or_insert_with(|| Instant::now() + interval);
            let mut dirty = false;

            match self.cmd_rx.recv_deadline(deadline) {
                Err(RecvTimeoutError::Disconnected) => break,
                Ok(msg) => {
                    let first = self.apply_message(msg);
                    if first.shutdown {
                        break;
                    }
                    let drained = self.drain_queued();
                    if drained.shutdown {
                        break;
                    }
                    if first.clock_changed || drained.clock_changed {
                        next_tick_deadline = self.next_deadline(Instant::now());
                    }
                    dirty = true;
                }
                Err(RecvTimeoutError::Timeout) => {}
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
