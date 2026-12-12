# Architecture Decision Records (ADRs) — Total Horizon / Kuro Engine

**Studio:** Devand · **Game:** Total Horizon · **Engine:** Kuro Engine  
Each ADR states both the target architecture and its progressive rollout (`v0.1` Lean MVP base → `v0.2`/`v0.3` → `v1.0+`) so zero code is rewritten as scope grows.

| ID | Title | Status | Rollout (`v0.1` Base → Evolution) |
| :-: | :--- | :-: | :--- |
| **[ADR-001](ADR-001-rust-core-godot4-gdext-stack.md)** | Rust Core (`kuro-core`/`kuro-runtime`) + Thin Godot 4 (`gdext`) Adapter | Accepted | **Complete in `v0.1`** |
| **[ADR-002](ADR-002-dod-soa-simulation-and-fx64-determinism.md)** | Data-Oriented SoA Simulation, `Fx64` Fixed-Point, and Determinism | Accepted | **Complete in `v0.1`** |
| **[ADR-003](ADR-003-eu5-inspired-mexico-map-hierarchy.md)** | 4-Tier EU5-Inspired Map Hierarchy for Mexico (Voronoi + Lloyd) | Accepted | **`v0.1` (~80 land locs)** → `v0.2` (~195 + sea) → `v1.0` (World) |
| **[ADR-004](ADR-004-hybrid-3d-2d-godot4-map-rendering.md)** | Hybrid 3D ↔ 2D Godot 4 Map Rendering (2-Texture LUT + SDF/JFA) | Accepted | **`v0.1` (3D↔2D + LUT + SDF + 3 modes)** → `v0.3` (JFA + 3D models) |
| **[ADR-005](ADR-005-operational-corps-and-weapon-designer.md)** | Operational Corps, Simple Weapon Designer, and Anti-Bloat Stockpile | Accepted | **`v0.1` (3 land families + 3 axes)** → `v0.2/v0.3` (6 families + modules) |
| **[ADR-006](ADR-006-data-driven-events-and-post-2100-extensibility.md)** | Data-Driven Event Engine (`.ron` + Bytecode) and `1900 → ∞` Extensibility | Accepted | **`v0.1` (Bytecode + 18 MX events)** → `v0.2` (100+ events + Luau) |
| **[ADR-007](ADR-007-off-map-geopolitical-actors-in-mvp.md)** | International Politics in Mexico MVP via Promotable Off-Map Actors | Accepted | **`v0.1` (1 External Market)** → `v0.2` (5 Powers) → `v1.0` (On-Map) |
| **[ADR-008](ADR-008-read-only-utility-ai-and-solo-dev-workflow.md)** | Pure Read-Only Utility AI (Dave Mark) and Solo-Dev AI Workflow | Accepted | **`v0.1` (2-tier Utility AI)** → `v0.2` (3-tier + Influence Maps) |
| **[ADR-009](ADR-009-lock-free-kuro-runtime-and-command-protocol.md)** | Decoupled `kuro-runtime`, `SimWorkerThread`, and Lock-Free `ArcSwap` | Accepted | **Complete in `v0.1`** |
| **[ADR-010](ADR-010-versioned-binary-saves-and-timelapse.md)** | Atomic Versioned Binary Saves (`.kurosave`) and Timelapse Log | Accepted | **`v0.1` (Atomic save/load + autosave)** → `v0.3` (Migrators + Timelapse) |
| **[ADR-011](ADR-011-reactive-godot4-ui-and-localization.md)** | Unidirectional Reactive Godot 4 UI (`UiStore`) and Localization | Accepted | **`v0.1` (4 tabs + `F1` console)** → `v0.2/v0.3` (6 tabs + Fluent `.ftl`) |
| **[ADR-012](ADR-012-testing-benchmarking-golden-checksum-and-tooling.md)** | 4-Tier Verification Pyramid, Golden Checksum, Benchmarks, and `F1` Tools | Accepted | **`v0.1` (Verify + `1==2==4==8` + Bench)** → `v0.2` (Balance CI + `tracy`) |
| **[ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)** | True Zero-Cost Modularity, 5 Swappable Seams, Crate DAG, and AI Safety | Accepted | **Complete in `v0.1`** |
| **[ADR-014](ADR-014-engineering-philosophy-english-standard-and-ai-workflow.md)** | Lauren Tan (`@poteto`) Philosophy, 100% English Standard, and `AGENTS.md` | Accepted | **Complete in `v0.1`** |
