# ADR-009: Decoupled `kuro-runtime`, `SimWorkerThread`, Lock-Free `ArcSwap`, and Command Protocol

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [ADR-001](ADR-001-rust-core-godot4-gdext-stack.md), [ADR-002](ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

Running simulation ticks on Godot's main render thread stalls camera movement and UI at Speed 5, while sharing `WorldState` behind a `Mutex`/`RwLock` introduces frame-time jitter and deadlock risk. Furthermore, embedding threading logic inside `kuro-godot` would couple concurrency to Godot 4.

---

## Decision

```mermaid
sequenceDiagram
    participant Client as Presentation Client (Godot 4 / Future Bevy or wgpu)
    participant Bridge as Thin Adapter (kuro-godot ~200 LOC)
    participant RT as kuro-runtime (SimWorkerThread)
    participant Snap as ArcSwap FrameSnapshot

    Client->>Bridge: enqueue_command(MoveCorps / Build / SetSpeed)
    Bridge->>RT: bounded SPSC Channel (non-blocking)
    Note over RT: Drains FIFO commands, validates, runs tick in kuro-core
    RT->>Snap: store(Arc::new(snapshot))
    Client->>Bridge: poll_snapshot_version() each frame
    Bridge->>Snap: load() (lock-free, nanoseconds)
    Snap-->>Client: lut_bytes + corps + top_bar + active_panel_view
```

1. **Dedicated Pure-Rust Crate (`crates/kuro-runtime`):**
   - Owns `SimWorkerThread`, `WorldState` (exclusive single owner — zero locks inside simulation), the bounded SPSC `crossbeam-channel`, `Arc<ArcSwap<FrameSnapshot>>`, and immutable `Arc<MapStaticData>`.
   - Zero dependencies on Godot or any graphics crate.
2. **Command Boundary (`KuroCommand` from `kuro-types`):**
   - Commands from UI, AI, and `F1` debug console drain in FIFO order on clean tick boundaries before advancing `WorldState`.
3. **Lock-Free Snapshot Publication (`FrameSnapshot` from `kuro-types`):**
   - Published atomically via `ArcSwap` (throttled to ~16 ms at Speed 5 to avoid wasted copies).
   - Carries `lut_version` + 3-row `map_lut`, `labels_version`, top-bar metrics, `console_lines`, and pre-computed `active_panel_view` strictly for the open tab reported via `SetUiFocus`.
4. **0% Idle CPU When Paused:**
   - When paused, `SimWorkerThread` blocks on `cmd_rx.recv()`, waking in `< 1 ms` on any command (build, law, ping, debug).
5. **Direct Lock-Free Static Map Reads:**
   - `SimRuntime::pick_location_bp(u_bp, v_bp)` reads `Arc<MapStaticData>` directly from the client thread without ever touching `SimWorkerThread` (OpenVic pattern).

---

## Consequences

- **Positive:** Constant 60–120 FPS UI/camera at any speed, zero tearing, 0% CPU when paused, and full client-engine portability.
- **Negative / Cost:** Snapshot rebuild copies compact presentation vectors (< 150 KB in Mexico MVP, `< 0.05 ms`).
