# ADR-012: 4-Tier Verification Pyramid, Golden Checksum, Per-Module Benchmarks, and Tooling

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [AGENTS.md](../../AGENTS.md), [PRD.md](../PRD.md) (`NFR-01`, `NFR-03`, `NFR-07`, `NFR-08`), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md), [ADR-014](ADR-014-engineering-philosophy-english-standard-and-ai-workflow.md)

---

## Context

Under Lauren Tan's *"All Code Is Slop Unless Verified"* principle (ADR-014), AI-assisted solo development only scales safely when every claim (bug fix, feature, performance optimization) is backed by fast, automated proof across real execution surfaces.

---

## Decision

All changes MUST pass a single local gate script (`tools/verify.ps1`, target `< 10 s`) implementing 4 verification tiers:

1. **Tier 1 — Static Guardrails & Unit Invariants (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`):**
   - `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]` across all simulation crates (`kuro-types`, `kuro-map`, `kuro-core`, `kuro-ai`, `kuro-script`, `kuro-runtime`).
   - Post-tick invariant tests: no negative population, `Control` within `0..=10_000`, no Corps on impassable tiles, no dangling IDs.
2. **Tier 2 — Golden `BLAKE3` Checksum & Multi-Core Determinism Gate (Factorio FFF #415):**
   - Golden Checksum test locks the exact `BLAKE3` hash of a fixed reference run (`3,650 days` → `f4fa76b329e9f5b5` in Phase 0); any optimization task MUST preserve it bit-for-bit.
   - Multi-core test verifies `RAYON_NUM_THREADS=1 == 2 == 4 == 8` (Phase 1 `T-08`).
   - Save/Load round-trip verifies `run(100d) == run(50d) -> save -> load -> run(50d)` (`T-22`).
3. **Tier 3 — Per-Module Micro-Benchmarks & Headless Stress (`kuro-headless`):**
   - `cargo run -p kuro-headless -- --bench-module <step_day|lut|checksum|...>` prints `p50_ns`, `p99_ns`, and `checksum` to prove optimization speedups quantitatively (ADR-013).
   - 20-year AI observer run (`T-21`) and 150-year endless stress test (`T-22`, `1900 → 2050+`) verify zero panics, zero numeric overflow, and flat tick time.
4. **Tier 4 — Real Godot 4.7 Headless Execution Surface:**
   - `phase0_smoke.gd` verifies live `kuro_godot.dll` loading, `SimRuntime` clock advance, O(1) `pick_location_at_uv`, 3-row `Color LUT`, and `F1` commands.
   - `Godot --headless --path client-godot --quit-after 10` verifies clean `main.tscn` boot (`UiStore` + HUD + `DebugConsole`) with **zero GDScript errors** and exit code `0`.

---

## Progressive Rollout (`v0.1` → `v0.2`)

- **Lean MVP `v0.1`:** Full `tools/verify.ps1` pipeline (Tiers 1–4) + `F1` Debug Console active from Phase 0.
- **`v0.2`:** Add automated CSV/JSON balance regression reporting (`kuro-headless --audit`) and optional `--features tracy` flamegraph profiling.
