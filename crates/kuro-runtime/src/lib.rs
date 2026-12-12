#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]

//! Client-agnostic asynchronous simulation runtime for Kuro Engine (ADR-009, ADR-013).
//!
//! Owns `SimWorkerThread`, the bounded SPSC `KuroCommand` channel, lock-free
//! `ArcSwap<FrameSnapshot>` publication, and shared immutable `Arc<MapStaticData>`.
//! Has ZERO dependencies on Godot, Bevy, wgpu, or any UI framework.

use arc_swap::ArcSwap;
use crossbeam_channel::{bounded, Receiver, RecvTimeoutError, Sender};
use kuro_core::{apply_world_command, ConsoleLog, SimSessionState, WorldState};
use kuro_map::MapStaticData;
use kuro_types::{FrameSnapshot, KuroCommand, LocationId, SimSpeed};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const COMMAND_CHANNEL_CAPACITY: usize = 256;

/// Presentation-agnostic handle to the live simulation worker thread.
pub struct SimRuntime {
    cmd_tx: Sender<KuroCommand>,
    snapshot: Arc<ArcSwap<FrameSnapshot>>,
    map_static: Arc<MapStaticData>,
    worker: Option<JoinHandle<()>>,
}

impl SimRuntime {
    pub fn start_phase0() -> Self {
        let map_static = Arc::new(MapStaticData::synthetic_mexico_placeholder());
        let world = WorldState::new_phase0_demo(&map_static);
        let session = SimSessionState::default();
        let mut console = ConsoleLog::default();
        console.push("Kuro Engine v0.1 (Phase 0) initialized — Total Horizon / Devand");
        console.push("Type 'help' in the F1 debug console to list available commands.");

        let initial_snapshot = build_snapshot(&world, &session, &console);
        let snapshot = Arc::new(ArcSwap::from_pointee(initial_snapshot));
        let (cmd_tx, cmd_rx) = bounded::<KuroCommand>(COMMAND_CHANNEL_CAPACITY);

        let snap_worker = Arc::clone(&snapshot);
        let worker = thread::Builder::new()
            .name("kuro-sim-worker".to_string())
            .spawn(move || {
                run_sim_worker(world, session, console, cmd_rx, snap_worker);
            })
            .ok();

        Self {
            cmd_tx,
            snapshot,
            map_static,
            worker,
        }
    }

    /// Enqueues a command non-blockingly to `SimWorkerThread`.
    pub fn enqueue(&self, cmd: KuroCommand) -> bool {
        self.cmd_tx.try_send(cmd).is_ok()
    }

    /// Lock-free nanosecond read of the latest consistent `FrameSnapshot`.
    pub fn load_snapshot(&self) -> Arc<FrameSnapshot> {
        self.snapshot.load_full()
    }

    /// O(1) lock-free location picking reading immutable `MapStaticData` without touching the worker.
    #[inline]
    pub fn pick_location_bp(&self, u_bp: u32, v_bp: u32) -> Option<LocationId> {
        self.map_static.pick_location_bp(u_bp, v_bp)
    }

    /// Cleanly signals worker shutdown and joins the thread.
    pub fn shutdown(&mut self) {
        let _ = self.cmd_tx.try_send(KuroCommand::Shutdown);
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

fn build_snapshot(
    world: &WorldState,
    session: &SimSessionState,
    console: &ConsoleLog,
) -> FrameSnapshot {
    FrameSnapshot {
        snapshot_version: session.snapshot_version,
        date: world.date,
        date_text: world.date.to_string(),
        tick_count: world.tick_count,
        paused: session.paused,
        speed: session.speed,
        observe_mode: world.observe_mode,
        map_mode: world.map_mode,
        last_tick_us: session.last_tick_us,
        checksum_short: world.compute_checksum_short_hex(),
        lut_version: world.lut_version,
        map_lut: world.build_color_lut_rgba8(),
        labels_version: world.labels_version,
        player_money: world.player_money,
        player_material: world.player_material,
        player_manpower: world.player_manpower,
        player_stability: world.player_stability,
        player_political_power: world.player_political_power,
        active_tab: session.active_tab,
        selected_location: session.selected_location,
        selected_state: session.selected_state,
        ping_nonce: session.ping_nonce,
        console_lines: console.to_vec(),
    }
}

fn run_sim_worker(
    mut world: WorldState,
    mut session: SimSessionState,
    mut console: ConsoleLog,
    cmd_rx: Receiver<KuroCommand>,
    snapshot_slot: Arc<ArcSwap<FrameSnapshot>>,
) {
    let mut last_publish = Instant::now();

    loop {
        // When paused, block on `recv()` for 0% idle CPU usage (ADR-009).
        if session.paused || session.speed == SimSpeed::Paused {
            match cmd_rx.recv() {
                Ok(KuroCommand::Shutdown) | Err(_) => break,
                Ok(cmd) => {
                    if let Some(msg) = apply_world_command(&mut world, &mut session, cmd) {
                        console.push(msg);
                    }
                }
            }
        } else {
            let wait_ms = session.speed.ms_per_day().unwrap_or(16);
            match cmd_rx.recv_timeout(Duration::from_millis(wait_ms)) {
                Ok(KuroCommand::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(cmd) => {
                    if let Some(msg) = apply_world_command(&mut world, &mut session, cmd) {
                        console.push(msg);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    let t0 = Instant::now();
                    world.step_day();
                    session.last_tick_us = t0.elapsed().as_micros() as u64;
                }
            }
        }

        // Drain any additional queued commands in FIFO order before publishing.
        let mut should_shutdown = false;
        while let Ok(cmd) = cmd_rx.try_recv() {
            if matches!(cmd, KuroCommand::Shutdown) {
                should_shutdown = true;
                break;
            }
            if let Some(msg) = apply_world_command(&mut world, &mut session, cmd) {
                console.push(msg);
            }
        }
        if should_shutdown {
            break;
        }

        let publish_now = session.paused
            || session.speed != SimSpeed::Speed5
            || last_publish.elapsed() >= Duration::from_millis(16);

        if publish_now {
            session.snapshot_version = session.snapshot_version.saturating_add(1);
            let snap = build_snapshot(&world, &session, &console);
            snapshot_slot.store(Arc::new(snap));
            last_publish = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_handles_ping_low_latency_while_paused() {
        let mut rt = SimRuntime::start_phase0();
        let t0 = Instant::now();
        assert!(rt.enqueue(KuroCommand::Ping { nonce: 42 }));

        let deadline = Instant::now() + Duration::from_millis(200);
        let mut seen = false;
        while Instant::now() < deadline {
            if rt.load_snapshot().ping_nonce == 42 {
                seen = true;
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        let elapsed = t0.elapsed();
        assert!(seen, "Ping was not reflected in FrameSnapshot");
        assert!(
            elapsed < Duration::from_millis(50),
            "Excessive ping round-trip latency: {elapsed:?}"
        );
        rt.shutdown();
    }

    #[test]
    fn worker_advances_clock_at_speed5_and_handles_debug_commands() {
        let mut rt = SimRuntime::start_phase0();
        assert_eq!(rt.pick_location_bp(0, 0), Some(LocationId(0)));
        assert!(rt.enqueue(KuroCommand::ToggleObserve));
        assert!(rt.enqueue(KuroCommand::SetSpeed { speed: 5 }));

        thread::sleep(Duration::from_millis(80));
        assert!(rt.enqueue(KuroCommand::SetPaused { paused: true }));
        assert!(rt.enqueue(KuroCommand::DumpChecksum));
        thread::sleep(Duration::from_millis(20));

        let snap = rt.load_snapshot();
        assert!(snap.observe_mode);
        assert!(snap.paused);
        assert!(snap.tick_count > 0, "Clock failed to advance at speed 5");
        assert!(snap.console_lines.iter().any(|l| l.contains("checksum=")));
        rt.shutdown();
    }
}
