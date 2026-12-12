# Total Horizon — Phase 2 Hardening, Globe Overhaul & UI Polish Ledger

Persistent defect, mutation-testing, performance, and visual-verification ledger (`AGENTS.md` / Lauren Tan `@poteto` Mode).

---

## Stage A + Foundational Hardening Summary (`77c2027` -> Stage A Checkpoint)

- **Architecture Overhaul (Stage A):** Replaced the cropped flat Mexico rectangle with a **Focus-Centered Tangent-Plane 3D Globe <-> Flat Map + Simple World (`196` Natural Earth 50m sovereign nations, `4096×2048`) + High-Detail Mexico Inset (`32` states / `84` tactical locations, `1024×664` + 16-bit `heightmap.r16`)**.
  - Unified `280 × 3` RGBA8 `Color LUT` (`84` Mexico tactical + `196` foreign simple countries), `O(1)` `pick_location_at_lon_lat` (`±180°` wrapping, Mexico-first fallthrough, zero Rio Grande / Guatemala ocean slivers), 3-tier cached `Label3D`s (`26` Tier-0 Globe / `8` Tier-1 Blocs / `32` Tier-2 Mexican States, `label_rebuilds == 1` across `EN <-> ES`), subtle *Imperator: Rome*-style relief (`height_scale = 0.14` + 4-tap fragment directional hillshade), and deep tactical close-up zoom (`MIN_ALTITUDE = 0.75`).
  - Localization expanded with 100% EN/ES key parity (`162 -> 371` keys).
- **Verification Gate (`tools/verify.ps1`):** `ALL CHECKS PASSED in 5.34s` (`84` Rust unit/proptest tests, `0` clippy/DAG/HashMap/HashSet/`Box<dyn>`/`MiMalloc`/`#![deny]`/LOC warnings, `1 == 2 == 4 == 8` thread determinism on `mvp`/`mexico`/`world`, Golden Checksum `98e40dd32ebafd9f`, Godot 4.7 Stage A smoke + `main.tscn` boot).
- **Real Vulkan Forward+ Capture (`AMD Radeon RX 9060 XT`, `--gpu-validation`):** 7/7 `1920x1080` shots captured with `0` SPIR-V/shader/script errors (`lut_us=15`, `label_rebuilds=1`, `h16=true`, `FPS 124–193`).

---

## Foundational Defect Ledger (Pre-Stage A Audit -> Verified Fixes)

| ID | Round | Sev | File:Line | Evidence / Repro | Root-Cause Fix | Durable Constraint | Status |
| :--- | :---: | :---: | :--- | :--- | :--- | :--- | :---: |
| **R-01** | S0/R1 | P0 | `crates/kuro-map/src/pathfind.rs:180` | `r01_astar_matches_exact_dijkstra_on_all_compiled_mexico_playable_pairs` found **4,032/6,400 suboptimal ordered pairs** (+640 worst excess) from inadmissible pixel-Manhattan heuristic | Pure ALT heuristic `max_k \|d(L_k,u) - d(L_k,g)\|` + farthest-point landmark seeding | All-pairs Mexico Dijkstra test + random-graph `proptest` (`0` suboptimal) | CLOSED |
| **R-02 / G-01** | S0/R1 | P0 | `crates/kuro-core/src/lut.rs:45`, `map_surface.gdshader:65` | Round 1 Vulkan PNGs `04`/`05` showed fake diagonal stripes across all Terrain/Supply/impassable tiles | Row 1 `A=255` iff `Political && !impassable && controller != owner` else `A=0`; shader gates on `secondary.a > 0.5` | `tests_lut::lut_row1_alpha_*` + shader contract assertion + Stage A Vulkan PNGs `06`/`07` | CLOSED |
| **G-02** | S0/R1 | P0 | `client-godot/shaders/map_surface.gdshader:8` | Round 1 Vulkan PNGs `01`–`05` showed washed-out pastel map vs rich UI `OwnerSwatch` | Added `: source_color` on `lut_tex` & color uniforms; Row 2 same-state byte `160 -> 255` | Shader source check + `lut_row2_masks_are_exact_0_or_255` + Stage A Vulkan PNGs | CLOSED |
| **G-03** | S0/R1 | P0 | `client-godot/scripts/map/map_renderer.gd:114,218` | Double Y-offset floated `Label3D` ~1.1m above terrain causing parallax drift & top-bar clipping | `_labels_root.position.y = 0.0`; per-label tangent-frame surface placement + 3-tier fade | Smoke assertion on `CachedMapLabels.position.y == 0.0` + tier visibility checks | CLOSED |
| **G-04** | S0/R1 | P0 | `client-godot/scripts/map/strategic_camera.gd:44,111` | Lagged `_current_pos` raycast during MMB drag caused positive-feedback rubber-banding | 1:1 immediate MMB focus update, `1 - exp(-k*dt)` smoothing, state reset on console/focus loss | 10-event MMB drag displacement test in `phase0_smoke.gd` | CLOSED |
| **G-05** | S0/R1 | P0 | `client-godot/themes/kuro_tactical.tres`, `location_inspector.tscn` | Round 1 PNGs showed empty 3px grey lines for Control/Supply `ProgressBar`s | Styled `StyleBoxFlat` bg/fill (`min_height=14`) + color-coded Control/Supply bars | Smoke check on bar min height & distinct fill/bg StyleBoxes | CLOSED |
| **R-03** | S0/R1 | P1 | `crates/kuro-runtime/src/lib.rs:166` | `r03_shutdown_does_not_deadlock_when_command_channel_is_full` hung >500ms on full channel | `Option<Sender>` dropped before `join()` + `Arc<AtomicBool>` shutdown flag | `r03_shutdown_does_not_deadlock_*` unit test | CLOSED |
| **R-04** | S0/R1 | P1 | `crates/kuro-data/src/lib.rs`, `kuro-runtime/src/worker.rs` | `ReloadData` silently wiped live catalog to empty fallback on RON error; `../../data` missing under `cargo test` | `try_load_reloaded` preserves prior catalog + logs file/line; atomic `load_mexico_compiled`; deleted dead fallbacks | `r04_*` error-preservation tests | CLOSED |
| **R-05** | S0/R1 | P1 | `crates/kuro-map/src/pathfind.rs:99` | Fabricated `can_enter(goal, 0)` broke `BIT_RAIL`-only movement predicates | Removed early shortcut; check predicate on actual incoming edge flags | `r05_rail_only_predicate_*` on grid & 44 compiled Mexico rail edges | CLOSED |
| **R-06** | S0/R1 | P1 | `crates/kuro-map/src/loader.rs:103` | `load_compiled_dir` accepted zero dims, dup IDs, OOB FKs/rasters, and leaked impassable edge costs | Full validation in `from_meta_and_ids` + impassable edge auto-flag & `min_edge_cost` exclusion | `tests_loader_validation` (100% mutant kill rate on `loader.rs`) | CLOSED |
| **R-07** | S0/R1 | P1 | `crates/kuro-core/src/lib.rs:364` | `compute_checksum()` omitted `states.owner`, tax/conscription, factories, forts, infra, sleep queues | Extracted `checksum.rs` hashing all 28 persistent columns + table lengths | `checksum_detects_every_persistent_world_field_mutation` | CLOSED |
| **R-08** | S0/R1 | P1 | `crates/kuro-godot/src/lib.rs:45,227` | Torn cross-getter `ArcSwap` reads under Speed 5; `select_location` wiped `active_tab` | `BridgeCore` latches one `Arc<FrameSnapshot>` per `poll_snapshot_version()` & preserves `active_tab` | `r08_getters_stay_consistent_*` unit test + `phase0_smoke.gd` latches | CLOSED |
| **R-09** | S0/R1 | P1 | `crates/kuro-runtime/src/worker.rs:302` | `step_one_day` never bumped `lut_version` when Supply changed | Bump `lut_version` on active location supply change in `MapMode::Supply` | `r09_step_one_day_bumps_lut_version_*` | CLOSED |
| **R-10** | S0/R1 | P1 | `crates/kuro-headless/src/main.rs:123` | Benchmarks measured asleep worlds (91–100% idle); `lut` bench hit dead function | Periodic active-window reseeding (`active_locs_avg=44` / `8,100`), live `lut::build_color_lut_rgba8` | `reseed_active_window_keeps_world_awake_and_valid` + `verify.ps1` gates | CLOSED |
| **R-11** | S0/R1 | P1 | `tools/map-compiler/compile_mexico.py`, `map_renderer.gd` | `heightmap.r16` unused; Godot loaded truncated 8-bit PNG; no `map_ids` parity check | Godot loads 16-bit `heightmap.r16` (`h16=true`); compiler + smoke assert 679,936-px `map_ids` parity | `verify_map_ids_parity()` + `phase0_smoke.gd` | CLOSED |
| **R-12** | S0/R1 | P1 | `tools/map-compiler/compile_mexico.py` | 5/6 terrain costs disagreed with `terrains.ron`; 3/43 rail corridors silently dropped | Reads `terrains.ron` directly; 44 adjacent rail corridors (single connected trunk); fails loudly on non-adjacent | Compiler negative test raises `ValueError` | CLOSED |
| **R-13** | S0/R1 | P1 | `tools/verify.ps1` | Allowed `HashSet`, omitted `kuro-data`/`MiMalloc`/`Box<dyn>`/`#![deny]`/LOC `<450`, silent skips | Added full DAG allowlist, forbidden scans, LOC `<450`, strict bench regex, strict Godot error scan | `tools/verify.ps1` Gate `[2/7]` & `[7/7]` | CLOSED |
| **G-06..G-13** | S0/R1 | P1/P2 | `client-godot/**` | `label_rebuilds=5`, RMB pan conflict, console `X` camera lock, HUD button focus trap, 720p TopBar overflow, hover redraw churn | In-place label updates (`rebuilds=1`), MMB-only pan, `visibility_changed` + Esc console unlock, `FOCUS_NONE` + 720p fit + localized telemetry + hover-gated redraws | Full `phase0_smoke.gd` hardening suite | CLOSED |
| **R-14..R-19** | S0/R1 | P2 | `kuro-core`, `kuro-data`, `kuro-runtime`, `kuro-headless`, `seeds.ron` | `SetPaused` wiped speed; `debug_console` coerced bad args; `lib.rs` 455 LOC; 232 unused strings in `seeds.ron` | Preserved speed on pause, strict console parser + `toggle_debug_ids`, `lib.rs` 410 LOC, strict RON validation + CLI errors, cleaned `seeds.ron` | `tests_controls`, `tests_hardening`, `kuro-data::validate`, `kuro-headless::tests` | CLOSED |

---

## Mutation Testing Scoreboard (`cargo-mutants v27.1.0`)

| Target File | Total | Caught | Missed (Non-Equiv) | Equiv | Unviable | Kill Rate |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `crates/kuro-types/src/fx64.rs` | 71 | 52 | **0** | 4 | 15 | **100.0%** |
| `crates/kuro-core/src/lut.rs` | 102 | 102 | **0** | 0 | 0 | **100.0%** |
| `crates/kuro-map/src/loader.rs` | 57 | 50 | **0** | 0 | 7 | **100.0%** |
| `crates/kuro-map/src/pathfind.rs` | 38 | 35 | **0** | 1 | 2 | **100.0%** |
| `crates/kuro-runtime/src/debug_console.rs` | 54 | 52 | **0** | 0 | 2 | **100.0%** |

---

## Stage A Visual Audit Follow-Ups (Queued for Stage B Round 1)

| ID | Stage | Sev | File:Line | Evidence | Planned Fix | Status |
| :--- | :---: | :---: | :--- | :--- | :--- | :---: |
| **A-01** | Stage A | P1 | `client-godot/shaders/map_surface.gdshader` | Shot `05_foreign_country_usa_en.png`: selecting USA washes its fill to flat silver-grey & hides fading label | Subtle `+12%` brightness lift + crisp golden rim instead of heavy white-grey mix | OPEN |
| **A-02** | Stage A | P2 | `crates/kuro-core/src/map_views.rs`, `map_renderer.gd` | Shot `04_mexico_deep_closeup_cdmx.png`: `ESTADO DE MÉXICO` and `CIUDAD DE MÉXICO` overlap slightly at `alt=2.2` | Offset Edomex Tier-2 label centroid west toward Toluca & scale Tier-2 font gently | OPEN |
| **A-03** | Stage A | P2 | `client-godot/scripts/map/map_renderer.gd` | Shot `01_globe_3d_overview_en.png`: `BRAZIL`/`ARGENTINA` clip tightly against sphere limb | Raise Tier-0 back-hemisphere fade threshold (`smoothstep(0.34, 0.52, n_sphere.y)`) | OPEN |

---

## Stage B Performance & Stress Baselines (Pre-Optimization Snapshot)

| Benchmark (`--release`) | Baseline `p50` | Baseline `p99` | Post-Opt `p50` | Post-Opt `p99` | Golden Checksum |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `step_day` (`80` locs, `44` active avg) | `900 ns` (`0.0009 ms`) | `4,100 ns` (`0.0041 ms`) | _TBD (Stage B R2)_ | _TBD (Stage B R2)_ | `8e24562594c3ebe2` |
| `step_day_world` (`15k` locs, `8,100` active avg) | `142,200 ns` (`0.1422 ms`) | `288,400 ns` (`0.2884 ms`) | _TBD (Stage B R2)_ | _TBD (Stage B R2)_ | `b06a4d1e859a0732` |
| `lut` (`280` unified entities) | `1,497 ns` (`0.0015 ms`) | `1,623 ns` (`0.0016 ms`) | _TBD (Stage B R2)_ | _TBD (Stage B R2)_ | `0ec453789751279f` |
| `pathfind` (`15k` nodes, `195`-hop ALT) | `19,300 ns` (`0.0193 ms`) | `61,200 ns` (`0.0612 ms`) | _TBD (Stage B R2)_ | _TBD (Stage B R2)_ | — |
| `load_mexico_compiled` (`84` + `196` `4096×2048` PNG) | `~20 ms` (`--release`) | `~50 ms` (`--debug`) | _TBD (Stage B R2)_ | _TBD (Stage B R2)_ | — |
| Godot LUT GPU upload | `15 µs` | `15 µs` | _TBD (Stage B R2)_ | _TBD (Stage B R2)_ | — |
| 10-year Golden Checksum (`new_phase0_demo`) | `56 ns/day` | — | _TBD (Stage B R2)_ | — | `98e40dd32ebafd9f` |
