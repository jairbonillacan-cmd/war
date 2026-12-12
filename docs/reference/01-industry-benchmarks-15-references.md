# Industry Benchmark Analysis: 15 Grand Strategy & Simulation References

**Studio:** Devand · **Game:** Total Horizon · **Engine:** Kuro Engine  
**Purpose:** Contrast 15 real-world engine, map-rendering, DOD/SoA, and Grand Strategy design benchmarks directly against Kuro Engine's architecture (`kuro-types`, `kuro-core`, `kuro-runtime`, `kuro-godot`, `kuro-ai`, `kuro-map`) to lock in high-leverage techniques and reject over-engineering.

---

## Tier S — Core Engine Architecture, DOD/SoA, Map Shaders, and Multi-Threading

### 1. OpenVicProject (`OpenVicProject/OpenVic` & `OpenVic-Simulation`)
- **What Works:** Proves Godot 4 + native GDExtension works cleanly for Paradox-style Grand Strategy. Strict separation between simulation library and Godot client; O(1) UV lookup on a province ID texture for map picking instead of per-polygon raycasting or `CollisionShape3D`.
- **What to Avoid:** Years of parser/compatibility complexity spent mirroring Victoria 2's legacy Clausewitz script files, quirks, and C++ glue macros.
- **Kuro Engine Implementation:** Go one step cleaner than OpenVic. `kuro-runtime` owns the simulation thread, SPSC command queue, `ArcSwap<FrameSnapshot>`, and `MapStaticData::pick_location_bp` with **zero Godot dependencies** ([ADR-009](../adr/ADR-009-lock-free-kuro-runtime-and-command-protocol.md), [ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)). `kuro-godot` stays a thin ~200 LOC adapter (`gdext`). Data uses clean native `.ron` files ([ADR-006](../adr/ADR-006-data-driven-events-and-post-2100-extensibility.md)).

### 2. Project Alice (`schombert/Project-Alice`)
- **What Works:** Gold standard for DOD/SoA/SIMD in Grand Strategy — runs orders of magnitude faster than Clausewitz by storing simulation state in flat contiguous arrays (`Vec<T>`) indexed by dense integer IDs, keeping hot loops cache-resident and branch-light.
- **What to Avoid:** Building a custom C++ schema code-generator (`dcon`) and custom OpenGL/UI engine from scratch — high maintenance cost for a solo developer.
- **Kuro Engine Implementation:** Native Rust SoA tables (`LocationTables`, `NationTables`, `CorpsTables`) indexed by zero-cost `#[repr(transparent)]` newtype IDs (`LocationId(u32)`, `NationId(u16)`, `CorpsId(u32)`), plus Split Borrow Table Views so each subsystem borrows only the exact columns it reads or mutates ([ADR-002](../adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)). Rely on Godot 4 for rendering/UI and Rust LLVM auto-vectorization before manual SIMD.

### 3. Paradox + Intel: *Imperator: Rome* (Jomini Gradient Borders)
- **What Works:** Decouples static geometry (`ID Map`, `R8G8` 16-bit location ID) from dynamic political ownership via a tiny 1D/2D `Color LUT` texture (`RGBA8`, 3 rows: `Primary`, `Secondary` occupation stripe, `Highlight` selection/hover). Updating map ownership uploads only a ~1 KB LUT buffer per dirty frame instead of redrawing map textures. Gradient borders use Unsigned Distance Fields (UDF) updated incrementally via Jump Flooding Algorithm (JFA) on dirty bounding rectangles to eliminate frame-time micro-stutters.
- **What to Avoid:** Running full-map JFA compute dispatches on every province flip in `v0.1`, which adds early shader debugging overhead when ~80 Mexico locations fit trivial precomputed SDF borders.
- **Kuro Engine Implementation:** Ship the exact 2-texture indirection (`ID Map` + 3-row `Color LUT` built in `kuro-core`) and precomputed `Border SDF` in `v0.1` ([ADR-004](../adr/ADR-004-hybrid-3d-2d-godot4-map-rendering.md)). Add Compute-Shader Dirty-Region JFA in `v0.3` when scaling toward ~195+ dynamic borders and world scale.

### 4. Victoria 3 Dev Diary #76 (*Performance*) & Mathieu Ropert (CppCon / ACCU)
- **What Works:**
  - Cached modifier DAG with dirty flags (recompute a nation's total modifiers only when a law, tech, or event changes — never inside the daily tick).
  - Replacing the system allocator with `mimalloc` yielded ~4% end-to-end speedup for free (applied to standalone executables like `kuro-headless`, NEVER inside Windows `cdylib` DLLs — see [ADR-002](../adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md)).
  - Aggressive pop/bucket merging to cap entity cardinality.
  - Unexpected bottlenecks are often **not** combat math: dynamic map text layout, 3D city/unit draw-call explosions, and UI tree reflows dominate late-game frame time.
- **What to Avoid:** Inheriting Clausewitz's serial board-game mutation model (mutating global state inside arbitrary event triggers) and unbounded pop fragmentation.
- **Kuro Engine Implementation:** Dirty-flagged `ModifierCacheView` (`v0.1`), 4-strata integer population model (never fragmented by micro-religion/culture buckets), `MultiMeshInstance3D` instancing for map markers, cached static/dirty-only map labels, and `UiStore` version-gated Godot HUD polling ([ADR-002](../adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-011](../adr/ADR-011-reactive-godot4-ui-and-localization.md)).

### 5. Factorio Friday Facts (FFF #204, FFF #415 — Cache, Sleep States, Lockstep Determinism)
- **What Works:**
  - **Sleep states / active lists:** Entities doing nothing (peaceful locations, idle corps) are excluded from hot daily loops and wake only on state transitions.
  - **Bit-exact determinism across thread counts:** Multi-threaded ticks must produce the identical state hash regardless of core count.
  - **Fast, predictable approximations** beat slow "physically exact" simulations every time.
- **What to Avoid:** Manual software prefetching (`_mm_prefetch`) in `v0.1` (contiguous SoA `Vec<T>` slices already saturate hardware prefetchers) and premature lockstep multiplayer networking.
- **Kuro Engine Implementation:** `ActiveCombatTable` (`swap_remove`) + `active_location_mask` sleep flags, `Fx64` fixed-point math (`#![deny(clippy::float_arithmetic)]` in `kuro-core`), split-borrow deterministic reduction order, and an automated CI gate asserting `BLAKE3(RAYON_NUM_THREADS=1) == (2) == (4) == (8)` ([ADR-002](../adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-012](../adr/ADR-012-testing-benchmarking-golden-checksum-and-tooling.md)).

---

## Tier A — Godot 4 Map Techniques, Rust GSG Patterns, and Genre Design

### 6. Europa Universalis V (*Tinto Talks*, *Tinto Maps #29 Mexico*, 2025–2026)
- **What Works:** Clean 4-tier hierarchy (`Location → State/Province → Macro-Region → Continent`), **State Capital Auto-Capture** (eliminating whack-a-mole carpet sieging), visually colored impassable ranges (Sierra Madre peaks inherit surrounding owner color), and `Control` radiating from centers of power.
- **What to Avoid:** EU5's 27,000+ global locations and deep pop/market micro-simulation, which created severe late-game CPU pressure and menu fatigue.
- **Kuro Engine Implementation:** Adopt the 4-tier data schema (`Location → State → MacroRegion → Nation`) from Day 1, populate **~80 organic land locations** across all 32 Mexican States in `v0.1` (expandable to ~195 + sea zones in `v0.2`), keep State Capital Auto-Capture and impassable range coloring, and simplify Control to a single `0..100` integer column ([ADR-003](../adr/ADR-003-eu5-inspired-mexico-map-hierarchy.md)).

### 7. Godot 4 Paradox Map Prototypes (`dementive/gsg`, `OneBogdan01/gs-map-editor`)
- **What Works:** Proves that a single subdivided map mesh in Godot 4 with a vertex shader interpolating heightmap displacement (`0.0` at strategic zoom → `1.0` at tactical zoom) plus a fragment shader reading `ID Map` + `Color LUT` + HQX/SDF smoothing delivers crisp 60+ FPS Paradox visuals.
- **What to Avoid:** Shipping full interactive map-editing UI inside the game runtime (`v0.1` uses deterministic offline Python GIS generation into `assets/maps/`).
- **Kuro Engine Implementation:** Single subdivided terrain mesh with camera-height `blend_2d` factor (`0.0` 3D relief ↔ `1.0` 2D political board), `FILTER_NEAREST` on `ID Map`, SDF border anti-aliasing, and zero per-location Godot nodes ([ADR-004](../adr/ADR-004-hybrid-3d-2d-godot4-map-rendering.md)).

### 8. Rust GSG Ecosystem (`Clomclem/HOPE` & Rust Game Architecture)
- **What Works:** Rust's algebraic enums, newtype IDs, and `.ron` data definitions eliminate entire classes of scripting/null-reference bugs common in C++ strategy engines.
- **What to Avoid:** Forcing Grand Strategy's dense relational graph (`Location ↔ State ↔ Nation ↔ Front ↔ Corps`) into a generic archetype ECS (like Bevy ECS), which creates borrow-checker friction, archetype churn, and awkward cross-table joins.
- **Kuro Engine Implementation:** Explicit **Relational SoA Tables** inside `WorldState` with zero-cost Split Borrow Views (`EconomyTickView<'a>`, `CombatTickView<'a>`) — direct slice indexing, zero archetype overhead, compile-time isolation ([ADR-002](../adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)).

### 9. Hearts of Iron IV + *Old World Blues* (Mexico) vs. *Millennium Dawn*
- **What Works (*HOI4* & *OWB* Mexico):**
  - *HOI4:* Satisfying industrial-military loop (design weapon → allocate factories → build stockpile → execute offensive → watch frontline shift).
  - *OWB Mexico:* Compact, distinct regional Mexican powers with clear geographic chokepoints (Sierra Madre corridors, Valley of Mexico, northern desert railheads, Yucatán jungle), brisk unit counts, and strong identity from Turn 1.
- **What to Avoid (*Millennium Dawn* Warning):** Severe menu bloat, 10+ overlapping financial/debt sub-screens, slow script-heavy daily triggers, 300+ division spam, and dozens of hyper-granular equipment variants.
- **Kuro Engine Implementation:** 8 asymmetric Mexican blocs with built-in regional identity (`v0.1`), **Operational Corps** (8–15 maneuverable corps per side, never 100+ micro-divisions), **3 Weapon Families × 3 Stat Axes** (`v0.1`) with an **Anti-Bloat Stockpile** (`Legacy / Current / Elite` tiers instead of 40 legacy SKUs) ([ADR-005](../adr/ADR-005-operational-corps-and-weapon-designer.md), [PRD.md](../PRD.md)).

---

## Tier B — Accessibility, Modern Warfare, and Deterministic AI

### 10. *Age of History 3*, *Civilization*, and *Panzer Corps*
- **What Works:** Instant legibility and fast pacing. *Panzer Corps* proves that a **hover Combat Forecast** (predicted victory %, losses, terrain/supply/weapon modifiers BEFORE clicking attack) makes tactical warfare immediately intuitive. *Age of History 3* proves players enjoy fast, uncluttered top-bar + 4-tab management.
- **What to Avoid:** *Age of History 3*'s "blank slate" sameness where every country feels mechanically identical, and shallow one-click snowball combat.
- **Kuro Engine Implementation:** Strict **4-Tab HUD** in `v0.1` (`Country & Laws`, `Weapons & Tech`, `Diplomacy & Market`, `Army`), mandatory pre-attack **Combat Forecast Tooltip** backed by the exact `kuro-core` combat math, and 18 bespoke Mexican historical/alt-history events ([PRD.md](../PRD.md), [ADR-011](../adr/ADR-011-reactive-godot4-ui-and-localization.md)).

### 11. *Terra Invicta* (Pavonis Interactive)
- **What Works:** Credible modern-to-future geopolitical continuity (2026–2100+): multi-step nuclear escalation deterrence, gray-zone/proxy conflicts, and seamless era expansion without rebooting the simulation.
- **What to Avoid:** Tedious biweekly councilor agent micromanagement and dense 20-tab spreadsheets.
- **Kuro Engine Implementation:** Defer Nuclear Escalation Ladder and Orbital/Future Era mechanics cleanly to `v1.0+` ([Long-Term Vision](02-long-term-vision-1900-to-2100-plus.md)), while designing `EraDefinition` / `EraPack` data schemas in `v0.1` so post-2100 eras plug in purely as data ([ADR-006](../adr/ADR-006-data-driven-events-and-post-2100-extensibility.md)).

### 12. Dave Mark (GDC / *Behavioral Mathematics for Game AI* — Utility AI)
- **What Works:** Transparent, debuggable, designer-tunable AI in ~120 LOC. Each candidate action multiplies normalized `[0, 1]` consideration curves (so a `0` cleanly vetoes invalid actions), applies Dave Mark's compensation factor to prevent consideration-count bias, and adds a `+12%` **Momentum Bonus** to the active plan to eliminate AI strobing/indecision.
- **What to Avoid:** Deep MCTS/minimax trees (too slow and opaque for real-time GSG) or brittle nested `if/else` priority spaghetti.
- **Kuro Engine Implementation:** `kuro-ai` implements 2-tier Utility AI (Strategic + Operational) in `Fx64` fixed-point with 4 response curves (`Linear`, `Quadratic`, `Logistic`, `Step`) and `+12%` Momentum, strictly constrained to a **read-only** signature `(&WorldState) -> Vec<KuroCommand>` so AI cannot cheat or corrupt simulation state ([ADR-008](../adr/ADR-008-read-only-utility-ai-and-solo-dev-workflow.md), [ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)).

---

## Tier C — Engineering Fundamentals, Spatial Graphs, and Dev Tooling

### 13. Mike Acton (CppCon) & Richard Fabian (*Data-Oriented Design*)
- **What Works:** Design around data transformations rather than object hierarchies: **Hot/Cold splitting** (keep daily tick integers tightly packed; move names, lore, and UI strings to cold tables), **existence-based processing** (if a battle exists, it lives in `ActiveCombatTable`; when it ends, `swap_remove` it — no `if unit.in_combat` checks across 10,000 idle structs), and zero `Box<dyn Trait>` indirection in hot loops.
- **What to Avoid:** Premature micro-optimization that obscures business logic before profiling.
- **Kuro Engine Implementation:** Flat SoA hot arrays + separate cold metadata tables; `ActiveCombatTable` with `swap_remove`; zero `dyn Trait` in `kuro-core`; empirical validation via `kuro-headless --bench-module <name>` ([ADR-002](../adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)).

### 14. Red Blob Games (Amit Patel)
- **What Works:**
  - **Organic map tessellation:** Seed Voronoi sites at real Mexican cities/towns clipped inside the 32 INEGI state boundaries, then run **1–2 Lloyd Relaxation passes** to produce clean, clickable, natural-looking tactical polygons with balanced sizes.
  - **Dual Mesh adjacency:** Extract graph edges (`MapGraphCsr`) directly from shared Voronoi borders.
  - **Flat Dijkstra Influence Maps:** Fast multi-source threat/supply/control propagation on CSR graphs.
- **What to Avoid:** Hand-drawing 80–195 province bitmaps in Photoshop (slow, fragile, hard to regenerate when scaling from ~80 to ~195 locations).
- **Kuro Engine Implementation:** Offline Python GIS compiler (`tools/map-compiler`) using INEGI state GeoJSON + Constrained Voronoi + 1–2 Lloyd passes → generates `map_ids.r16ui`, `heightmap.r16`, `borders_sdf.png`, and `map_graph.csr` deterministically ([ADR-003](../adr/ADR-003-eu5-inspired-mexico-map-hierarchy.md)). Use simple A\* in `v0.1`; add Dijkstra Influence Maps in `v0.2` and HPA\* in `v1.0` behind `kuro-map`'s stable seam.

### 15. Paradox Jomini Tooling & Hot-Reload
- **What Works:** Lightweight built-in developer tooling multiplies solo-dev iteration speed 5x: an always-available debug console (`observe`, `reload_data`, `fire_event`, `give_resources`, `toggle_debug_ids`, `dump_checksum`) and instant map-ID hover overlays.
- **What to Avoid:** Building an entire standalone in-game WYSIWYG map/script IDE before shipping playable gameplay.
- **Kuro Engine Implementation:** Built-in `F1` Debug Console wired in Phase 0 (`T-04`), `reload_data` `.ron` hot-reload in Phase 1 (`T-08`), `observe` spectator mode alongside Read-Only AI in Phase 4 (`T-21`), and automated verification via `tools/verify.ps1` ([ADR-012](../adr/ADR-012-testing-benchmarking-golden-checksum-and-tooling.md)).

---

## Master Decision Matrix

| Technique / Source | `v0.1` Lean MVP | `v0.2 / v0.3` Mexico+ | `v1.0+` World | Discard |
| :--- | :---: | :---: | :---: | :---: |
| Rust SoA + `Fx64` + Split Borrow Views *(Alice / Acton)* | **Adopt** | — | — | — |
| Decoupled `kuro-runtime` + thin `kuro-godot` *(OpenVic+)* | **Adopt** | — | — | — |
| 2-Texture `ID Map` + 3-row `Color LUT` + Precomputed SDF *(Imperator)* | **Adopt** | — | — | — |
| Dirty-Region Compute Shader JFA *(Imperator / Intel)* | — | **Adopt (`v0.3`)** | Scale | — |
| Dirty-Flag Cached Modifier DAG *(Vic3 DD #76)* | **Adopt** | — | — | — |
| Sleep States + `ActiveCombatTable` + `1==2==4==8` Checksum *(Factorio)* | **Adopt** | — | — | — |
| 4-Tier Hierarchy + State Capital Auto-Capture *(EU5)* | **Adopt (~80 locs)** | Expand (~195 + sea) | Scale (15k) | — |
| Constrained Voronoi + Lloyd Relaxation GIS Pipeline *(Red Blob)* | **Adopt** | Re-run for ~195 | World GIS | — |
| Operational Corps + 3×3 Weapon Designer + 3-Tier Stockpile *(HOI4/OWB)* | **Adopt** | 6 families + modules | Full tech | — |
| 4-Tab HUD + Hover Combat Forecast *(AoH3 / Panzer Corps)* | **Adopt** | 6 tabs | — | — |
| Read-Only 2-Tier Dave Mark Utility AI + `+12%` Momentum *(Dave Mark)* | **Adopt** | 3-tier + Influence | — | — |
| `F1` Debug Console + `reload_data` + `--bench-module` *(Jomini)* | **Adopt** | Balance CI + `tracy` | — | — |
| Nuclear Escalation Ladder & Post-2100 Orbital Eras *(Terra Invicta)* | Data schema only | — | **Adopt** | — |
| Custom C++ schema compiler (`dcon`) / Custom renderer *(Alice)* | — | — | — | **Discard** |
| Generic Archetype ECS for GSG state *(HOPE lesson)* | — | — | — | **Discard** |
| Software prefetching (`_mm_prefetch`) / Lockstep MP *(Factorio)* | — | — | Optional MP | **Discard (`v0.1`)** |
| Vic2 legacy file compatibility *(OpenVic)* | — | — | — | **Discard** |
| 27,000 locations / Micro-pops / 20-tab debt menus *(EU5 / Millennium Dawn)* | — | — | — | **Discard** |

---

## 7 Over-Engineering Guardrails for 1 Dev + AI

1. **No Dirty-Region Compute JFA in `v0.1`:** Precomputed `borders_sdf.png` + `Color LUT` already renders crisp 60+ FPS borders for ~80 locations.
2. **No Luau/WASM Scripting Runtime in `v0.1`:** Typed `.ron` + integer Bytecode covers all 18 events and triggers cleanly in < 250 LOC.
3. **No HPA\* or Contraction Hierarchies in `v0.1`:** Standard integer A\* on an 80-node CSR graph runs in microseconds; swap behind `kuro-map` only at World scale (`v1.0`).
4. **No Manual SIMD Intrinsics or `_mm_prefetch`:** Contiguous `Vec<T>` slices let LLVM auto-vectorize; profile with `kuro-headless --bench-module` before optimizing further.
5. **No Naval/Air Simulation or 3D Animated Soldier Meshes in `v0.1`:** Land Operational Corps + `MultiMesh` tokens prove the war loop 10x faster.
6. **No `Box<dyn Trait>` Plugin Abstractions Inside `kuro-core`:** Use enums, flat tables, and Split Borrow Views ([ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)).
7. **No In-Game Map Editor or Full Multiplayer Netcode in `v0.1`:** Keep deterministic replay/checksum integrity active from Day 1 so MP can be layered later without rewrites.
