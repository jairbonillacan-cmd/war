# PRD — Product Requirements Document (`v3.2` — Lean MVP)
## Total Horizon — Playable Mexico Base (`v0.1`) → Modular World Expansion (`1900–2100+`)

| Field | Value |
| :--- | :--- |
| **Game** | **Total Horizon** |
| **Studio** | **Devand** |
| **Engine** | **Kuro Engine** (`kuro-types`, `kuro-core`, `kuro-runtime` in pure Rust + thin Godot 4.7 `kuro-godot` adapter) |
| **Repository** | [`war`](https://github.com/jairbonillacan-cmd/war) (Public GitHub, 100% English engineering standard) |
| **PRD Version** | `3.2` (Aligned with `ADR-001..014`, `AGENTS.md`, and 15 industry benchmarks) |
| **Team** | 1 Solo Developer (**Devand**) + AI Agents |
| **Lean MVP `v0.1` Target** | **~10–12 weeks** (5 Phases · 22 atomic polishable tasks in [PLAN.md](PLAN.md)) |
| **Timeline Horizon** | **`1900–2100`** base, infinitely extensible (`2100 → ∞`) via data packs and mods |

---

## 1. Product Philosophy

Total Horizon synthesizes proven GSG strengths while actively rejecting bloat:
- **Warfare & Armament Depth (HOI4 + *Old World Blues* Mexico):** Frontlines, encirclements, logistics, production efficiency, weapon model design, and distinct regional Mexican factions with fast pacing and low unit counts.
- **Geographic Clarity (*Europa Universalis V*):** Hybrid 3D ↔ 2D map, 4-tier hierarchy (`Location → State → MacroRegion → Nation`), color-adopted impassable mountains, and **State Capital Auto-Capture**.
- **Zero Menu Fatigue (*Age of History 3* / *Civilization* / *Panzer Corps*):** Approachable 4-tab UI, transparent hover **Combat Forecast** before attacking, understandable in `< 10` minutes — avoiding AoH3's "blank slate" feel through distinct bloc traits and Mexican events.
- **Zero Late-Game Lag (*Project Alice* / *OpenVic* / *Imperator* / *Vic3 DD #76* / *Factorio*):** Pure-Rust SoA tables, Split Borrow Views, sleep states, dirty-flagged cached modifiers, 2-texture GPU LUT indirection, lock-free `kuro-runtime`, and `F1` debug console.

---

## 2. Exact Lean MVP `v0.1` Content Budget

| Dimension | Exact `v0.1` Scope (Locked) | Deferred Modular Expansions |
| :--- | :--- | :--- |
| **Map** | Dual-resolution **3D Globe ↔ Flat Map**: **Simple World (`196` Natural Earth nations)** + **High-Detail Mexico Inset (`32` States, `80` playable locs, `4` Sierra Madre impassables = `84`; `280` unified LUT)** | `v0.2`: ~195 Mexico locs + 30 sea zones · `v1.0`: Full playable World (~15k locs) |
| **Scenario** | `1` polished scenario: ***Fragmented Mexico (8 Regional Blocs with unique traits)*** | `v0.2`: *United Mexico*, *1910 Revolution*, *32 Free States* |
| **Map Modes** | `3` (`Political`, `Terrain`, `Supply`) | `v0.2`: `6` (+ `Control`, `Economy`, `Population`) |
| **Warfare Domain** | `1` (**Land Warfare** polished end-to-end) | `v0.3`: Air & Coastal Naval · `v1.0`: Nuclear / Cyber / Orbital |
| **Weapons & Designer** | `3` land families (`Infantry`, `Artillery`, `Armor`) + **3-axis designer** | `v0.2`: 4th axis + modules + 4 doctrines · `v0.3`: 6 families |
| **Economy & Politics** | `3` resources · `4` buildings · `3` national laws · simple State population & Control | `v0.2`: 6 resources, 10 buildings, 6 laws, 5 Power Blocs, 4 Ministers |
| **Technology** | `3` branches × `3` generations + `1` repeatable `2100+` node (**10 tech nodes total**) | `v0.2`: 6 branches `1900–2100` · `v1.0+`: Post-2100 `EraPacks` |
| **International Politics** | On-map diplomacy + `1` unified `OffMap` **External Market** | `v0.2`: 5 Off-Map Powers (USA, Europe, Asia, LatAm, UN) |
| **Mexican Events** | **`18` curated events** (`6` categories × `3`, incl. `3` two-step chains) | `v0.2`: `80–120` events + Fluent `.ftl` + optional Luau |
| **UI, AI & Persistence** | `4` clean tabs, `F1` debug console, 2-tier Read-Only Utility AI, atomic `.kurosave` | `v0.2/v0.3`: 6 tabs, lockable tooltips, audio, Timelapse, 3-tier AI |

---

## 3. Core Gameplay Loop (`v0.1`)

```mermaid
flowchart LR
    DEV["1. Govern & Build\n(32 States · 4 Buildings\n3 Laws · 3 Resources)"] --> ARM["2. Research & Arm\n(10 Techs · 3 Families\n3-Axis Designer · Factories)"]
    ARM --> DIPLO["3. Diplomacy & Events\n(Alliances · External Market\n18 Curated Mexico Events)"]
    DIPLO --> WAR["4. Land Warfare\n(Corps · Combat Forecast\nSupply · EU5 Auto-Capture)"]
    WAR --> PEACE["5. Peace & Integrate\n(Annex States · Raise Control\nPrepare Next Campaign)"]
    PEACE --> DEV
```

---

## 4. Mexico Map & 8 Regional Blocs (`v0.1`)

- **Organic Map Generation (`tools/map-compiler`, ADR-003):** Loads the **32 official INEGI state polygons** + **CEM/SRTM elevation** and subdivides each state using **Constrained Voronoi seeded at real cities + 1–2 Lloyd Relaxation passes** (Red Blob Games), generating `map_ids.r16ui`, `heightmap.r16`, `borders_sdf.png`, `map_graph.csr`, and shared border polylines.
- **EU5 State Capital Auto-Capture:** Occupying a State's capital with no active enemy `Fortification >= 1` remaining in that State automatically captures its uncontested locations after **10 days**.
- **8 Distinct Starting Blocs (`.ron` modifiers — zero bespoke Rust code):**

| # | Regional Bloc | States Included | Locs (approx.) | Starting Identity Trait (`.ron`) |
| :-: | :--- | :--- | :-: | :--- |
| **1** | **Northeast** (*Monterrey*) | Nuevo Leon, Tamaulipas | ~5 | Steel & heavy arms hub · **`+15%` military factory output** |
| **2** | **Central Highlands** (*CDMX*) | CDMX, Edomex, Puebla, Hidalgo, Morelos, Tlaxcala | ~10 | Demographic & research center · **`+20%` research speed, `+10%` manpower** |
| **3** | **Gulf & South** (*Veracruz*) | Veracruz, Tabasco, Oaxaca, Guerrero, Chiapas | ~15 | Energy & defensive terrain · **`+20%` Industrial Material, `+10%` jungle/mountain defense** |
| **4** | **North** (*Chihuahua*) | Chihuahua, Coahuila, Durango, Zacatecas | ~13 | Plains, rail & maneuver · **`+15%` Corps speed in plains** |
| **5** | **West** (*Guadalajara*) | Jalisco, Nayarit, Colima, Michoacan | ~9 | Balanced industrial growth · **`+15%` construction speed** |
| **6** | **Bajio** (*Queretaro/Leon*) | Guanajuato, Queretaro, Aguascalientes, SLP | ~7 | Central logistics & manufacturing · **`+15%` base production efficiency** |
| **7** | **Northwest** (*Hermosillo/Tijuana*) | BC, BCS, Sonora, Sinaloa | ~11 | Border trade & reach · **`-15%` External Market prices, `+10%` supply range** |
| **8** | **Yucatan Peninsula** (*Merida*) | Campeche, Yucatan, Quintana Roo | ~8 | High cohesion & stability · **`+15%` Stability/Control growth, `+10%` tax income** |

---

## 5. Functional Requirements (`FR-01`..`FR-08`)

### `FR-01` — 3D Globe ↔ Flat Map + Simple World + High-Detail Mexico Inset (`ADR-003`, `ADR-004`)
- Real Godot 4 `Node3D` focus-centered tangent surface transitioning smoothly between a full 3D Earth globe (`196` Natural Earth nations) and a flat tactical Mexico inset (`32` states, `84` locations), with subtle vertex relief and crisp fragment-level hillshade.
- Unified Imperator/Intel 2-texture indirection (`world_ids.png` + `map_ids.png` → `280 × 3` RGBA8 `Color LUT`: Primary, Secondary occupation stripes, Highlight/impassable mask) + dual precomputed SDF borders (`fwidth()`).
- O(1) lock-free unified geographic picking via `KuroBridge::pick_location_at_lon_lat(lon_deg, lat_deg)` (and `pick_location_at_uv(u, v)`) reading immutable `Arc<MapStaticData>` with `±180°` wrapping and foreign country inspection.
- **3 instant map modes (Keys `1`–`3`):** `Political`, `Terrain`, `Supply`. **3-tier cached map labels** (Tier 0 Globe nations, Tier 1 8 Mexican Blocs, Tier 2 32 Mexican States) recalculate ONLY on `labels_version` change (Victoria 3 DD #76 lesson).

### `FR-02` — Polished Land Warfare, Combat Forecast, and Logistics (`ADR-005`)
- **Operational Corps (`CorpsId`):** 3–5 brigades (`Infantry`, `Artillery`, `Armor`). Direct orders (right-click / Shift-queue) + simple Assisted Frontline (`Defend` / `Attack`) with clear war border ribbons.
- **Hover Combat Forecast (*Panzer Corps* clarity):** Hovering an adjacent enemy with Corps selected previews `Clear Advantage / Contested / Disadvantage` and top 3 modifiers using the exact same pure `evaluate_combat_modifiers()` function as active battles.
- **Transparent Modifiers:** Terrain (`Plains 0%`, `Hills -15%`, `Forest/Jungle -25%`, `Urban -30%`, `Mountain -40%`), Entrenchment (`+2.5%/day` up to `+25%`), Fortification (`+15%/level`, 1–3), Flanking (`+15%` per extra direction), Supply (`< 50%` up to `-50%`; `0%` drains organization daily until **encirclement surrender**, capturing 35% of enemy equipment).

### `FR-03` — Weapons Development & Production (`ADR-005`)
- **3 Land Weapon Families** in `.ron`: `Infantry`, `Artillery`, `Armor`.
- **Simple 3-Axis Weapon Designer:** Name custom national models (e.g., *Jaguar Mk.I Tank*) allocating Design Points across `Attack`, `Defense/Armor`, and `Mass Production` (lower cost).
- **Production Lines & Anti-Bloat Stockpile:** Military Factories build active models (`40% → 100%` line efficiency over 90 days) into a fixed-size consolidated `stockpile[Family][TierBucket]` that automatically reinforces fighting Corps.

### `FR-04` — Country Administration, Construction, Laws, and Technology
- **3 Resources:** `Money`, `Industrial Material`, `Manpower`.
- **4 Buildings:** `Civilian Factory`, `Military Factory`, `Infrastructure/Rail` (State level), and `Fortification` (Location level).
- **3 National Laws (1 click, Political Power cost):** `Taxes` (`Low / Balanced / High`), `Conscription` (`Volunteer / Conscription / Total`), `Economy` (`Civilian / Mixed / War`).
- **Territorial Control (`0–100%`):** Newly annexed States start at `30%` and converge monthly toward `100%` based on Infrastructure and Stability.
- **10-Node Tech Tree (`data/tech/*.ron`):** 3 branches (`Infantry`, `Artillery & Armor`, `Industry & Logistics`) × 3 generations + **1 repeatable frontier node (`repeatable: true`)** proving unbounded `2100+` progression.

### `FR-05` — Diplomacy & External Market (`ADR-007`)
- **On-Map Diplomacy:** Relations (`-100..+100`), `Military Alliance`, `Declare War`, transparent `Warscore (0–100%)`, automatic capitulation at `>= 75%` State Capitals lost, and **Simple Peace Treaty** (annex occupied States or White Peace).
- **External Market (`TerritoryPresence::OffMap`):** Buy/sell weapon batches and Industrial Material for Money using the exact data model that expands to 5 Off-Map Powers in `v0.2` and physical World nations in `v1.0`.

### `FR-06` — Data-Driven Mexico Event Engine (`18` Curated Events, `ADR-006`)
- `.ron` event specs compiled at startup into integer Bytecode triggers with `cooldown_days`, `ScheduleEvent` chains, and an Event Pacing Director (~1 event every 3–5 months).
- **`18` curated Mexican events in `v0.1`** (`6` categories × `3`, incl. `3` two-step chains):
  1. *Political (3):* Regional Fiscal Reform, Governors' Pact, Cabinet Crisis.
  2. *Military & Weapons (3):* National Prototype Weapon *(chain)*, Military Academy, Command Loyalty.
  3. *Economic (3):* Industrial/Steel Boom, Energy Discovery, Rail Strike.
  4. *Natural Disasters (3):* Major Earthquake *(reconstruction chain)*, Coastal Hurricane, Regional Drought.
  5. *Infrastructure (3):* Strategic Rail Corridor *(chain)*, Highway Modernization, Factory Expansion.
  6. *External Diplomacy (3):* Foreign Arms Offer, Foreign Trade Investment, Border Tariff Pressure.
- Player-facing strings live in `data/localization/es/` and `data/localization/en/`.

### `FR-07` — Pure Read-Only 2-Tier Utility AI (`ADR-008`, `ADR-013`)
- `kuro-ai` strictly receives `&WorldState` (never `&mut WorldState`) and emits validated `KuroCommand`s.
- Dave Mark math (`utility.rs`, ~120 LOC in `Fx64`): normalized considerations with `0` veto, 4 response curves, compensation factor, and **`+12%` Momentum** anti-strobing.
- *Monthly Strategist* (buildings, weapons, tech, war/peace) + *Daily Tactician* (border defense, opportunistic attacks, capital protection).

### `FR-08` — Reactive 4-Tab UI, `F1` Console, and Atomic Saves (`ADR-010`, `ADR-011`)
- **Top Bar:** Money (`+balance`), Industrial Material, Manpower, Stability, Political Power, Date, Clock (`Space`, `1–5`), FPS/Tick telemetry, and Checksum.
- **4 Primary Tabs (max 1 open, redraw only if visible):** `Country & Laws`, `Weapons & Tech`, `Diplomacy & Market`, `Army`.
- **Contextual UI:** State/Location Inspector, Combat Card, Event Modal, and **Jomini-style `F1` Debug Console** (`help`, `observe`, `reload_data`, `dump_checksum`, `speed`, `pause`, `ping`, `give_resources`, `fire_event`, `pick`, `toggle_debug_ids`).
- **Atomic `.kurosave` Persistence:** `postcard + zstd` (`< 40 ms`), 1 manual slot + 1 annual autosave.

---

## 6. Non-Functional Requirements (`NFR-01`..`NFR-08`)

| ID | Quantitative Target |
| :--- | :--- |
| **NFR-01** | **Simulation Speed:** `p99 < 0.20 ms/day` in Mexico MVP (`~80` locs) and `< 1.5 ms/day` on synthetic 15,000-location World benchmark (sleep states + dirty modifiers + `mimalloc` in CLI). |
| **NFR-02** | **Frame Rate:** `>= 60 FPS` minimum / `120 FPS` target in Godot 4 at Speed 5 (lock-free `kuro-runtime` + `ArcSwap`, cached map labels, zero hidden UI churn). |
| **NFR-03** | **Determinism (Factorio FFF #415):** Bit-identical `BLAKE3` checksum across `RAYON_NUM_THREADS=1 == 2 == 4 == 8`, Golden Checksum test, and `save + load` round-trips. |
| **NFR-04** | **Persistence:** Atomic `.kurosave` write/load in `< 40 ms` with zero corruption risk. |
| **NFR-05** | **Unbounded Timeline (`1900 → ∞`):** `SimDate(i64)` calendar passing a 150-year headless stress run with zero overflow and flat tick latency. |
| **NFR-06** | **100% Data-Driven & Swappable Seams:** All content in `data/*.ron`; `kuro-types` stable ABI; 5 swappable seams enforced by the Cargo crate DAG (`ADR-013`). |
| **NFR-07** | **Zero-Slop Code Quality (`ADR-014`):** 100% English engineering repo, `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::float_arithmetic)]` on simulation crates, modules `< 450 LOC`, 0 panics in 20-year AI runs. |
| **NFR-08** | **Verification & Debug Tooling:** `tools/verify.ps1` (`fmt`, `clippy`, tests, per-module benchmarks, Godot 4.7 live boot) exits `0` in `< 10 s`; `F1` console active from Phase 0. |

---

## 7. Lean MVP `v0.1` Definition of Done

`v0.1` ships when ALL 5 conditions are proven empirically:
1. Real 3D Globe ↔ Flat Map (196 Simple World nations + High-Detail Mexico inset: 32 States, 80 playable locations, 4 impassables; 280 unified LUT) runs at `>= 60–120 FPS` with subtle fragment hillshade, 3 map modes, 3-tier cached labels, and O(1) geographic picking.
2. All 8 Regional Blocs play distinctly via `.ron` traits; player can construct all 4 buildings, enact all 3 laws, research all 10 tech nodes (including repeatable `2100+`), and design + produce custom weapon models.
3. Hover Combat Forecast, encirclement surrenders, rail/hub supply, EU5 State Capital auto-capture, External Market trading, all 18 Mexican events, and State-annexing Peace Treaties work end-to-end.
4. Read-only `kuro-ai` plays a credible 20-year campaign with zero strobing and zero hidden cheats.
5. `tools/verify.ps1` exits `0` (Rust tests, Golden Checksum, `1==2==4==8` determinism, save round-trip, `< 0.20 ms/day` benchmark, 150-year stress test, and live Godot 4.7 smoke + boot verification).
