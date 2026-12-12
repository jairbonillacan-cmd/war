# ADR-001: Rust Simulation Core (`kuro-core` / `kuro-runtime`) + Thin Godot 4 (`gdext`) Adapter

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`NFR-01`, `NFR-02`, `NFR-07`), [ADR-009](ADR-009-lock-free-kuro-runtime-and-command-protocol.md), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

**Total Horizon** is built by 1 solo developer (Devand) working with AI agents and requires:
1. Native simulation speed with zero late-game lag (scaling from Mexico MVP to 15,000-location World `1900–2100+`).
2. Hybrid 3D ↔ 2D map rendering (EU5-style terrain relief blending into a clean 2D cartographic map).
3. Dense but approachable strategy UI built quickly without writing a custom UI toolkit from scratch.
4. High reliability with AI coding agents and full freedom to migrate client engines later.

---

## Options Considered

1. **Rust Pure Simulation + Decoupled `kuro-runtime` + Thin Godot 4.7 (`gdext`) Adapter (CHOSEN):** Native Rust speed and borrow-checker safety for simulation; mature Vulkan/D3D12 3D/2D renderer and plain-text `.tscn`/`.gd`/`.gdshader` UI in Godot 4; client remains 100% swappable.
2. **100% Rust with Bevy 0.20:** Single language, zero FFI, but rapid API churn confuses AI agents, no official visual editor for 3D terrain/UI iteration, and 3x–4x higher effort for dense tables/tooltips.
3. **Custom Engine (`wgpu` or C++23 Vulkan + `RmlUi`):** Maximum hardware control, but 4–6 months spent on 3D lighting, text layout, shadows, and UI boilerplate before shipping gameplay.
4. **Pure GDScript / Classic OOP Unity:** GDScript is 30x–100x too slow for GSG ticks; classic GC-heavy OOP causes cache misses and frame stalls.

---

## Decision

1. **100% Pure Rust Engine (`crates/kuro-types`, `kuro-map`, `kuro-data`, `kuro-core`, `kuro-ai`, `kuro-script`, `kuro-save`, `kuro-runtime`):** Zero Godot dependencies. Fully testable headless via `cargo test` and `kuro-headless`.
2. **Thin Godot 4.7 Adapter (`crates/kuro-godot` + `client-godot/`):**
   - `kuro-godot` depends ONLY on `kuro-types` and `kuro-runtime` (~200–300 LOC). **Forbidden** from importing `kuro-core`, `kuro-map`, or `kuro-ai`.
   - `client-godot/` contains ONLY presentation (3D/2D map shaders, camera, UI `Control` scenes, audio). **Zero gameplay rules in GDScript.**
3. **Canonical `KuroBridge` Contract (`gdext` `0.5.6`, `api-4-7`):**
   - `enqueue_command_json(cmd_json)` + thin typed wrappers (`toggle_pause`, `set_speed`, `set_map_mode`, `exec_debug_command`) pushing non-blockingly into `SimRuntime`.
   - `poll_snapshot_version() -> i64` — lock-free atomic check (`ArcSwap<FrameSnapshot>`).
   - `get_top_bar_dict() -> VarDictionary` and `get_console_lines() -> PackedStringArray`.
   - `get_map_lut_bytes() -> PackedByteArray` — 3-row RGBA8 `Color LUT` uploaded only when `lut_version` changes.
   - `pick_location_at_uv(u, v) -> i32` — O(1) lock-free picking via `kuro-runtime` reading `Arc<MapStaticData>` without blocking `SimWorkerThread` (OpenVic pattern).

---

## Consequences

- **Positive:** Native Rust speed, rapid UI iteration in Godot 4, plain-text AI-friendly scenes, and trivial future migration to Godot 5, Bevy, or custom `wgpu` by replacing only `kuro-godot` + `client-godot/`.
- **Negative / Cost:** Requires building `kuro_godot.dll` via `tools/dev-build.ps1` (~1.7 s incremental rebuilds).
