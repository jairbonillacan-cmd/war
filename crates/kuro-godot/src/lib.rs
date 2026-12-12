#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Thin GDExtension adapter (`KuroBridge`) connecting `kuro-runtime` to Godot 4.7 (`gdext`).
//!
//! Architectural invariant (ADR-001, ADR-009, ADR-013):
//! - Depends ONLY on `kuro-types` and `kuro-runtime` (FORBIDDEN from importing `kuro-core` or `kuro-ai`).
//! - Zero simulation logic and zero locks on read paths.

use godot::classes::{INode, Node};
use godot::prelude::*;
use kuro_runtime::SimRuntime;
use kuro_types::KuroCommand;

struct KuroExtension;

#[gdextension]
unsafe impl ExtensionLibrary for KuroExtension {}

/// Single Godot-exposed bridge class controlling and reading `SimRuntime`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct KuroBridge {
    base: Base<Node>,
    runtime: SimRuntime,
}

#[godot_api]
impl INode for KuroBridge {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            runtime: SimRuntime::start_phase0(),
        }
    }

    fn exit_tree(&mut self) {
        self.runtime.shutdown();
    }
}

#[godot_api]
impl KuroBridge {
    /// Lock-free atomic read of the current `FrameSnapshot` version.
    #[func]
    fn poll_snapshot_version(&self) -> i64 {
        self.runtime.load_snapshot().snapshot_version as i64
    }

    /// Returns top-bar metrics and clock state from the latest immutable snapshot.
    #[func]
    fn get_top_bar_dict(&self) -> VarDictionary {
        let snap = self.runtime.load_snapshot();
        vdict! {
            "snapshot_version" => snap.snapshot_version as i64,
            "date" => snap.date_text.as_str(),
            "tick_count" => snap.tick_count as i64,
            "paused" => snap.paused,
            "speed" => i64::from(snap.speed.as_u8()),
            "observe_mode" => snap.observe_mode,
            "map_mode" => i64::from(snap.map_mode as u8),
            "last_tick_us" => snap.last_tick_us as i64,
            "checksum" => snap.checksum_short.as_str(),
            "lut_version" => snap.lut_version as i64,
            "labels_version" => snap.labels_version as i64,
            "money" => snap.player_money,
            "material" => snap.player_material,
            "manpower" => snap.player_manpower,
            "stability" => i64::from(snap.player_stability),
            "political_power" => i64::from(snap.player_political_power),
            "ping_nonce" => snap.ping_nonce as i64,
        }
    }

    /// Returns the flat 3-row RGBA8 `Color LUT` buffer for the GPU map shader.
    #[func]
    fn get_map_lut_bytes(&self) -> PackedByteArray {
        let snap = self.runtime.load_snapshot();
        PackedByteArray::from(snap.map_lut.as_slice())
    }

    /// Returns recent log lines for the F1 Debug Console.
    #[func]
    fn get_console_lines(&self) -> PackedStringArray {
        let snap = self.runtime.load_snapshot();
        let mut arr = PackedStringArray::new();
        for line in &snap.console_lines {
            arr.push(line);
        }
        arr
    }

    /// O(1) lock-free location picking via `kuro-runtime` (OpenVic pattern).
    /// Returns `-1` if out of bounds or water; otherwise returns the `LocationId`.
    #[func]
    fn pick_location_at_uv(&self, u: f32, v: f32) -> i32 {
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return -1;
        }
        let u_bp = (u * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
        let v_bp = (v * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
        match self.runtime.pick_location_bp(u_bp, v_bp) {
            Some(loc) => loc.0 as i32,
            None => -1,
        }
    }

    /// Enqueues a JSON-serialized `KuroCommand`.
    #[func]
    fn enqueue_command_json(&self, cmd_json: GString) -> bool {
        let raw = cmd_json.to_string();
        match serde_json::from_str::<KuroCommand>(&raw) {
            Ok(cmd) => self.runtime.enqueue(cmd),
            Err(_) => false,
        }
    }

    #[func]
    fn toggle_pause(&self) -> bool {
        self.runtime.enqueue(KuroCommand::TogglePause)
    }

    #[func]
    fn set_paused(&self, paused: bool) -> bool {
        self.runtime.enqueue(KuroCommand::SetPaused { paused })
    }

    #[func]
    fn set_speed(&self, speed: i32) -> bool {
        let clamped = speed.clamp(0, 5) as u8;
        self.runtime
            .enqueue(KuroCommand::SetSpeed { speed: clamped })
    }

    #[func]
    fn set_map_mode(&self, mode: i32) -> bool {
        let clamped = mode.clamp(0, 2) as u8;
        self.runtime
            .enqueue(KuroCommand::SetMapMode { mode: clamped })
    }

    /// Parses and dispatches a Jomini-style F1 debug console command (NFR-08).
    #[func]
    fn exec_debug_command(&self, line: GString) -> GString {
        let text = line.to_string();
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return GString::from("");
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        let Some(first) = parts.first() else {
            return GString::from("");
        };

        match first.to_ascii_lowercase().as_str() {
            "help" => GString::from(
                "F1 Commands: help | observe | reload_data | dump_checksum | speed <0..5> | pause | ping [n] | give_resources <money> <mat> | fire_event <id> | pick <u> <v>",
            ),
            "observe" => {
                let _ = self.runtime.enqueue(KuroCommand::ToggleObserve);
                GString::from("-> ToggleObserve queued")
            }
            "reload_data" => {
                let _ = self.runtime.enqueue(KuroCommand::ReloadData);
                GString::from("-> ReloadData queued")
            }
            "dump_checksum" => {
                let _ = self.runtime.enqueue(KuroCommand::DumpChecksum);
                GString::from("-> DumpChecksum queued")
            }
            "pause" => {
                let _ = self.runtime.enqueue(KuroCommand::TogglePause);
                GString::from("-> TogglePause queued")
            }
            "speed" => {
                let spd = parts
                    .get(1)
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(1)
                    .min(5);
                let _ = self.runtime.enqueue(KuroCommand::SetSpeed { speed: spd });
                GString::from(&format!("-> SetSpeed({spd}) queued"))
            }
            "ping" => {
                let nonce = parts
                    .get(1)
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(1);
                let _ = self.runtime.enqueue(KuroCommand::Ping { nonce });
                GString::from(&format!("-> Ping({nonce}) queued"))
            }
            "give_resources" => {
                let money = parts
                    .get(1)
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(500);
                let material = parts
                    .get(2)
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(200);
                let _ = self
                    .runtime
                    .enqueue(KuroCommand::GiveResources { money, material });
                GString::from(&format!(
                    "-> GiveResources(money={money}, material={material})"
                ))
            }
            "fire_event" => {
                let event_id = parts.get(1).copied().unwrap_or("mx_demo_event").to_string();
                let _ = self.runtime.enqueue(KuroCommand::FireEvent {
                    event_id: event_id.clone(),
                });
                GString::from(&format!("-> FireEvent('{event_id}') queued"))
            }
            "pick" => {
                let u = parts
                    .get(1)
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(0.5);
                let v = parts
                    .get(2)
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(0.5);
                let loc = self.pick_location_at_uv(u, v);
                GString::from(&format!("-> pick_location_at_uv({u}, {v}) = {loc}"))
            }
            other => GString::from(&format!("Unknown command: '{other}'. Type 'help'.")),
        }
    }

    #[func]
    fn shutdown_sim(&mut self) {
        self.runtime.shutdown();
    }
}
