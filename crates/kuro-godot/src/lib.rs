#![deny(clippy::unwrap_used, clippy::expect_used)]

//! Puente FFI ultradelgado `KuroBridge` entre Kuro Engine (Rust) y Godot 4.7 (`gdext`).
//! Cumple ADR-001 y ADR-009: cero lógica de juego aquí, cero locks en lecturas.

use godot::classes::{INode, Node};
use godot::prelude::*;
use kuro_core::runtime::SimRuntime;
use kuro_types::KuroCommand;

struct KuroExtension;

#[gdextension]
unsafe impl ExtensionLibrary for KuroExtension {}

/// Única clase expuesta a Godot 4 para controlar y leer `SimWorkerThread`.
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
    /// Lectura atómica lock-free de la versión actual de `FrameSnapshot`.
    #[func]
    fn poll_snapshot_version(&self) -> i64 {
        self.runtime.load_snapshot().snapshot_version as i64
    }

    /// Devuelve los datos de la barra superior y estado del reloj desde el último snapshot inmutable.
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

    /// Devuelve el buffer plano `Color LUT` (3 filas RGBA8) para el shader GPU del mapa.
    #[func]
    fn get_map_lut_bytes(&self) -> PackedByteArray {
        let snap = self.runtime.load_snapshot();
        PackedByteArray::from(snap.map_lut.as_slice())
    }

    /// Devuelve las líneas recientes de la Consola Debug F1.
    #[func]
    fn get_console_lines(&self) -> PackedStringArray {
        let snap = self.runtime.load_snapshot();
        let mut arr = PackedStringArray::new();
        for line in &snap.console_lines {
            arr.push(line);
        }
        arr
    }

    /// Picking O(1) lock-free leyendo `Arc<MapStaticData>` directamente en Rust (patrón OpenVic).
    /// Devuelve `-1` si cae fuera del mapa o en agua; en caso contrario el `LocationId`.
    #[func]
    fn pick_location_at_uv(&self, u: f32, v: f32) -> i32 {
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return -1;
        }
        let u_bp = (u * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
        let v_bp = (v * 10_000.0).round().clamp(0.0, 10_000.0) as u32;
        match self.runtime.map_static().pick_location_bp(u_bp, v_bp) {
            Some(loc) => loc.0 as i32,
            None => -1,
        }
    }

    /// Encola un comando JSON serializado como `KuroCommand`.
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

    /// Parsea y ejecuta un comando de texto de la Consola Debug F1 (estilo Jomini, NFR-08).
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
                "Comandos F1: help | observe | reload_data | dump_checksum | speed <0..5> | pause | ping [n] | give_resources <money> <mat> | fire_event <id> | pick <u> <v>",
            ),
            "observe" => {
                let _ = self.runtime.enqueue(KuroCommand::ToggleObserve);
                GString::from("-> ToggleObserve encolado")
            }
            "reload_data" => {
                let _ = self.runtime.enqueue(KuroCommand::ReloadData);
                GString::from("-> ReloadData encolado")
            }
            "dump_checksum" => {
                let _ = self.runtime.enqueue(KuroCommand::DumpChecksum);
                GString::from("-> DumpChecksum encolado")
            }
            "pause" => {
                let _ = self.runtime.enqueue(KuroCommand::TogglePause);
                GString::from("-> TogglePause encolado")
            }
            "speed" => {
                let spd = parts
                    .get(1)
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(1)
                    .min(5);
                let _ = self.runtime.enqueue(KuroCommand::SetSpeed { speed: spd });
                GString::from(&format!("-> SetSpeed({spd}) encolado"))
            }
            "ping" => {
                let nonce = parts
                    .get(1)
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(1);
                let _ = self.runtime.enqueue(KuroCommand::Ping { nonce });
                GString::from(&format!("-> Ping({nonce}) encolado"))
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
                GString::from(&format!("-> GiveResources(money={money}, material={material})"))
            }
            "fire_event" => {
                let event_id = parts.get(1).copied().unwrap_or("mx_demo_event").to_string();
                let _ = self.runtime.enqueue(KuroCommand::FireEvent {
                    event_id: event_id.clone(),
                });
                GString::from(&format!("-> FireEvent('{event_id}') encolado"))
            }
            "pick" => {
                let u = parts.get(1).and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.5);
                let v = parts.get(2).and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.5);
                let loc = self.pick_location_at_uv(u, v);
                GString::from(&format!("-> pick_location_at_uv({u}, {v}) = {loc}"))
            }
            other => GString::from(&format!("Comando desconocido: '{other}'. Usa 'help'.")),
        }
    }

    #[func]
    fn shutdown_sim(&mut self) {
        self.runtime.shutdown();
    }
}
