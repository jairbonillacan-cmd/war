# ADR-002: Data-Oriented SoA Simulation, `Fx64` Fixed-Point, and Multi-Core Determinism

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`NFR-01`, `NFR-03`, `NFR-05`), [ADR-012](ADR-012-testing-benchmarking-golden-checksum-and-tooling.md), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

Legacy GSG engines (HOI4 Clausewitz, Victoria 3, late-game EU5) degrade severely over long campaigns due to heap pointer chasing (cache misses), serial tick dependencies, floating-point drift across CPUs, and numeric overflow on multi-century timelines.

---

## Options Considered

1. **Flat SoA Tables + Dense Newtype IDs + `Fx64` + Deterministic `rayon` Scatter + Sleep States (CHOSEN):** High L1/L2/L3 cache density (< 1 MB hot state in Mexico MVP; < 30 MB in World `v1.0`), bit-exact determinism across any core count, and overflow-safe `1900 → ∞` math.
2. **Generic ECS (`hecs` / `bevy_ecs`) inside `kuro-core`:** Poor ergonomic fit for dense GSG relational joins (`Corps → Location → State → Nation ↔ Ally`) and risks archetype fragmentation.
3. **Standard OOP (`Vec<Struct>` AoS + `f64`):** Wastes cache lines on cold fields and breaks cross-CPU determinism.

---

## Decision

1. **Hot / Warm / Cold SoA Layout (Project Alice / Mike Acton / Richard Fabian):**
   - Dense newtype IDs (`LocationId(u32)`, `StateId(u16)`, `MacroRegionId(u8)`, `NationId(u16)`, `CorpsId(u32)`).
   - **Hot (daily):** `LocationHot` (`owner`, `controller`, `supply`, `control_bp`), `CorpsHot`, and `ActiveCombatTable` (existence-based compact `Vec` using `swap_remove`).
   - **Warm (monthly / low churn):** `StateTable`, `NationTable`, and cached `NationModifiers`/`StateModifiers` guarded by `dirty_modifiers` bitsets (Victoria 3 DD #76).
   - **Cold (immutable):** `Arc<MapStaticData>` (`MapGraphCsr`, `map_ids.r16ui`, `heightmap`) shared lock-free with `kuro-runtime`.
   - **Explicit DOD Bans in Hot Loops:** No generic ECS, no `Box<dyn Trait>`, no `std::collections::HashMap`, no `f32`/`f64`, and no manual `std::arch` software prefetching in `v0.1`.
2. **Saturating Fixed-Point Arithmetic (`Fx64`):**
   - `pub struct Fx64(pub i64)` with `SCALE = 10_000` (4 decimal places) and saturating operations. Enforced via `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]`.
3. **Progressive Multi-Rate Tick Scheduler:**
   - **Lean MVP `v0.1`:** *Daily* (active movement, `ActiveCombatTable`, production, EU5 capital auto-capture, dirty-region supply), *Monthly* (3 resources, manpower, construction, Control, tech, events, AI strategy), *Annual* (autosave, era checks).
   - **`v0.2+`:** Adds *Weekly* cadence for multi-market trade and Cabinet actions.
4. **Sleep States, `PAR_THRESHOLD`, and Allocator:**
   - Active lists skip idle/peaceful regions at zero daily cost (Factorio pattern).
   - `const PAR_THRESHOLD: usize = 256` gates `rayon` Gather-Compute-Scatter parallelism so small maps avoid fork-join overhead (forced to `1` in multi-core determinism tests: `RAYON_NUM_THREADS=1 == 2 == 4 == 8`, Factorio FFF #415).
   - `mimalloc` is enabled as `#[global_allocator]` in standalone executables (`kuro-headless`, `tools/map-compiler`), and **explicitly forbidden** inside reloadable Windows `cdylib` `kuro-godot` (prevents `0xC0000005` on Godot Editor DLL unload — durable constraint per ADR-014).

---

## Consequences

- **Positive:** `< 0.20 ms/day` in Mexico MVP (`v0.1`) and `< 1.5 ms/day` at World scale (`v1.0`); bit-exact `BLAKE3` determinism enables replays, Golden Checksum tests, and future Lockstep multiplayer.
- **Negative / Cost:** Requires explicit Split Borrow Views and `Fx64` math across simulation crates (enforced automatically by Rust + Clippy).
