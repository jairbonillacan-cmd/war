# ADR-009: Concurrencia, Hilo de Simulación, Doble Buffer Lock-Free y Protocolo de Comandos (`KuroBridge`)

- **Estado:** Aceptado
- **Fecha:** 2026-12-12
- **Proyecto / Estudio / Motor:** Total Horizon · Devand · Kuro Engine
- **Relacionado con:** [ADR-001](ADR-001-stack-rust-core-godot4-gdext.md), [ADR-002](ADR-002-motor-dod-soa-y-determinismo-fx64.md), [PRD.md](../PRD.md) (`NFR-01`, `NFR-02`)

---

## Contexto

**Kuro Engine** separa la simulación (`crates/kuro-core` en Rust) de la presentación (`client-godot/` en Godot 4). Sin un contrato de concurrencia explícito entre el hilo principal de Godot (60–120 FPS) y el motor de simulación (que corre hasta Velocidad 5), aparecen tres fallos clásicos:
1. Congelamientos de cámara/UI si la simulación corre dentro de `_process()` en el hilo principal.
2. Bloqueos por `Mutex<WorldState>` cuando Godot lee datos mientras Rust está ejecutando un tick mensual o IA.
3. Condiciones de carrera cuando el jugador da una orden de movimiento justo mientras avanza el día.

---

## Opciones Consideradas

### Opción 1: `SimWorkerThread` Dueño Exclusivo + Canal de Comandos + `ArcSwap<FrameSnapshot>` Lock-Free (ELEGIDA)
- **Pros:** Cero `Mutex` en lecturas de render/UI; Godot lee el último estado consistente en nanosegundos a 120 FPS aunque Velocidad 5 esté saturando el hilo de simulación; comandos aplicados únicamente en fronteras limpias de tick (determinismo total).
- **Contras:** El `FrameSnapshot` se clona/reconstruye en formato compacto al terminar cada lote de ticks (en MVP México pesa < 150 KB → < 0.05 ms).

### Opción 2: `Arc<RwLock<WorldState>>` compartido entre Godot y Rust
- **Pros:** Menos estructuras intermedias.
- **Contras:** Cada frame de Godot compite por el lock contra el hilo de simulación; al escalar al mapa mundial introduce micro-tirones visibles en la cámara y riesgo de *deadlocks* en consultas complejas de UI.

### Opción 3: Ejecutar ticks síncronos en `_physics_process()` del hilo principal de Godot
- **Pros:** Trivial en prototipos diminutos.
- **Contras:** En Velocidad 5 o en ticks mensuales con IA, congela los FPS y rompe el principio de fluidez constante (`NFR-02`).

---

## Decisión

```mermaid
sequenceDiagram
    participant UI as Godot Main Thread (60-120 FPS)
    participant BR as KuroBridge (gdext)
    participant SIM as SimWorkerThread (Rust)
    participant SNAP as ArcSwap FrameSnapshot

    UI->>BR: enqueue_command(MoveCorps / Build / SetLaw)
    BR->>SIM: bounded SPSC Channel (non-blocking)
    Note over SIM: Al iniciar cada tick: drena comandos FIFO, valida y ejecuta tick determinista
    SIM->>SNAP: store(Arc::new(nuevo_snapshot))
    UI->>BR: poll_frame_snapshot() cada _process()
    BR->>SNAP: load() (lock-free, nanosegundos)
    SNAP-->>UI: dirty_lut_ver + lut_bytes + corps_pos + top_bar + active_ui_view
```

1. **Propiedad Exclusiva (`Single Owner`):** `WorldState` vive exclusivamente dentro de `SimWorkerThread`. Ningún otro hilo toca jamás una referencia mutable a `WorldState`.
2. **Protocolo de Comandos (`KuroCommand`):**
   - Toda acción del jugador (mover Cuerpo, diseñar arma, aprobar ley, elegir opción de evento, cambiar velocidad, guardar partida) se serializa como enum `KuroCommand` y se envía por un canal SPSC (`crossbeam-channel`).
   - `SimWorkerThread` drena y valida todos los comandos **antes** de avanzar el siguiente tick, registrándolos con su `tick_id` (base directa para replays y futuro Lockstep).
3. **Publicación Lock-Free (`ArcSwap<FrameSnapshot>`):**
   - Tras completar un tick (o lote de ticks en Velocidad 5, limitado a publicar al menos cada ~16 ms para no desperdiciar copias), `SimWorkerThread` construye un `FrameSnapshot` ligero e inmutable que contiene:
     - `tick_date`, `speed`, `paused`, `checksum_preview`.
     - `lut_version: u64` + `map_lut: Vec<u8>` (3 filas RGBA8: primario, secundario, resaltado; solo se regenera si `dirty_map == true` o cambió el `map_mode`).
     - `labels_version: u64` + `map_labels: Vec<MapLabelItem>` (solo se regenera al cambiar propiedad territorial, evitando costes de texto por frame).
     - `corps_render: Vec<CorpsRenderItem>` (posición, facción, tipo, combate, progreso de movimiento para interpolación visual suave en Godot).
     - `frontlines_edges: Vec<FrontlineEdge>` (solo si cambiaron fronteras o guerras).
     - `top_bar: TopBarMetrics` (presupuesto, material, manpower, estabilidad, poder político, alertas).
     - `active_panel_view: UiViewPayload` (datos pre-calculados **únicamente** para la pestaña y entidad seleccionada que Godot informó mediante `SetUiFocus { tab, selected_location, selected_state, selected_corps }`).
4. **Lectura Estática Directa sin Locks (`Arc<MapStaticData>`):**
   - `KuroBridge` mantiene una referencia inmutable `Arc<MapStaticData>` (compartida con `SimWorkerThread`) para responder `pick_location_at_uv(u, v) -> i32` y consultas de terreno estático directamente desde el hilo de Godot en **nanosegundos** sin esperar al worker (patrón *OpenVicProject*).
5. **Control de Ritmo y Pausa Real:**
   - En `Paused`, `SimWorkerThread` espera eventos en el canal con consumo de **0% CPU**, despertándose al instante si el jugador construye algo, cambia de modo de mapa o selecciona un Estado para regenerar el `FrameSnapshot` inmediatamente (< 0.1 ms).

---

## Consecuencias

- **Positivas:**
  - Cámara y UI garantizadas a 60–120 FPS constantes sin importar la velocidad del reloj ni la complejidad del tick.
  - Cero bloqueos, cero *tearing* visual (Godot siempre ve una fotografía coherente de un mismo día) y cero consumo de CPU en pausa.
- **Negativas / Costos:**
  - Las órdenes del jugador tienen una latencia imperceptible de 1 entrega de snapshot (~1–4 ms en pausa; hasta 16 ms en Velocidad 5); la UI puede mostrar feedback sonoro/visual inmediato (ej. flecha de orden en el mapa) al enviar el comando.
