# Execution Plan — Total Horizon Lean MVP `v0.1` (5 Phases · 22 Tasks)

**Studio:** Devand · **Game:** Total Horizon · **Engine:** Kuro Engine  
**Pace:** ~10–12 weeks for 1 Solo Developer + AI Agents (prioritizing verified polish one task at a time).  
**Rule of Execution (ADR-014):** Do NOT open `T-(N+1)` until `T-N` meets its **Polish Gate** and `tools/verify.ps1` exits `0`.

> **Anti-Over-Engineering Guardrails (FORBIDDEN in `v0.1` — see [01-industry-benchmarks-15-references.md](reference/01-industry-benchmarks-15-references.md)):**  
> - NO manual `std::arch` SIMD or software prefetching (SoA already triggers LLVM auto-vectorization and hardware prefetchers).  
> - NO generic ECS (`bevy_ecs`/`hecs`), NO `Box<dyn Trait>` in simulation loops, NO `dcon` code-generator.  
> - NO live GPU JFA Compute Shaders in `v0.1` (precomputed SDF + 3-row `Color LUT` covers `v0.1`).  
> - NO Luau/WASM, Fluent `.ftl`, animated 3D unit models, Air/Naval domains, or 195-location subdivision before closing `T-22`.

---

## Roadmap Overview

```mermaid
flowchart LR
    subgraph MVP["LEAN MVP v0.1 — Solid Playable Base (~10–12 Weeks · 22 Tasks)"]
        F0["Phase 0 (Wk 1–2)\nWorkspace + kuro-runtime\nT-01..T-04 [DONE]"] --> F1["Phase 1 (Wk 3–4)\nHeadless Core + Determinism\nT-05..T-08 [DONE]"]
        F1 --> F2["Phase 2 (Wk 5–6)\n3D/2D Mexico Map (~80 locs)\nT-09..T-12 [DONE]"]
        F2 --> F3["Phase 3 (Wk 7–9)\nLand War + Weapon Designer\nT-13..T-17"]
        F3 --> F4["Phase 4 (Wk 10–12)\nCountry, Events, AI & Saves\nT-18..T-22"]
    end

    subgraph POST["MODULAR EXPANSIONS ON THE SAME BASE (Zero Engine Rewrites)"]
        V2["v0.2 Mexico Depth\n~195 locs, 5 Off-Map Powers,\nPower Blocs/Ministers, 100 Events,\n4 Scenarios"]
        V3["v0.3 Air/Naval & Rich 3D\nAir, Coastal Sea, 3D Models,\n3D Water, Audio, Timelapse"]
        V10["v1.0 World 1900–2100+\nWorld Map (CShapes 2.1),\nNuclear/Cyber/Orbital, Lockstep MP"]
    end

    F4 --> V2 --> V3 --> V10
```

---

## PHASE 0 (Weeks 1–2): Workspace, `kuro-runtime` DAG, and `KuroBridge` ✅ COMPLETE

**Goal:** Pure-Rust simulation core + decoupled `kuro-runtime` + thin Godot 4.7 adapter compiling in 1 command and driving a live clock at 120 FPS with automated verification.

- [x] **`T-01` — Rust Workspace (`crates/kuro-*`), Strict Lints, and `dev-build` / `verify` Scripts** *(2d)*
  - **Scope:** Acyclic 10-crate workspace (`kuro-types` stable ABI, `kuro-map`, `kuro-data`, `kuro-core`, `kuro-ai`, `kuro-script`, `kuro-save`, `kuro-runtime`, `kuro-headless`, `kuro-godot`), `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]`, `tools/dev-build.ps1`, `tools/verify.ps1`, and `AGENTS.md`.
  - **Polish Gate:** `tools/verify.ps1` exits `0` in `< 10 s` with `0` warnings. *(Verified: ~5.9 s, 0 warnings).*
- [x] **`T-02` — Base Godot 4.7 Project, Tactical Theme, and `UiStore`** *(2d)*
  - **Scope:** `client-godot/project.godot` (Forward+, `canvas_items`), `kuro.gdextension`, `themes/kuro_tactical.tres`, and unidirectional `UiStore.gd`.
  - **Polish Gate:** Godot 4.7 imports cleanly (`exit 0`) and loads `kuro_godot.dll`. *(Verified; `MiMalloc` excluded from Windows `cdylib`).*
- [x] **`T-03` — Decoupled `kuro-runtime` (`SimWorkerThread` + `ArcSwap`) and Thin `KuroBridge`** *(2–3d)*
  - **Scope:** Pure-Rust `kuro-runtime` owning `SimWorkerThread`, bounded SPSC `RuntimeMessage` (`SimCommand` / `RuntimeControl`) channel, `ArcSwap<FrameSnapshot>`, and lock-free `Arc<MapStaticData>` picking (`pick_location_bp` / `pick_location_at_lon_lat_x100`), exposed via thin `KuroBridge` adapter with zero `kuro-core` imports.
  - **Polish Gate:** `0%` CPU when paused, `< 5 ms` ping latency, O(1) picking without blocking the worker. *(Verified by Rust tests + `phase0_smoke.gd`).*
- [x] **`T-04` — Live HUD + Jomini-Style `F1` Debug Console + `--bench-module`** *(1–2d)*
  - **Scope:** `main.tscn`, `hud_root.tscn` (Date, Space pause, Speed 1–5, FPS, Tick µs, Checksum), `debug_console.tscn` (`help`, `observe`, `reload_data`, `dump_checksum`, `pick`, etc.), and `kuro-headless --bench-module`.
  - **Polish Gate:** 10-frame Godot 4.7 `main.tscn` boot with `0` GDScript errors and Golden Checksum `98e40dd32ebafd9f`. *(Verified).*

---

## PHASE 1 (Weeks 3–4): Headless Core (`Fx64`, CSR Graph, SoA, and Determinism) ✅ COMPLETE

**Goal:** Lock down deterministic simulation math, pathfinding, SoA layouts, Split Borrow Views, and multi-core determinism before building map art.

- [x] **`T-05` — Full `Fx64` Fixed-Point Math, Dense IDs, `SimDate(i64)`, and Deterministic PRNG** *(2d)*
  - **Scope:** Expand `kuro-types` (`fx64.rs`, `rng.rs`) with checked/saturating division, basis-point percentage helpers, `clamp_range`, `lerp`, and deterministic `SplitMix64` PRNG (`DeterministicRng`) keyed by `(world_seed, tick, entity_id)`.
  - **Polish Gate:** 100% unit test coverage for overflow saturation, divide-by-zero protection, and every day `1900–2500`. *(Verified: 7/7 tests passing).*
- [x] **`T-06` — `MapGraphCsr` and A\* Pathfinding (`kuro-map`)** *(2–3d)*
  - **Scope:** Contiguous CSR adjacency graph (`offsets`, `neighbors`, `edge_cost`, `edge_flags`: `BIT_IMPASSABLE`, `BIT_RIVER`, `BIT_RAIL`, `BIT_STRAIT`) and deterministic A\* with admissible 4-corner ALT landmarks and packed 16-byte `NodeState` workspace.
  - **Polish Gate:** Path across synthetic 15,000-node graph in `< 0.2 ms`; zero paths crossing impassables; `--bench-module pathfind` added. *(Verified: `p50=0.0196 ms / p99=0.0322 ms` in `--release`, exact optimal cost matching Dijkstra).*
- [x] **`T-07` — SoA Tables, Split Borrow Views, Sleep States, and `rayon` (`PAR_THRESHOLD`)** *(3d)*
  - **Scope:** Full `StateTable`, `NationTable`, `LocationHot`, `NationModifiers`/`StateModifiers` dirty cache, active sleep lists, disjoint Split Borrow Views (`ModifierCacheView`, `EconomyView`, `LogisticsView`), and Gather-Compute-Scatter `rayon` gated by `PAR_THRESHOLD = 256` ([ADR-002](adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-013](adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)).
  - **Polish Gate:** Post-tick invariant test passes over 10 simulated years; peaceful locations consume `0` daily work. *(Verified: 3,650-day invariant check + zero-work sleep test).*
- [x] **`T-08` — `.ron` Schema Loader (`kuro-data`) + Multi-Core Determinism Gate (`kuro-headless`)** *(2–3d)*
  - **Scope:** Validated `.ron` loaders (`data/terrain/terrains.ron`, `data/eras/eras.ron`, `data/scenarios/mexico_blocks.ron`) with file/line/col error reporting + `kuro-headless` & `tools/verify.ps1` determinism gate proving **`RAYON_NUM_THREADS=1 == 2 == 4 == 8`** (Factorio FFF #415) and benchmarking 80 vs. 15,000 nodes.
  - **Polish Gate:** `< 0.20 ms/day` (80 locs), `< 1.5 ms/day` (15k locs), bit-identical `BLAKE3` across all thread counts. *(Verified in `--release`: 80 locs `p50=0.0001 ms / p99=0.0001 ms`; 15k locs `p50=0.0020 ms / p99=0.0765 ms`; `1==2==4==8` bit-identical).*

---

## PHASE 2 (Weeks 5–6): 3D Globe ↔ Flat Map + Simple World + High-Detail Mexico Inset ✅ COMPLETE

**Goal:** **Visual Milestone #1** — Smoothly zoom from a full 3D Earth Globe (`196` Natural Earth nations) down to a high-detail tactical map of Mexico (`32` States, `84` locations, subtle fragment hillshade, 3 map modes, 3-tier labels, and 8 distinct Regional Blocs).

- [x] **`T-09` — Dual-Resolution GIS Compilers (`tools/map-compiler`, Mexico Constrained Voronoi + Global Natural Earth)** *(3–4d)*
  - **Scope:** Ingest **32 official INEGI state polygons** + topographic elevation into **80 playable locations + 4 Sierra Madre impassable ridges (`84` total, `id: 0..83`)** (`data/maps/mexico/`) PLUS **196 Natural Earth sovereign nations (`id: 84..279`)** into seam-free `4096×2048` `world_ids.png`, `world_borders_sdf.png`, `2048×1024` `world_heightmap.png`, and pure-integer `world_meta.ron` (`data/maps/world_mvp/`, [ADR-003](adr/ADR-003-eu5-inspired-mexico-map-hierarchy.md)).
  - **Polish Gate:** All 32 states have valid non-impassable capitals, 100% connected Mexico graph (`80/80`), all `196/196` foreign centroids round-trip, `0` border slivers, unified Mexico + World load in `< 80 ms`. *(Verified).*
- [x] **`T-10` — Focus-Centered 3D Globe ↔ Flat Map Shader (`map_surface.gdshader`, Unified `280 × 3` LUT + Fragment Hillshade)** *(3d)*
  - **Scope:** Single `256 × 128` tangent-plane `PlaneMesh` smoothly uncurling between 3D Globe (`GLOBE_RADIUS = 20.0`) and flat tactical map with subtle vertex displacement (`height_scale = 0.14`) + crisp 4-tap fragment-level hillshade, dual-resolution GPU indirection (`world_ids.png` + `map_ids.png` → unified `280 × 3` RGBA8 `Color LUT`), and dual precomputed SDF borders (`fwidth()`, [ADR-004](adr/ADR-004-hybrid-3d-2d-godot4-map-rendering.md)).
  - **Polish Gate:** Smooth antimeridian-free 3D Globe ↔ Flat morph at `>= 60–120 FPS` with crisp borders and subtle relief at every altitude. *(Verified in Godot 4.7 Forward+).*
- [x] **`T-11` — Geographic Camera, Unified O(1) Picking, 3 Map Modes, and 3-Tier Cached Labels** *(2–3d)*
  - **Scope:** `strategic_camera.gd` (altitude-scaled pan, scroll zoom-to-cursor, smooth Globe ↔ Flat transition), exact ray-sphere / ray-plane / transition picking -> `KuroBridge::pick_location_at_lon_lat` (`0..83` Mexico, `84..279` foreign, `-1` ocean, `±180°` wrap), 3-tier cached `Label3D` map labels (Tier 0: 26 major world nations, Tier 1: 8 Mexican Blocs, Tier 2: 32 Mexican States; zero per-frame rebuilds), and hotkeys/buttons `1` (Political), `2` (Terrain), `3` (Supply).
  - **Polish Gate:** Accurate clicking on 6 Mexican cities, 15+ major world nations, and oceans; `< 1 ms` map-mode switches; zero per-frame label churn. *(Verified by Rust + Godot 4.7 tests).*
- [x] **`T-12` — Unified Mexico/Foreign Inspector + *Fragmented Mexico* Scenario (8 Unique Blocs)** *(2d)*
  - **Scope:** `data/scenarios/mexico_blocks.ron` mapping all **32 real Mexican states** into **8 Regional Blocs** with colors, capitals, resources, and signature `.ron` identity traits ([PRD §4](PRD.md)); bottom-left `location_inspector.tscn` supporting both detailed Mexican locations and Simple World sovereign nations (`is_foreign`, `iso_a3`, `continent_key`); `data/localization/{es,en}.ron` (`371` parity-checked keys) with live `EN / ES` top-bar toggle.
  - **Polish Gate:** **Visual Milestone #1 Complete** — Explore the full 3D Globe and zoom seamlessly into all 32 Mexican states and 8 blocs in ES or EN with zero stutter and `0` GDScript errors. *(Verified).*

---

## PHASE 3 (Weeks 7–9): Land Warfare, Supply, and Weapon Designer

**Goal:** **Playable Milestone #2** — Research, design custom weapons, manufacture them, deploy Corps, encircle enemies, and conquer States.  
**Authoritative Design & Asset Sources:** [SCREEN_BLUEPRINTS.md](brand/SCREEN_BLUEPRINTS.md), [UI_DESIGN_SYSTEM.md](brand/UI_DESIGN_SYSTEM.md), [NEWS_AND_EVENTS_SYSTEM.md](brand/NEWS_AND_EVENTS_SYSTEM.md), [GODOT4_HANDOFF.md](brand/GODOT4_HANDOFF.md), [`tokens.json`](../design/brand-kit/tokens.json), and exported runtime assets in `client-godot/assets/brand/`.

- [x] **`T-13` — Operational Corps, Movement Orders, and Tactical Map Counters** *(3d)*
  - **Scope:** `CorpsTable` SoA in `kuro-core` (3–5 brigades: Infantry, Artillery, Armor), click/box selection, right-click move/attack (+ Shift queue), and smooth visual marching counters in Godot.
  - **Brand Kit Binding:** Brigade & counter iconography MUST use `client-godot/assets/brand/icons/icon_{infantry,artillery,armor}.png` (sourced from `design/brand-kit/ui-kit/tactical_icons_core_sheet.png`) + `tokens.json` bloc colors (no generic colored boxes).
  - **Polish Gate:** Selecting and moving Corps across Mexico feels immediate and clean at every zoom level. *(Verified: 16 starting Corps, `0` allocs/day marching, `verify.ps1` exit `0`, live Vulkan `T13_VULKAN PASS` + `RC_VULKAN_STRESS PASS`).*
- [x] **`T-14` — Combat Engine (`CombatView`), Hover Forecast, Encirclements, and EU5 Auto-Capture** *(3–4d)*
  - **Scope:** Pure `evaluate_combat_modifiers()` shared between hover **Combat Forecast** (*Panzer Corps*) and active **Battle Card**, `ActiveCombatTable` (`swap_remove`), encirclement surrender (35% weapon capture), occupation stripes in LUT Row 1, and **10-day State Capital Auto-Capture** when unfortified ([ADR-005](adr/ADR-005-operational-corps-and-weapon-designer.md)).
  - **Brand Kit Binding:** Hover Combat Forecast Card (`296 px`, Emerald/Amber/Crimson verdicts + top 3 modifiers) and Active Battle Card strictly follow [SCREEN_BLUEPRINTS.md §8](brand/SCREEN_BLUEPRINTS.md); non-blocking **Alert Pills** (`Encirclement`, `10d Auto-Capture`) strictly follow [NEWS_AND_EVENTS_SYSTEM.md §4.2–4.5](brand/NEWS_AND_EVENTS_SYSTEM.md) with `client-godot/assets/brand/icons/icon_alert_*.png`.
  - **Polish Gate:** Combat outcome matches forecast transparently; encircling destroys cut-off Corps; capturing Guadalajara flips unfortified Jalisco automatically. *(Verified: single-source forecast/battle parity, 35% encirclement capture, fortified vs unfortified Jalisco 10d auto-capture, live Vulkan `T14_VULKAN PASS` + `verify.ps1` exit `0`).*
- [x] **`T-15` — Rail/Hub Supply Propagation (`LogisticsView`) + Assisted Frontline** *(3d)*
  - **Scope:** Incremental dirty-region supply Dijkstra (visible in Map Mode `3`), low-supply combat penalties, war frontline ribbon rendering, and simple Assisted Frontline (`Defend` / `Attack`).
  - **Brand Kit Binding:** Supply ramp and friendly/hostile frontline ribbons strictly match `tokens.json` `map_modes.supply` / `war_frontline_*` and [UI_DESIGN_SYSTEM.md](brand/UI_DESIGN_SYSTEM.md).
  - **Polish Gate:** Cutting a rail corridor turns enemy frontline supply red and visibly breaks enemy defense. *(Verified: incremental dirty-nation Dijkstra, CVD-safe `tokens.json` supply ramp + 45 golden rail edges & 28 hubs, `#4E9AD6`/`#EB6C63` frontline ribbons, interactive `SelectedCorpsBar` `[Manual/Defend/Attack/Halt]`, live Vulkan `T15_VULKAN PASS` + `verify.ps1` exit `0`).*
- [x] **`T-16` — 3 Weapon Families, Simple 3-Axis Designer, and Military Production Lines** *(3–4d)*
  - **Scope:** `Infantry`, `Artillery`, `Armor` in `.ron`, custom-named national models (`Attack / Defense / Mass Production`), consolidated flat stockpile anti-bloat ([ADR-005](adr/ADR-005-operational-corps-and-weapon-designer.md)), military factories (`40% → 100%` efficiency), and automatic troop reinforcement.
  - **Brand Kit Binding:** 3-Axis Weapon Designer card (`6 DP` budget, `0–5` sliders, live stat bar, flat stockpile row) strictly matches [SCREEN_BLUEPRINTS.md §6.2](brand/SCREEN_BLUEPRINTS.md) and `design/brand-kit/concepts/concept_ingame_hud_overview.png`.
  - **Polish Gate:** Designing *"Jaguar Mk.I Tank"*, assigning 3 factories, and watching tanks reinforce frontline Corps works seamlessly. *(Verified: `data/weapons/families.ron`, 3-axis 6-DP designer + O(1) flat stockpile shift + `40%->100%` 90d efficiency ramp + automatic Corps reinforcement, `0` allocs, live Vulkan `T16_VULKAN PASS` EN & ES + `verify.ps1` exit `0`).*
- [x] **`T-17` — `Weapons & Tech` Tab (10 Tech Nodes incl. `2100+` Repeatable) + `Army` Tab** *(3d)*
  - **Scope:** `data/tech/*.ron` (3 branches × 3 generations + 1 repeatable `2100+` Frontier Horizon node), Left 4-Tab Tactical Rail (`Q`/`T`/`E`/`R` + `F2..F5`, Single Primary Left-Panel Rule, `>= 65%` open map, `<= 3` clicks), `weapons_tech_panel.gd`, and `army_panel.gd`.
  - **Brand Kit Binding:** Left rail (`56 px`) + `420 px` max drawer, `semantic.frontier` (`#DFCFA6`) repeatable node, and `icon_tech_frontier.png` strictly follow [SCREEN_BLUEPRINTS.md §6](brand/SCREEN_BLUEPRINTS.md) & [GODOT4_HANDOFF.md](brand/GODOT4_HANDOFF.md).
  - **Polish Gate:** **Milestone 2 Complete** — Full *Research → Design Weapon → Manufacture → Deploy → Fight → Conquer* loop is genuinely fun. *(Verified: `data/tech/tech_tree.ron` 10 nodes + repeatable `2100+` Frontier, Left 4-Tab Rail + `Weapons & Tech` + `Army` drawers, `75.2%` open map at `1080p` & `1440p` EN/ES, live Vulkan `T17_VULKAN PASS` + `verify.ps1` exit `0`).*

---

## PHASE 4 (Weeks 10–12): Country Management, Mexican Events, Read-Only AI, and Saves *(MVP `v0.1` Ship)*

**Goal:** **MVP `v0.1` Ship** — Complete, replayable, verified campaign in Mexico ready for modular expansion.  
**Authoritative Lore & Graph Sources:** [SCHEMA_SPEC.md](history/SCHEMA_SPEC.md), [08-geopolitical-graph-and-ai-context.md](history/08-geopolitical-graph-and-ai-context.md), `data/lore/events/mexico_flagship.ron`, `data/lore/graph/edges_mexico.ron`, `data/lore/graph/ai_strategic_context.ron`, and `data/lore/localization/{en,es}/mexico.ron`.

- [x] **`T-18` — 3-Resource Economy (`EconomyView`), 4 Buildings, 3 Laws, and `Country` Tab** *(3–4d)*
  - **Scope:** Monthly `Money`, `Industrial Material`, `Manpower`, State population, 4 buildings (`Civilian Factory`, `Military Factory`, `Infrastructure`, `Fortification`), 3 one-click laws (`Taxes`, `Conscription`, `Economy`), Territorial Control (`0–100%`), and `country_panel.tscn`.
  - **Brand Kit Binding:** Strictly matches [SCREEN_BLUEPRINTS.md §6.1](brand/SCREEN_BLUEPRINTS.md) with 8 Regional Bloc emblems + `client-godot/assets/brand/icons/icon_{country_laws,civ_factory,mil_factory,infrastructure_rail,fortification}.png`.
  - **Polish Gate:** Developing States, switching laws, and watching Control/economy respond is clear within 3 clicks.
- [x] **`T-19` — On-Map Diplomacy, Simple Peace Treaties, and External Market** *(3d)*
  - **Scope:** Relations (`-100..+100`), Alliances, Declare War, `Warscore (0–100%)`, 75% capitulation, **Simple Peace Treaty Modal** (annex occupied States or White Peace), and `OffMap` **External Market** in `diplomacy_panel.tscn` ([ADR-007](adr/ADR-007-off-map-geopolitical-actors-in-mvp.md)).
  - **Lore Graph & Brand Binding:** Initial relations and External Market spreads seed directly from `data/lore/graph/edges_mexico.ron` and `data/lore/graph/ai_strategic_context.ron` (`v01_external_market`); Peace Treaty Modal uses `OrnateModal` (`modal_frame_ornate_9slice_rt.png`) + `icon_{diplo_peace,external_market}.png` per [SCREEN_BLUEPRINTS.md §6.3](brand/SCREEN_BLUEPRINTS.md).
  - **Polish Gate:** Player can ally, buy emergency weapons externally, win a war, and cleanly annex occupied States.
- [x] **`T-20` — Bytecode Event Engine (`kuro-script`) + Curated Mexican Events + 3-Tier News UI** *(3–4d)*
  - **Scope:** `.ron` → integer Bytecode trigger compiler (`SCHEMA_SPEC.md` opcodes), cooldowns, `ScheduleEvent` chains, Pacing Director, `F1 fire_event <id>` hook, loading the curated `v0.1` 18-event Mexico slice (including 3 two-step `ScheduleEvent` chains) directly from `data/lore/events/mexico_flagship.ron` + `data/lore/news/mexico_news.ron` + `data/lore/localization/{en,es}/mexico.ron` (zero hardcoded event copy).
  - **Brand Kit Binding:** 3-Tier Narrative UI strictly matching [NEWS_AND_EVENTS_SYSTEM.md](brand/NEWS_AND_EVENTS_SYSTEM.md): Tier 1 Breaking News Modal (*The Horizon Dispatch / El Horizonte*, Era I–IV styling + `client-godot/assets/brand/news/news_era*.png`), Tier 2 Decision Event Modal (`event_modal.tscn` with `OrnateModal`, chain badges, color-coded effect chips), and Tier 3 Live News Ticker & Tactical Alert Pills with click-to-pan.
  - **Polish Gate:** All 18 events and dispatches trigger cleanly (and on demand via `F1 fire_event`), displaying clear bilingual option effects before clicking.
- [x] **`T-21` — Pure Read-Only 2-Tier Utility AI (`kuro-ai`, Dave Mark Pattern) Grounded in Geopolitical Graph** *(4d)*
  - **Scope:** `utility.rs` (~120 LOC in `Fx64`: veto `0`, 4 response curves, compensation factor, `+12%` Momentum) reading ONLY `&WorldState` and emitting validated `SimCommand`s for Monthly Strategist + Daily Tactician ([ADR-008](adr/ADR-008-read-only-utility-ai-and-solo-dev-workflow.md)).
  - **Lore Graph Binding:** Load deterministic integer basis-point `AiContextProfile` priorities, doctrine archetypes, relevant-actor lists (`O(N * k)`), and red lines directly from `data/lore/graph/ai_strategic_context.ron` + `data/lore/graph/edges_mexico.ron` (zero hardcoded nation `if/else` personalities in Rust).
  - **Polish Gate:** 20-year headless run in *Fragmented Mexico* produces real wars, upgrades, and peace treaties with zero strobing, zero crashes, and bit-identical `RAYON 1==2==4==8` determinism. *(Verified: pure `&WorldState -> Vec<SimCommand>` AI wired into `SimWorker`, 20-year campaign + `RAYON 1==2==4==8` bit-identical determinism, `verify.ps1` exit `0`.)*
- [x] **`T-22` — Atomic `.kurosave`, Branded Boot/Menus/8-Bloc Select, 150-Year Stress & `v0.1` Ship** *(3–4d)*
  - **Scope:** `kuro-save` (`KURO` header + preview JSON + `postcard + zstd` atomic write `< 40 ms` + annual autosave, [ADR-010](adr/ADR-010-versioned-binary-saves-and-timelapse.md)), save/load round-trip determinism test, 150-year stress test (`1900 → 2050+`), live Vulkan `--gpu-validation` PNG audit (`1080p` & `1440p`, `ES` & `EN`), and git tag `v0.1.0-mvp-mexico`.
  - **Brand Kit Binding:** Complete branded frontend strictly matching [BRAND_BIBLE.md](brand/BRAND_BIBLE.md), [SCREEN_BLUEPRINTS.md §2–4](brand/SCREEN_BLUEPRINTS.md), and `design/brand-kit/concepts/`: Boot Splash (`Devand` → `Kuro Engine` → `Total Horizon`), Main Menu over Live 3D Globe, 8-Bloc Scenario Selection Screen (Globe zooms to Mexico + right Dossier Card), and Pause / Save-Load / Settings Modals (`OrnateModal`).
  - **Polish Gate:** **LEAN MVP `v0.1` COMPLETE** — Verified, polished, zero-slop foundation ready for modular expansions. *(Verified: `kuro-save` `KURO` v1 `postcard+zstd` atomic writes `1–14 ms < 40 ms` + `50+save+load+50 == 100` determinism, 150-year full AI+Events stress test (`54,750` days, `0` overflows), live Vulkan `V01_RELEASE_VULKAN PASS` across `1080p`/`1440p` `EN`/`ES` with all 6 PNGs visually audited, `verify.ps1` exit `0`, tagged `v0.1.0-mvp-mexico`.)*

---

## Post-MVP Modular Backlog (Zero Engine Rewrites)

- **`v0.2` — Mexico Depth *(+6–8 weeks)*:** ~195 locations + 6 map modes, 6 resources, 10 buildings, 5 Power Blocs + 4 Ministers + 6 Laws, 5 Off-Map International Powers (with tech licenses/sanctions), 80–120 Mexican events + Fluent `.ftl` + optional Luau, 3 extra scenarios (*United Mexico*, *1910 Revolution*, *32 Free States*), Weapon Modules + 4 Doctrines, and 3-tier Influence-Map AI.
- **`v0.3` — Air/Naval & Rich 3D *(+6–8 weeks)*:** Macro-Region Air & Coastal Naval domains (30 sea zones, Sea of Cortez crossings, blockades, amphibious landings), instanced 3D unit/building models (`MultiMeshInstance3D`), animated 3D water, JFA dirty-region border gradients, audio, lockable tooltips, and **Timelapse** player.
- **`v1.0+` — Total Horizon: World `1900–2100+` Endless:** Full World Map (CShapes 2.1 + Natural Earth + GEBCO, ~12k–15k locations) promoting Off-Map Powers to physical nations, Nuclear Escalation Ladder (5 tiers), International Organizations, Cyber/Orbital domains, Lockstep Multiplayer (`kuro-net`), and post-2100 `EraPacks`.
