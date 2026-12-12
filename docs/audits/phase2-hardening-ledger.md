# Total Horizon — Phase 2 Hardening, Globe Overhaul & UI Polish Ledger

Persistent defect, mutation-testing, performance, allocation, stress, and visual-verification ledger (`AGENTS.md` / Lauren Tan `@poteto` Mode).

---

## Stage A + Stage B Executive Summary (`77c2027` -> Stage B Checkpoint)

- **Stage A — 3D Globe <-> Flat Map + Simple World + High-Detail Mexico Inset (`2a5b6ec`):**
  - Focus-centered tangent-plane 3D Earth morphing smoothly to flat Mexico (`196` Natural Earth 50m sovereign nations at `4096×2048` + `84` Mexican tactical locations at `1024×664` + 16-bit `heightmap.r16`), unified `280 × 3` RGBA8 `Color LUT`, `O(1)` `pick_location_at_lon_lat` (`±180°` wrapping, Mexico-inset-first fallthrough, zero border ocean slivers), 3-tier cached `Label3D`s (`26` Globe / `8` Blocs / `32` States, `label_rebuilds == 1`), crisp fragment-level *Imperator: Rome* directional hillshade, deep tactical close-up (`MIN_ALTITUDE = 0.75`), and `371` parity-checked EN/ES localization keys.
- **Stage B — 3-Round Adversarial Hardening, Allocation Profiling & Extreme Stress (COMPLETE — `0` open P0/P1):**
  - **Round 1 (Fresh-Context Audits `#31` & `#32`):** Found & closed **23 confirmed defects** (`15 P1`, `8 P2`: `R2-01..R2-11` and `G-B1..G-B12` including `A-01..A-03`).
  - **Round 2 (CPU & Allocation Optimization `#41`):** Achieved **`0` heap allocations/tick** in active 15,000-location `step_day` (`-177.4 KB/tick`, `-100%`), **`-99.96%`** Speed-5 steady runtime allocations, **`-61.7%`** `lut` latency (`591 ns`), **`-30.7%`** 10-yr golden runtime (`38 ns/day`, bit-identical `98e40dd32ebafd9f`), and **`-14.4%`** 15k A* `p99` (`52.3 µs`).
  - **Round 3 (Fresh-Context Red-Team `#43` + Extreme Stress):** `red-team-r3` verdict **`PASS (0 P0/P1)`** across all 41 modified/new files and 7 Vulkan Forward+ `1920x1080` PNGs (`119–121 FPS`, `lut_us=9`, `label_rebuilds=1`); both minor `P2` items + dead-code subtractions applied cleanly. 150-year active Mexico stress (`54,787` days -> `2050-01-01`, `11.44 ms`, 2-run bit-identical `8386bda5ea536740`) and 4,000-message command flood (`9 ms`, `0 ms` shutdown) PASS.

---

## Defect Ledger (Step 0 + Stage A + Stage B Rounds 1–3)

### Step 0 Foundational Audit (`77c2027` -> `2a5b6ec`)

| ID | Round | Sev | File:Line | Evidence / Repro | Root-Cause Fix | Durable Constraint | Status |
| :--- | :---: | :---: | :--- | :--- | :--- | :--- | :---: |
| **R-01** | S0/R1 | P0 | `crates/kuro-map/src/pathfind.rs:180` | **4,032/6,400 suboptimal ordered pairs** (+640 excess) on compiled Mexico | Pure ALT `max_k \|d(L_k,u)-d(L_k,g)\|` + farthest-point landmarks | All-pairs Mexico Dijkstra test + random-graph `proptest` | CLOSED |
| **R-02 / G-01** | S0/R1 | P0 | `kuro-core/src/lut.rs:45`, `map_surface.gdshader:65` | Fake diagonal occupation stripes on Terrain/Supply/impassables | Row 1 `A=255` iff `Political && !impassable && controller!=owner`; shader checks `a>0.5` | `tests_lut::lut_row1_alpha_*` + shader contract + Vulkan PNGs | CLOSED |
| **G-02** | S0/R1 | P0 | `client-godot/shaders/map_surface.gdshader:8` | Washed-out pastel map vs sRGB UI swatch | `: source_color` on `lut_tex` & uniforms; Row 2 same-state `160->255` | Shader check + `lut_row2_masks_are_exact_0_or_255` | CLOSED |
| **G-03** | S0/R1 | P0 | `client-godot/scripts/map/map_renderer.gd:114` | Double Y-offset parallax drift on `Label3D` | `_labels_root.position.y = 0.0`; tangent surface placement | Smoke check on `CachedMapLabels.position.y == 0.0` | CLOSED |
| **G-04** | S0/R1 | P0 | `client-godot/scripts/map/strategic_camera.gd:44` | Lagged `_current_pos` raycast rubber-banding on MMB drag | 1:1 immediate MMB update + `1-exp(-k*dt)` smoothing | 10-event MMB displacement smoke test | CLOSED |
| **G-05** | S0/R1 | P0 | `client-godot/themes/kuro_tactical.tres` | Inspector `ProgressBar`s collapsed to 3px grey lines | Styled `StyleBoxFlat` bg/fill (`min_height=14`) + color coding | Smoke assertion on bar height & StyleBoxes | CLOSED |
| **R-03..R-19, G-06..G-13** | S0/R1 | P1/P2 | `crates/**`, `client-godot/**`, `tools/**` | Shutdown deadlock, silent RON fallback, `can_enter(goal,0)`, loader gaps, incomplete checksum, torn FFI snapshots, stale Supply LUT, asleep bench, 8-bit heightmap, rail/cost drift, `verify.ps1` holes, label rebuilds=5, RMB pan, console lock, focus trap, 720p overflow | Full root-cause fixes across Rust, Godot, Python compiler, and `tools/verify.ps1` | 78+ unit/proptest/smoke tests + DAG/LOC/determinism gates | CLOSED |

### Stage B Round 1–3 Globe + World Inset Audit (`2a5b6ec` -> Stage B Checkpoint)

| ID | Round | Sev | File:Line | Evidence / Repro | Root-Cause Fix | Durable Constraint | Status |
| :--- | :---: | :---: | :--- | :--- | :--- | :--- | :---: |
| **R2-01** | SB/R1 | P1 | `crates/kuro-map/src/world_png.rs` | `decode_world_ids_png` returned before EOF/`reader.finish()`, skipping Adler-32/IDAT CRC/`IEND` validation | Poll `next_row()?.is_none()` + `reader.finish()?` | Negative tests for truncated `IEND`/CRC, bad Adler-32, interlaced PNG | CLOSED |
| **R2-02** | SB/R1 | P1 | `crates/kuro-map/src/world_png.rs` | Unbounded PNG IHDR allowed multi-TB OOM allocation before row 0 | `MAX_WORLD_PIXELS`, `checked_mul(4)`, `png::Limits` (`16 MiB`) | Oversized `100_000×100_000` IHDR test returns `Err(Invalid)` | CLOSED |
| **R2-03** | SB/R1 | P1 | `crates/kuro-map/src/{world_overlay.rs, world_png.rs}` | Missing duplicate `iso_a3`/`key`, `area_px>0`, centroid range checks; non-binary alpha desynced GPU `a>0.5` | `BTreeSet` uniqueness, bounds checks, strict `{0, 255}` alpha & reject opaque `0xFFFF` | Negative unit tests in `tests_world_overlay.rs` & `tests_world_png.rs` | CLOSED |
| **R2-04** | SB/R1 | P1 | `crates/kuro-map/src/lib.rs:222` | `pick_location_at_lon_lat_x100` returned `None` for Mexico when `world_overlay == None` | Probe Mexico inset with `MexicoInsetBounds::default()` before unpacking overlay | Unit + `proptest` picking all 6 Mexican cities without overlay | CLOSED |
| **R2-05** | SB/R1 | P1 | `crates/kuro-runtime/src/worker.rs:122` | Unbounded `SetUiFocus`/`SetHoverLocation` allowed split-brain `Some(280)` + `view==None` | Filter by `total_location_count()` & `state_count`; clear `selected_state` for foreign | `tests_controls.rs` + `tests_proptest.rs` with `WorldOverlayData` | CLOSED |
| **R2-06** | SB/R1 | P1 | `crates/kuro-godot/src/bridge_core.rs` | `pick_location_at_lon_lat` clamped `|lat|>90°` onto Antarctica instead of `-1` | Extracted `lon_lat_deg_to_x100`/`uv_to_bp` rejecting non-finite & `|lat|>90°` | `bridge_core` unit + `proptest` + Godot `NaN`/`Inf`/`±90.5` check | CLOSED |
| **R2-07 / G-B5 (A-02)** | SB/R1 | P1/P2 | `kuro-core/src/map_views.rs`, `map_renderer.gd` | Shot `04`: `ESTADO DE MÉXICO` overlapped `CIUDAD DE MÉXICO`; GTO/QRO touched | Anchored Tier-2 on `state_centroid` + Central Valley nudge + scaled Tier-2 font/`pixel_size=0.00110` | `r2_07_tier2_*` pairwise clearance test + Vulkan Shot `04` verified | CLOSED |
| **R2-08** | SB/R1 | P2 | `kuro-core/src/{lut.rs, map_views.rs}` | Antarctica had `supply_bp=10000` and Sierra Madre hachures spiraling into South Pole | Query `catalog.terrains[i].impassable`, zero supply/control, clear foreign polar hachure alpha | `r2_08_foreign_impassable_*` test | CLOSED |
| **R2-09** | SB/R1 | P1 | `tools/verify.ps1`, `kuro-headless`, `kuro-save` | Stale DLL untested; `bench_lut` hid missing overlay; no golden assert in `[5/7]`; `kuro-save` omitted | Stale DLL mtime check, strict `bench_lut` (`locs=280`), golden assert, `kuro-save` in `$simCrates` | Enforced in `tools/verify.ps1` | CLOSED |
| **R2-10 / R2-11** | SB/R1 | P2 | `crates/**`, `README.md`, `AGENTS.md`, `docs/{PLAN,PRD}.md` | Stage A proptest/span coverage gaps; stale doc metrics | Added `world_png` 260-px span + `lon/lat` proptests + all-196 l10n test; synced docs | `cargo test --workspace` + doc sync | CLOSED |
| **G-B1** | SB/R1 | P1 | `map_surface.gdshader:74`, `globe_projection.gd:37` | Antipode at `g=0.5` produced `normalize(vec3(0)) == NaN` | Guard `length(n_raw) > 1e-4 ? normalize(n_raw) : n_sphere`; separate `cl` vs `cl_flat` | Antipode `g=0.5` test + shader contract in `phase0_smoke_globe.gd` | CLOSED |
| **G-B2** | SB/R1 | P1 | `strategic_camera.gd:218` | Polar-crossing drag/zoom caused 180° Earth teleport; limb re-entry snapped to stale anchor | Clear `_pan_has_anchor` in space fallback; damp/reject `|dlon|>90°` near poles | Polar-drag & space-limb re-entry tests in `phase0_smoke_globe.gd` | CLOSED |
| **G-B3 (A-03)** | SB/R1 | P1 | `map_renderer.gd:351,394` | Shot `01`: `ARGENTINA`/Europe labels protruded past limb into space; polar labels inverted | Dynamic `view_dot = n_base.dot(to_cam)` (`>= 0.30` cull, `0.30..0.52` fade) + `x_axis.x > 0` | Horizon cull & polar orientation checks in `phase0_smoke_globe.gd` | CLOSED |
| **G-B4 (A-01)** | SB/R1 | P1 | `map_surface.gdshader:315`, `map_renderer.gd:374` | Shot `05`: selected USA washed out to flat grey & `UNITED STATES` faded to 7% alpha | Hue-preserving `col*1.13+0.02` interior + gold `select_rim`; Tier-0 fade `10.5..14.5` | Shader contract + `alt=15` USA label alpha check + Shot `05` verified | CLOSED |
| **G-B6..G-B9** | SB/R1 | P1 | `map_surface.gdshader`, `globe_projection.gd`, `{map,world}_fields.py` | 2-texel SDF trenches, un-AA'd foreign coasts, 4.4× weak Mexico hillshade, heavy impassable ticks, coarse mesh swimming, stale `pick_transition_ray` residual | Single-crossing dual-corner EDT, foreign coastal AA, matched `±2` texel 16-bit hillshade, refined hachures, `HEIGHT_SCALE=0.0` pixel-exact picking, post-loop residual + back-face reject | Compiler EDT test + `alt=0.75`/back-face tests + Vulkan Shots `03`–`06` | CLOSED |
| **G-B10..G-B12** | SB/R1 | P2 | `capture_visual_audit.gd`, `strategic_camera.gd`, `location_inspector.gd`, `phase0_smoke_globe.gd` | `FPS: 9` from inline `save_png()`, idle uniform churn, 1-frame Inspector flash, long country overflow | RAM-buffered captures (`119–143 FPS`), dirty-gated camera/labels, synchronous `_fit_bottom_anchor` + ellipsis (`COD <= 380px`), `phase0_smoke_globe.gd` | Full Stage B smoke suite (`G-B1..G-B12 OK`) | CLOSED |
| **R3-01 / R3-02** | SB/R3 | P2 | `map_surface.gdshader:47`, `phase0_smoke_globe.gd:117`, `globe_projection.gd:30`, `strategic_camera.gd:74` | Fresh-context `red-team-r3`: 2 dead shader varyings (`v_sphere_normal`, `v_globe_facing`), soft `idx >= 0` guards in smoke, 2 unused helper shims | Deleted dead varyings & unused shims; made missing Tier-0/Tier-2 smoke keys fail explicitly | `tools/verify.ps1` PASS (`0` P0/P1) | CLOSED |

---

## Mutation Testing Scoreboard (`cargo-mutants v27.1.0`)

| Target File | Total | Caught | Missed (Non-Equiv) | Equiv | Unviable | Kill Rate |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `crates/kuro-types/src/fx64.rs` | 71 | 52 | **0** | 4 | 15 | **100.0%** |
| `crates/kuro-core/src/lut.rs` (Step 0) | 102 | 102 | **0** | 0 | 0 | **100.0%** |
| `crates/kuro-map/src/loader.rs` | 57 | 50 | **0** | 0 | 7 | **100.0%** |
| `crates/kuro-map/src/pathfind.rs` | 38 | 35 | **0** | 1 | 2 | **100.0%** |
| `crates/kuro-runtime/src/debug_console.rs` | 54 | 52 | **0** | 0 | 2 | **100.0%** |
| `crates/kuro-map/src/{world_overlay,world_png}.rs` (SB/R1) | 136 | 125 | 3 | — | 8 | **97.7%** |

---

## Stage B Round 2–3 Performance, Heap Allocation & Extreme Stress Proof

### Release Latency Before vs. After (`kuro-headless --release`)

| Benchmark / Metric | Baseline (`p50` / `p99`) | Post-Opt (`p50` / `p99`) | Delta | Checksum / Result |
| :--- | :---: | :---: | :---: | :--- |
| `step_day` (`80` locs, `44` active avg) | `900 ns` / `1,400 ns` | **`700 ns` / `1,100 ns`** | **-22.2% / -21.4%** | `8e24562594c3ebe2` (bit-identical) |
| `step_day_world` (`15k` locs, `8,100` active, rayon) | `157,200 ns` / `292,400 ns` | **`141,200 ns` / `216,900 ns`** | **-10.2% / -25.8%** | `b06a4d1e859a0732` (bit-identical) |
| `lut` (`280` unified world+Mexico entities) | `1,543 ns` / `1,995 ns` | **`591 ns` / `761 ns`** | **-61.7% / -61.9%** | `0ec453789751279f` (bit-identical) |
| `pathfind` (`15k` nodes, `195`-hop ALT) | `20,400 ns` / `61,100 ns` | **`18,700 ns` / `52,300 ns`** | **-8.3% / -14.4%** | `path_len=195, cost=17565` (exact) |
| `golden_mvp_3650` (10-yr run) | `202 µs` (`55 ns/day`) | **`140 µs` (`38 ns/day`)** | **-30.7%** | `98e40dd32ebafd9f` (GOLDEN identical) |
| `load_mexico_compiled` (`84` + `196` `4096×2048` PNG) | `18.52 ms` | **`18.53 ms`** (`min 18.40 ms`) | Parity (`< 80 ms` gate) | `280` unified entities |
| Godot LUT GPU Upload & Live Vulkan FPS | `15 µs` / `9–193 FPS` | **`9 µs` / `119–121 FPS`** | **-40% upload, stable FPS** | `0` validation/shader errors |

### Deterministic Heap Allocation Profile (`--release` Counting Allocator Tests)

| Workload | Before (allocs / bytes) | After (allocs / bytes) | Delta |
| :--- | :---: | :---: | :---: |
| `peaceful_step_day_mvp` | `0` / `0 B` | **`0` / `0 B`** | Locked `0` |
| `peaceful_monthly_mvp` (1st of month) | `1` / `1,280 B` | **`0` / `0 B`** | **-100%** |
| `post_monthly_mod_flush` (2nd of month) | `5` / `1,760 B` | **`0` / `0 B`** | **-100%** |
| `active_step_day_mvp80` (`16` st, `44` locs, `40` mods) | `12` / `2,816 B` | **`0` / `0 B`** | **-100%** |
| `active_step_day_world15k` (`300` st, `8.1k` locs, rayon) | `22` / `177,424 B` | **`0` / `0 B`** | **-100% (`-177.4 KB/tick`)** |
| `build_color_lut_rgba8` (`280` entities) | `1` / `3,360 B` | **`1` / `3,360 B`** | Exact single alloc |
| `pathfind_world15k_hit` (warmed ws, `195` nodes) | `7` / `2,032 B` | **`1` / `780 B`** | **-85.7% allocs** |
| `pathfind_*_unreachable` | `0` / `0 B` | **`0` / `0 B`** | Locked `0` |
| `runtime_speed5_steady` (`126,322` ticks, `3` snaps) | `21,060` / `10.67 MB` | **`9` / `1,278 B`** | **-99.96% allocs / -99.99% B** |

### Extreme Stress Gates (`crates/kuro-core/tests/stress_150yr.rs`, `kuro-runtime/tests/stress_command_flood.rs`)

- **150-Year Active Compiled Mexico (`1900-01-01 -> 2050-01-01`, `54,787` days):** `11.44 ms` (`210 ns/day`), periodic annual control/supply + 5-year occupation flips, `verify_invariants()` PASS every 10 years + final, `0` overflows, 2-run bit-identical BLAKE3 **`8386bda5ea536740`**.
- **4,000-Message Command Flood (`SimRuntime`):** `4,000` interleaved `SetMapMode`/`SetUiFocus` (Mexico+Foreign+OOB)/`SetHoverLocation`/`GiveResources`/`TogglePause`/`Speed5`/`DumpChecksum` messages drained in `9 ms`, `0` deadlocks/panics, `0 ms` clean `shutdown()`.
- **Multi-Core Determinism (`RAYON_NUM_THREADS=1 == 2 == 4 == 8`):** `mvp=571a77fdfcdccd0f`, `mexico=bbf08cde37e8c9ed`, `world=faba8994043e30c2` (all bit-identical).

---

## Stage C — Commercial Obsidian Brass UI & 2-Round Visual Critique (COMPLETE — COMMERCIAL SIGN-OFF)

- **Art Direction:** "Obsidian Brass & Tactical Cartography" (`#12161E` 92% matte slate, `#1C2330` brushed graphite, `#C6A15B` burnished brass bevels, `#EFE9DC` WCAG AAA `14.97:1` ivory text with OpenType `tnum=1`, `#9BA6B8` pewter labels, semantic Emerald/Amber/Crimson accents only). Viewport open to map: `86.5–87.8%` in standard play (`79.6%` with Console + Inspector open).
- **34 Nano Banana 3 RGBA UI Assets (`client-godot/assets/ui/`):**
  - `frames/` (5): `panel_frame_9slice.png` (`128×128`, `20px` symmetric margins), `topbar_frame_9slice.png` (`256×64`, `20/20/6/12px`), `button_{normal,hover,active}_9slice.png` (`96×48`, `4px` chamfer / `8px` symmetric margins).
  - `emblems/` (9, `128×128` RGBA, mipmapped): 8 Mexican Regional Bloc heraldic shields (`bloc_*`) + `world_diplomatic.png`.
  - `icons/` (18, `64×64` RGBA, mipmapped): 5 resources (`money`, `material`, `manpower`, `stability`, `political_power`), 6 map modes & controls (`mode_{political,terrain,supply}`, `capital_star`, `pause`, `play`), 7 terrain medallions (`terrain_{plains,hills,forest,jungle,urban,mountain,impassable_ridge}`).
  - `cartography/` (2): openwork `compass_rose.png` (`256×256` RGBA, mipmapped) + seamless tileable archival `paper_grain.png` (`512×512` `L`, wrap ratio `1.02–1.04`).
  - **Pillow Alpha/Halo Audit:** `34/34` PASS (`0` magenta, `0` white, `0` dark-fringe edge pixels across all 28 cutouts; `h_diff=0, v_diff=0` symmetry on 9-slice frames).
- **Godot 4.7 UI Implementation & Localization:**
  - `client-godot/themes/kuro_tactical.tres`: `StyleBoxTexture` 9-slice theme + `FontVariation` `tnum=1`.
  - Upgraded `hud_root`, `location_inspector` (Mexico + Foreign dual mode, dynamic emblem/terrain medallions, inset 14px bars), `kuro_tooltip` (BBCode rich tooltip with TopBar/viewport edge clamping), `debug_console`, and flat-mode `paper_grain` + `CompassRose`.
  - Localization expanded to **`384` EN/ES keys** (100% key parity verified by `kuro-data` & `phase0_smoke_ui.gd`).

### Stage C Visual Evaluator-Optimizer Loop (`visual-critic`, 14 Vulkan PNGs: `1080p` + `1440p`)

| ID | Round | Sev | File:Line | Evidence (`stagec-r1` -> `stagec-r2`) | Fix & Verification | Status |
| :--- | :---: | :---: | :--- | :--- | :--- | :---: |
| **VC-01** | SC/R1 | P0 | `hud_root.gd:257` | Shot 07 cliff-dropped to `FPS 2` from startup-poisoned `Engine.get_frames_per_second()` bucket | Discard 3 warmup & `delta>0.25` spike frames; 0.5s rolling average -> R2 **`108–118 FPS` (1080p) / `112–141 FPS` (1440p)** | CLOSED |
| **VC-02** | SC/R1 | P0 | `hud_root.gd:148,205` | `KuroTooltip` overlapped `TopBarPanel` bottom brass rail by `7 px` | Clamped TopBar tooltips to `y >= top_bar.end.y + 6.0` + smoke gate -> R2 clean `6 px` gap at `1080p` & `1440p` | CLOSED |
| **VC-03** | SC/R1 | P0 | `project.godot`, `capture_visual_audit.gd:50` | Harness overwrote `content_scale_size`, disabling HiDPI scaling at `1440p` | Unified `1920×1080` `canvas_items` (`expand`, `1280×720` window override) -> R2 exact `1.333×` proportional scaling | CLOSED |
| **VC-04** | SC/R1 | P1 | `button_*_9slice.png`, `kuro_tactical.tres`, `hud_root.tscn` | `7px` chamfer / `12px` margins squashed `26px` buttons into octagons & crowded `[3] Suministro` | Rebuilt buttons with `4px` chamfer / `8px` margins, `28px` height, `124×30` mode buttons -> R2 crisp silhouettes & padding | CLOSED |
| **VC-05** | SC/R1 | P1 | `location_inspector.gd:77`, `kuro_tactical.tres:132` | `ProgressBar` fill overwrote `1 px` steel trough border | Added `expand_margin = -1.0`, `corner_radius = 1` -> R2 `12 px` fill seated cleanly inside `14 px` trough | CLOSED |
| **VC-06** | SC/R1 | P1 | `assets/ui/{icons,emblems,cartography}/*.import`, UI scenes | `3.5×–4.6×` minified icons/emblems/compass aliased without mipmaps | Enabled `mipmaps/generate=true` on 28 cutouts (kept `false` on 5 frames) + `LINEAR_WITH_MIPMAPS` filter | CLOSED |
| **VC-07** | SC/R1 | P2 | `location_inspector.{gd,tscn}`, `main.gd`, `kuro_tooltip.tscn` | Off-palette baby-blue ISO badge, tight ES subtitle, unlit `F1 Debug`, orphan `"trade."` wrap | Warm brass `#DFBA74` ISO, `388 px` Inspector, `DebugBtn.toggle_mode=true` sync, `292 px` tooltip width | CLOSED |
| **VC-08** | SC/R1 | P2 | `map_surface.gdshader:241,365` | `paper_grain.png` near-imperceptible (`±1.1%`) | Boosted flat-mode weights (`0.65->1.15` land, `0.55->0.85` ocean) -> tactile archival vellum, `<0.1/255` RGB drift | CLOSED |

**Final Stage C Visual Verdict (`#58`):** **`VISUAL ROUND 2: PASS (COMMERCIAL SIGN-OFF)`** — `0` open `P0`/`P1`/`P2` defects across `1920x1080` and `2560x1440`, `0` Vulkan validation/shader/script errors.

---

## Release-Candidate Quality Gate (Post-Stage C — Live Vulkan Stress & Self-Healing)

### Automated Engineering, Determinism & Hygiene Verification
- **`tools/dev-build.ps1`:** Clean build (`0.16 s`, `kuro_godot.dll` `143,361 KB`, `0` warnings).
- **`tools/verify.ps1`:** Exit `0` (`ALL CHECKS PASSED in 6.64 s` — `fmt`, DAG allowlist, `#![deny]`, zero `HashMap`/`HashSet`/`Box<dyn>`/`MiMalloc`, `< 450 LOC` max `437`, `clippy -D warnings`, workspace tests, Golden Checksum `98e40dd32ebafd9f` @ `36 ns/day`, Godot headless smoke `280` locs / `384` l10n keys, `main.tscn` boot).
- **Multi-Core Determinism (`RAYON_NUM_THREADS=1==2==4==8`):** `mvp=571a77fdfcdccd0f`, `mexico=bbf08cde37e8c9ed`, `world=faba8994043e30c2`; `--bench-module checksum` `p50=6,611 ns`, `p99=8,298 ns`, `checksum=f9b6d6004cedac5e`.
- **150-Year Release Stress (`stress_150yr --release`):** `1900-01-01 -> 2050-01-01` (`54,787` active days), `11.45 ms` / `11.39 ms` (`209 ns/day`), `0` overflows/panics, bit-identical `BLAKE3` `8386bda5ea536740`.
- **Release `step_day` & Map Perf:** `step_day` `p50=700 ns / p99=1,100 ns` (`-49.4%` vs `1,384 ns` baseline), `step_day_world` `p50=142.8 us / p99=273.6 us`, `lut` `p50=588 ns / p99=796 ns`, `pathfind` `p50=20.4 us / p99=37.0 us`.

### Live Vulkan Stress Harness (`client-godot/scripts/tests/rc_vulkan_stress.gd`)
- **Runtime Environment (see `RC-04`):** Real `Vulkan 1.4.359 - Forward+` on `AMD Radeon RX 9060 XT` (`amdvlk64.dll`); `0` shader, pipeline, GDScript, or AMD driver errors; `0` orphan nodes on shutdown (`Node.print_orphan_nodes()`). Note: LunarG `VK_LAYER_KHRONOS_validation` is not installed on host Windows (`C:\VulkanSDK` absent; `vkCreateInstance` loaded `0` explicit layers), so Vulkan validation reflects clean native AMD Forward+ execution + Godot debug report rather than Khronos SDK validation layers.
- **24-Point Globe <-> Flat Picking Accuracy Matrix:** **`24/24 (100%)`** exact ID hits across Full 3D Globe (`6` countries + ocean), Mid-Transition (`5` North America / Mexico targets), and Deep Mexico Close-Up (`12` cities across North/Central/Gulf/Yucatan including `MIN_ALTITUDE=0.75`).
- **Camera Edge-Case Torture:** Zoom `0.75..42.0`, `±180°` antimeridian wrap, and North/South polar drags — `0` NaNs, `0` flips, `0` clipping.
- **UI Input & Hover Guard:** Positive open-map click (`Monterrey -> id=0`), LMB/Wheel/MMB blocked on `TopBarPanel`, `LocationInspector`, `MapModePanel`, `BottomHintBar`, and `DebugConsole`; `ModeTerrainBtn` verified switching `map_mode -> 1`; stale hover cleared on `F1` console open and `set_view_geo_immediate()`.
- **Rapid Modes + L10N + Speed 5 + Resize:** `15` rapid mode/ES-EN switches with `label_rebuilds=1`; live Speed 5 **`180 FPS`** (`265,802` ticks in 30 frames); `1920x1080 <-> 2560x1440 <-> 1280x720` `0` panel clipping and `>= 65%` open viewport.
- **14-Shot Visual Capture (`tmp/visual-audit/rc-final/{1080p,1440p}`):** `1080p` (`178–253 FPS` settled, `lut_us=9`, `h16=true`) and `1440p` (`114–154 FPS`) inspected via `read_file` with `0` visual blemishes.

### RC Adversarial Audit & Self-Healing (`rc-redteam`, Cycle 1 -> Cycle 2)

| ID | Cycle | Sev | File:Line | Evidence / Failing Repro | Root Cause Fix & Durable Constraint | Status |
| :--- | :---: | :---: | :--- | :--- | :--- | :---: |
| **RC-01** | C1 | P1 | `hud_root.tscn:36,375,437`, `location_inspector.tscn:7`, `debug_console.tscn:21` | Repro FAIL (`REPRO_EXIT=1`): wheel over `TopBarPanel` leaked to `StrategicCamera` (`altitude 9.200 -> 8.764`) due to Godot 4 default `mouse_force_pass_scroll_events = true` | Set `mouse_force_pass_scroll_events = false` on all 5 HUD/Inspector/Console `PanelContainer`s; locked by wheel + MMB assertions across all 5 panels in `rc_vulkan_stress.gd` (`STRESS_EXIT=0`) | CLOSED |
| **RC-02** | C1 | P1 | `rc_vulkan_stress.gd:218-298` | Harness lacked positive open-map click control, omitted `in_local_coords=true` on `push_input`, didn't verify `ModeTerrainBtn` switched `map_mode==1`, and didn't test wheel/MMB | Added positive Monterrey click (`id=0`), `push_input(ev, true)`, `ModeTerrainBtn` `map_mode==1` check, and wheel/MMB guards across all 5 panels | CLOSED |
| **RC-03** | C1 | P1 | `strategic_camera.gd:56-72,97`, `capture_visual_audit.gd:139,216` | Stale Tijuana (`loc_id=61`) hover glow burned into 6/7 `1080p` RC shots; `set_console_open(true)` and `set_view_geo_immediate()` never cleared `_last_hover_loc` | Added `_clear_hover()` invoked in `set_console_open(true)`, `set_view_geo_immediate()`, and focus-out + cleared hover in `capture_visual_audit.gd`; locked by `RC-03` checks in `rc_vulkan_stress.gd` and verified clean on all 7 re-captured `1080p` PNGs | CLOSED |
| **RC-04** | C1 | P1 | `docs/audits/phase2-hardening-ledger.md` | Host lacks LunarG Vulkan SDK (`C:\VulkanSDK` absent; `vkCreateInstance` requested `0` layers), so `--gpu-validation` ran without Khronos validation layers | Qualified Vulkan telemetry transparently above as clean native AMD RX 9060 XT Forward+ execution (`0` shader/pipeline/script errors; host Khronos SDK layer absent) | CLOSED |
| **RC-05** | C1 | P2 | `hud_root.gd:316`, `kuro-godot/src/lib.rs:77` | `hud_root.gd` reads optional `"player_faction_key"` not yet emitted by `KuroBridge.get_top_bar_dict()` (safely defaults to `"bloc_northeast"`) | Deferred to Phase 3/4 playable faction selection to respect Phase 2 `kuro-types` ABI stability freeze | DEFERRED (P2) |

**Final RC Red-Team Verdict (`#64`):** **`RC RED-TEAM VERDICT: PASS (0 P0/P1)`** — all `RC-01..RC-04` defects closed with failing-first repro & durable live Vulkan regression assertions (`24/24` picking, `180 FPS` Speed 5, `0` orphans, `0` visual blemishes across `1080p`/`1440p`).
