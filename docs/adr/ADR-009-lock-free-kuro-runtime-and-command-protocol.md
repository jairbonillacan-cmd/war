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
    participant Bridge as Thin Adapter (kuro-godot ~150 LOC)
    participant RT as kuro-runtime (SimWorkerThread)
    participant Snap as ArcSwap FrameSnapshot

    Client->>Bridge: enqueue(SimCommand / RuntimeControl)
    Bridge->>RT: bounded SPSC RuntimeMessage channel
    Note over RT: Drains FIFO messages, fixed-deadline / Speed5 batch ticks in kuro-core
    RT->>Snap: store(Arc::new(snapshot))
    Client->>Bridge: poll_snapshot_version() each frame
    Bridge->>Snap: load() (lock-free, nanoseconds)
    Snap-->>Client: lut_bytes + corps + top_bar + active_panel_view
```

1. **Dedicated Pure-Rust Crate (`crates/kuro-runtime`):**
   - Owns `SimWorkerThread`, pure `WorldState` (exclusive single owner — zero locks inside simulation), `SimSessionState`, immutable `Arc<MapStaticData>`, immutable `Arc<DataCatalog>` (`ArcSwap` on `ReloadData`), the bounded SPSC `RuntimeMessage` channel, `Arc<ArcSwap<FrameSnapshot>>`, and pure-Rust F1 debug console parsing (`parse_debug_command`).
   - Zero dependencies on Godot or any graphics crate.
2. **Typed Command Boundary (`SimCommand` vs. `RuntimeControl` in `kuro-types`):**
   - `SimCommand` carries strictly deterministic gameplay mutations shared by humans and `kuro-ai`; `RuntimeControl` carries local clock, camera/UI focus, observe, reload, checksum, and shutdown controls. Both travel over `RuntimeMessage` in FIFO order.
3. **Lock-Free Cached Snapshot Publication (`FrameSnapshot` from `kuro-types`):**
   - Published atomically via `ArcSwap` with `Arc`-cached `map_lut` (rebuilt only on `lut_version` change) and `console_lines` (rebuilt only on log mutation); `checksum_short` is cached and computed only on startup, `DumpChecksum`, or explicit checkpoints/saves.
   - Carries `lut_version` + 3-row `map_lut`, `labels_version`, top-bar metrics, `console_lines`, and pre-computed `active_panel_view` strictly for the open tab reported via `SetUiFocus`.
4. **0% Idle CPU, Starvation-Free Clock, and Speed 5 Batching:**
   - When paused, `SimWorkerThread` blocks on `cmd_rx.recv()`, waking in `< 1 ms` on any command.
   - Speeds 1–4 wait on a fixed `next_tick_deadline` (`recv_deadline`) so continuous UI commands never starve simulation ticks; Speed 5 batches ticks tightly for a ~14 ms frame budget before publishing a single snapshot.
5. **Direct Lock-Free Static Map Reads:**
   - `SimRuntime::pick_location_bp(u_bp, v_bp)` reads `Arc<MapStaticData>` directly from the client thread without ever touching `SimWorkerThread` (OpenVic pattern).

---

## Consequences

- **Positive:** Constant 60–120 FPS UI/camera at any speed, zero tearing, 0% CPU when paused, and full client-engine portability.
- **Negative / Cost:** Snapshot rebuild copies compact presentation vectors (< 150 KB in Mexico MVP, `< 0.05 ms`).
