# AGENTS.md — Engineering Rulebook for Total Horizon (Devand · Kuro Engine)

Every AI agent and contributor operating in `war` MUST follow these rules. Violations fail review and CI.

---

## 1. Mandatory 100% English Engineering Standard (ADR-014)

- **ALL repository engineering artifacts MUST be concise, declarative English:** Rust source, GDScript, shaders, PowerShell/shell tools, identifiers, comments, tests, `.ron` keys/schemas, commit messages, PRs, and documentation (`README.md`, `AGENTS.md`, `docs/**`).
- **Player-facing strings only** belong in localized content tables (`data/localization/es/` and `data/localization/en/`). Never hardcode Spanish or untranslated gameplay copy inside Rust, GDScript, or `.tscn` files once localization loads in Phase 2+.
- Write crisp, direct prose. Zero AI filler, zero hype, zero redundant summaries.

---

## 2. Core Engineering Philosophy (Lauren Tan / `@poteto` Mode — ADR-014)

1. **Trust First, Then Parallelize ("Michelin Kitchen"):** Devand sets strict architectural constraints. Agents earn autonomy ONLY where hard automated verification gates exist (`tools/verify.ps1`, Golden `BLAKE3` Checksum, Clippy `#![deny(...)]`, crate dependency walls).
2. **All Code Is Slop Unless Verified (Evidence Before Confidence):** Compiling or passing type checks is NOT proof.
   - **Bug fixes:** Reproduce the failure with a failing test FIRST, then fix, then prove the test passes.
   - **Features and optimizations:** Prove behavior on real execution surfaces (`cargo test`, `kuro-headless`, Golden `BLAKE3` Checksum, and live Godot 4.7 headless smoke/boot tests).
3. **Domain Modeling First & Types as Guardrails:** Define newtype IDs, fixed-point types, and disjoint Split Borrow View structs BEFORE writing logic so invalid states and cross-module mutations fail to compile.
4. **Turn Corrections into Durable Constraints:** If a mistake happens once, encode its prevention permanently into types, Clippy `#![deny(...)]` lints, crate walls, invariant tests, or this file. Never rely on "remembering next time."
5. **Subtract Before You Add & Redesign from First Principles:** Delete bloat, dead paths, duplicate docs, and speculative abstractions before adding code. Fix root causes, not symptoms.
6. **Pragmatic Simplicity & Minimize Reader Load:** Prefer boring, direct loops over generic trait gymnastics. Keep modules focused (`< 400–500 LOC`), diffs small, and scope locked to Lean MVP `v0.1` (5 Phases · 22 Tasks).

---

## 3. Strict Acyclic Crate DAG & Forbidden Imports (ADR-013)

```mermaid
flowchart BT
    TYPES["kuro-types\n(Stable ABI — Leaf)"]
    MAP["kuro-map"] --> TYPES
    DATA["kuro-data"] --> TYPES
    SCRIPT["kuro-script"] --> TYPES
    CORE["kuro-core\n(SoA + Split Borrow Views)"] --> TYPES
    CORE --> MAP
    CORE --> DATA
    AI["kuro-ai\n(Read-Only: &WorldState -> Vec<SimCommand>)"] --> TYPES
    AI --> CORE
    SAVE["kuro-save"] --> TYPES
    SAVE --> CORE
    RT["kuro-runtime\n(SimWorker + ArcSwap + MapStaticData + DataCatalog)"] --> TYPES
    RT --> MAP
    RT --> DATA
    RT --> CORE
    GODOT["kuro-godot\n(Thin gdext Adapter)"] --> TYPES
    GODOT --> RT
    HEAD["kuro-headless\n(Benchmarks + Golden Checksum CLI)"] --> TYPES
    HEAD --> MAP
    HEAD --> CORE
```

### Hard Dependency Walls
- **`kuro-types` is the stable ABI.** An internal optimization or refactor task MUST NOT modify `kuro-types`.
- **`kuro-core`, `kuro-map`, `kuro-ai`, `kuro-script`, `kuro-types`, `kuro-runtime` MUST NEVER depend on `godot`** or any graphics/UI crate.
- **`kuro-godot` MUST NEVER depend on `kuro-core`, `kuro-map`, `kuro-ai`, `kuro-data`, `kuro-script`, or `kuro-save` directly.** It communicates exclusively through `kuro-runtime` + `kuro-types` (enforced automatically by `tools/verify.ps1`).
- **`kuro-ai` MUST NEVER receive `&mut WorldState`.** It reads `&WorldState` and emits ONLY validated `SimCommand`s (type-impossible to emit `RuntimeControl`s like `Shutdown` or `SetSpeed`).
- **Simulation crate compiler guardrails:**
  - `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]` in `kuro-types`, `kuro-map`, `kuro-data`, `kuro-core`, `kuro-ai`, `kuro-script`, `kuro-save`, `kuro-runtime`.
  - No `std::collections::HashMap` in simulation crates (use flat `Vec<T>` indexed by dense ID or `BTreeMap`).
  - Never put `#[global_allocator] static GLOBAL: MiMalloc` inside reloadable `cdylib` `kuro-godot` (Windows `FreeLibrary` crash `0xC0000005`; use `MiMalloc` only in standalone executables like `kuro-headless`).
- **Zero-Cost Internal Modularity in `kuro-core`:** Pass narrow Split Borrow View structs (`CombatView<'a>`, `LogisticsView<'a>`, `EconomyTickView<'a>`, `ModifierCacheView<'a>`) to subsystem functions instead of `&mut WorldState`.
- **Forbidden False Modularity:** NO `Box<dyn Trait>` per unit/weapon/building/formula, NO DI frameworks, NO ECS inside `kuro-core`, NO manual `std::arch` SIMD or software prefetching in `v0.1`.

---

## 4. Verification Commands (Mandatory Gate Before Every Commit)

```powershell
# Rebuild GDExtension DLL when kuro-godot / kuro-runtime / kuro-core changes
powershell -ExecutionPolicy Bypass -File tools\dev-build.ps1

# Full verification gate (fmt, DAG & HashMap gates, clippy -D warnings, cargo test, 10-yr headless, step_day bench, Godot 4.7 smoke + main.tscn boot)
powershell -ExecutionPolicy Bypass -File tools\verify.ps1

# Per-module micro-benchmark (step_day | lut | checksum)
cargo run -p kuro-headless -- --bench-module step_day
```

Do NOT report a task complete until `tools/verify.ps1` exits `0`.

---

## 5. Safe AI Single-Module Optimization Protocol (ADR-013)

When optimizing any simulation module or algorithm:
1. **Measure baseline:** Run `cargo run -p kuro-headless -- --bench-module <target>` and record `p50_ns`, `p99_ns`, and `checksum`.
2. **Lock correctness:** Run `cargo test --workspace` and verify the Golden `BLAKE3` Checksum test passes.
3. **Isolate edits:** Touch ONLY the target module/crate. Zero edits to `kuro-types`, zero cross-module scope creep.
4. **Prove improvement:** Re-run the micro-benchmark and `tools/verify.ps1`. Confirm **bit-identical `BLAKE3` checksum**, measurable `ns/tick` reduction, and clean diff with low reader load.

### Copy-Paste Prompt Template for Surgical AI Tasks

```text
Task: Optimize <module_path> inside <crate_name>.
Constraints:
- Follow AGENTS.md strictly (100% English, no floats/HashMap/unwrap, no dyn Trait).
- Allowed files to edit: ONLY <exact_file_list>. Do NOT touch kuro-types or unrelated crates.
- Keep module under 450 LOC with clear, direct code (minimize reader load).
Verification required before finishing:
1. Capture baseline: `cargo run -p kuro-headless -- --bench-module <target>`
2. Apply isolated change using Split Borrow Views only.
3. Prove bit-identical BLAKE3 checksum + lower p50/p99 ns + `tools/verify.ps1` exiting 0.
4. Report before/after numbers and exact diff summary.
```
