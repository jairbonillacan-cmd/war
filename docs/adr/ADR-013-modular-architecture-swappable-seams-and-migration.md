# ADR-013: True Zero-Cost Modularity, 5 Swappable Seams, Crate DAG, and Safe AI Optimization

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [ADR-001](ADR-001-rust-core-godot4-gdext-stack.md), [ADR-002](ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-009](ADR-009-lock-free-kuro-runtime-and-command-protocol.md), [ADR-014](ADR-014-engineering-philosophy-english-standard-and-ai-workflow.md)

---

## Context

Kuro Engine must satisfy two long-term pressures simultaneously:
1. **Future Technology Migration Without Engine Rewrites:** Over a multi-year lifetime (`1900–2100+`, Mexico MVP to World `v1.0`), Devand may swap Godot 4 for Godot 5, Bevy, or a custom `wgpu` renderer; replace A\* with HPA\* / Contraction Hierarchies; replace AI heuristics; or evolve save codecs and scripting runtimes.
2. **Safe Single-Module AI Refactoring and Optimization:** Working as 1 developer with AI agents requires hard compiler-enforced boundaries so an agent optimizing `logistics.rs` cannot accidentally mutate `politics` state, break the ABI, or smuggle hidden cheats into `kuro-ai`.

At the same time, naive OOP modularity (`Box<dyn Trait>` everywhere, dependency injection frameworks, speculative micro-crates) destroys CPU cache locality, slows compilation, and increases reader load.

---

## Options Considered

### Option 1: Strict Acyclic Crate DAG + Stable `kuro-types` ABI + Decoupled `kuro-runtime` + Zero-Cost Split Borrow Views (CHOSEN)
- **Pros:** Enforces migration seams and AI safety strictly at compile time with **zero runtime cost** (no vtables, no heap boxing, full monomorphization and cache locality).
- **Contras:** Requires explicit View structs inside `kuro-core` and discipline not to leak dependencies across crate walls.

### Option 2: Monolithic Simulation Crate (`kuro-engine`) Coupled to `gdext`
- **Pros:** Fewer `Cargo.toml` manifests initially.
- **Contras:** Presentation and simulation tangle rapidly; AI agents freely mutate arbitrary fields across systems; migrating away from Godot 4 requires disentangling threading and snapshots.

### Option 3: Trait-Object Plugin Architecture (`Box<dyn System>`, `Box<dyn UnitBehavior>`)
- **Pros:** Familiar OOP extensibility.
- **Contras:** Destroys SoA cache locality, prevents SIMD auto-vectorization, adds dynamic dispatch overhead in hot loops, and bloats reader load.

---

## Decision

### 1. Strict Acyclic Crate DAG and Stable ABI (`kuro-types`)

```mermaid
flowchart BT
    TYPES["kuro-types\n(Stable ABI: IDs, Fx64, SimDate,\nSimCommand, RuntimeControl, FrameSnapshot)"]
    MAP["kuro-map\n(CSR Graph, Pathfinding, Picking)"] --> TYPES
    DATA["kuro-data\n(.ron Loader & Validator)"] --> TYPES
    SCRIPT["kuro-script\n(Bytecode Triggers & Events)"] --> TYPES
    CORE["kuro-core\n(Pure Sync SoA + Split Borrow Views)"] --> TYPES
    CORE --> MAP
    CORE --> DATA
    AI["kuro-ai\n(Read-Only: &WorldState -> Vec<SimCommand>)"] --> TYPES
    AI --> CORE
    SAVE["kuro-save\n(Atomic .kurosave Container)"] --> TYPES
    SAVE --> CORE
    RT["kuro-runtime\n(SimWorker + SPSC + ArcSwap + DataCatalog)"] --> TYPES
    RT --> MAP
    RT --> DATA
    RT --> CORE
    GODOT["kuro-godot\n(Thin ~150 LOC Adapter: KuroBridge)"] --> TYPES
    GODOT --> RT
    HEAD["kuro-headless\n(Benchmarks + Golden Checksum CLI)"] --> TYPES
    HEAD --> MAP
    HEAD --> CORE
```

- **`kuro-types` is the stable ABI:** Contains dense IDs, `Fx64`, `SimDate`, `SimSpeed`, `MapMode`, `UiTab`, `SimCommand`, `RuntimeControl`, `RuntimeMessage`, and `FrameSnapshot`. **Hard rule:** internal optimization tasks MUST NOT modify `kuro-types`.
- **Decoupled `kuro-runtime`:** Owns `SimWorkerThread`, the bounded SPSC `RuntimeMessage` channel, lock-free `ArcSwap<FrameSnapshot>`, shared immutable `Arc<MapStaticData>`, immutable `Arc<DataCatalog>`, and F1 console command parsing with **ZERO Godot dependencies**.
- **Thin `kuro-godot` adapter:** Depends ONLY on `kuro-types` and `kuro-runtime` (~120–150 LOC). **Forbidden** from importing `kuro-core`, `kuro-map`, `kuro-ai`, `kuro-data`, `kuro-script`, or `kuro-save` (automatically enforced by `tools/verify.ps1`). Swapping Godot later touches ONLY a new adapter crate (`kuro-bevy` / `kuro-wgpu` / `kuro-godot5`).

### 2. `kuro-ai` as a Pure Read-Only Actor
- `kuro-ai` receives `&WorldState` (never `&mut WorldState`) and returns ONLY `Vec<SimCommand>` (type-impossible to emit `RuntimeControl`s like `Shutdown`, `SetSpeed`, or `SetMapMode`).
- AI commands pass through the exact same `apply_sim_command` validation pipeline as human player commands, structurally guaranteeing zero hidden cheating, zero state corruption, and trivial AI replacement.

### 3. Zero-Cost Internal Modularity via Split Borrow Table Views
Inside `kuro-core`, subsystem functions (`combat.rs`, `logistics.rs`, `economy.rs`, `politics.rs`, `weapons.rs`) do NOT take `&mut WorldState`. They take explicit, zero-cost Split Borrow View structs pointing only to their permitted SoA columns:

```rust
/// Zero-cost split borrow: compiles to raw pointers, zero vtable or heap overhead.
pub struct LogisticsView<'a> {
    pub loc_owner: &'a [NationId],          // read-only
    pub loc_infra: &'a [u8],                // read-only
    pub loc_supply: &'a mut [i32],          // write-only target column
    pub dirty_supply: &'a mut [bool],       // sleep-state dirty flags
}

pub fn step_logistics(map: &MapStaticData, view: &mut LogisticsView<'_>) {
    // Compiler physically forbids mutating politics, diplomacy, or combat tables here.
}
```

### 4. The 5 Swappable Seams vs. Forbidden False Modularity

| # | Swappable Seam | Hard Boundary | Future Migration Path |
| :-: | :--- | :--- | :--- |
| **1** | **Presentation / Client** | `kuro-runtime` (`RuntimeMessage` / `FrameSnapshot`) | Godot 4 → Godot 5, Bevy, or custom `wgpu` with zero sim changes. |
| **2** | **AI Engine** | `kuro-ai`: `(&WorldState) -> Vec<SimCommand>` | 2-tier Utility AI → 3-tier Theater/Influence AI or pluggable bots. |
| **3** | **Spatial / Graph Engine** | `kuro-map`: CSR path & supply query API | A\* (`v0.1`) → HPA\* / Contraction Hierarchies (`v1.0`). |
| **4** | **Persistence Codec** | `kuro-save`: `.kurosave` versioned container | `postcard + zstd` → alternative codec/format behind header version. |
| **5** | **Scripting & Content** | `kuro-script` / `kuro-data`: narrow eval contract | `.ron` + Bytecode (`v0.1`) → optional Luau / WASM (`v0.2+`). |

**Forbidden False Modularity:**
- NO `Box<dyn Trait>` per unit, weapon, building, event, or combat modifier.
- NO dependency injection containers or trait-heavy generic indirection.
- NO premature micro-crates beyond the 10-crate workspace DAG.

### 5. Safe AI Single-Module Optimization Protocol
1. Record baseline `p50_ns`, `p99_ns`, and `checksum` via `cargo run -p kuro-headless -- --bench-module <target>`.
2. Confirm `cargo test --workspace` and the Golden `BLAKE3` Checksum test pass.
3. Edit ONLY the target module/crate (zero edits to `kuro-types` or unrelated crates).
4. Re-run benchmark + `tools/verify.ps1`: prove **bit-identical `BLAKE3` checksum** and measurable speedup.

---

## Consequences

- **Positive:** Any of the 5 major technology seams can be migrated independently; AI agents can optimize individual modules aggressively without risking silent cross-system corruption.
- **Negative / Cost:** Adding a new column to `WorldState` that a subsystem needs requires adding that slice field explicitly to its Split Borrow View struct (a deliberate 2-line friction that acts as a design review checkpoint).
