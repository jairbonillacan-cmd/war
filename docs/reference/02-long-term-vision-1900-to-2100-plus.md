# Long-Term Vision: 1900 → 2100+ Global Grand Strategy (`v1.0+`)

**Studio:** Devand · **Game:** Total Horizon · **Engine:** Kuro Engine  
**Scope Note:** This document defines the post-MVP global architecture (`v1.0+`). **Nothing here enters Lean MVP `v0.1`** (which remains strictly locked to [PRD.md](../PRD.md) and [PLAN.md](../PLAN.md): Mexico ~80 locations, 5 Phases, 22 Tasks). All `v0.1` data schemas and crate seams ([ADR-006](../adr/ADR-006-data-driven-events-and-post-2100-extensibility.md), [ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)) are already structured so these capabilities plug in without rewriting `kuro-core`.

---

## 1. Progressive Roadmap (`v0.1 → v1.0+`)

| Milestone | Map Scope | Core Gameplay Additions | Engine Seams Exercised |
| :--- | :--- | :--- | :--- |
| **`v0.1` Lean MVP** | Mexico (~80 land locs, 32 States) | Land Corps, 3×3 Weapon Designer, 10 Techs, 18 MX Events, 1 External Market, 2-Tier Utility AI | Base 10-crate DAG, `kuro-runtime`, LUT + SDF |
| **`v0.2` Mexico Complete** | Mexico (~195 locs + sea zones) | Air & Naval warfare, Supply Corridors, 5 Off-Map Powers, 60–100 MX Events, 3-Tier AI + Influence Maps, optional Luau | `kuro-ai`, `kuro-script`, `kuro-data` |
| **`v0.3` Visual Polish** | Mexico (~195 locs) | Dirty-Region Compute JFA borders, animated 3D Corps models, Timelapse replay, Steam/Release polish | `kuro-godot`, `kuro-save` |
| **`v1.0` World 1900–2100** | Global (~8,000–15,000 locs) | 6 Historical-to-Future Eras, Nuclear Escalation Ladder, UN/NATO/Blocs, Gray-Zone/Proxy Wars, HPA\* pathfinding | `kuro-map` (HPA\*), Off-Map → On-Map promotion |
| **`v1.1+` Endless `2100 → ∞`** | Global + Near-Earth/Orbital | Community & official `EraPack` mods (`2100–2300+`), procedural late-game crises, dynamic coalitions | `EraDefinition` data packs (`kuro-data`) |

---

## 2. Six-Era Progression Blueprint (`1900 → ∞`)

Because `SimDate(i64)` counts integer days from `1900-01-01` with zero hard-coded end date ([ADR-002](../adr/ADR-002-dod-soa-simulation-and-fx64-determinism.md)) and every technology, weapon family, unit class, and event loads from `EraPack` `.ron` manifests ([ADR-006](../adr/ADR-006-data-driven-events-and-post-2100-extensibility.md)), eras flow seamlessly:

| Era | Years | Warfare Signature | Weapon Designer Unlocks | Political & Economic Theme |
| :-: | :---: | :--- | :--- | :--- |
| **I. Industrial Empires** | `1900–1918` | Rail mobilization, artillery trenches, dreadnoughts | Bolt-action rifles, field guns, early armor, biplanes | Railroads, telegraph, agrarian-to-industrial transition |
| **II. Total War** | `1919–1945` | Armored spearheads, strategic bombing, carrier fleets | Medium/heavy tanks, mechanized corps, radar, jet prototypes | Ideological polarization, total war mobilization, oil security |
| **III. Cold War** | `1946–1991` | Proxy conflicts, MAD deterrence, missile defense | MBTs, supersonic jets, ICBMs, guided ATGMs, SAMs | Superpower blocs, proxy funding, covert coups, space race |
| **IV. Modern Era** | `1992–2025` | Precision strikes, ISR, drone swarms, cyber warfare | Stealth aircraft, UCAVs, HIMARS/precision artillery, EW | Global supply chains, sanctions, asymmetric warfare |
| **V. Near Future** | `2026–2100` | Autonomous swarms, hypersonics, orbital denial, climate shocks | Autonomous UGVs/UAVs, hypersonic glide vehicles, directed-energy defense | AI-driven industry, fusion/grid transitions, water & climate stress |
| **VI. Endless Horizon** | `2100 → ∞` | Data-driven `EraPack` extensions (orbital, deep-space, post-scarcity) | Moddable weapon families & custom stat curves | Procedural crises, supranational federations, infinite sandbox |

---

## 3. Nuclear Escalation Ladder & Gray-Zone Warfare (`v1.0+`)

Adapted from *Terra Invicta*'s strategic clarity without biweekly agent micro:

1. **Level 0 — Conventional Peace & Deterrence:** Alliances, trade blocs, arms sales, diplomatic treaties.
2. **Level 1 — Gray-Zone & Proxy Pressure:** Economic sanctions, arms shipments to rebels/rivals, cyber disruption of infrastructure, diplomatic isolation.
3. **Level 2 — Limited Conventional War:** Regional war goals (border provinces, regime change, resource corridors); nuclear arsenals deter full homeland annexation.
4. **Level 3 — Total Conventional War:** Full industrial mobilization, strategic infrastructure bombing, coalition intervention.
5. **Level 4 — Tactical Nuclear Threshold:** Battlefield nuclear authorization breaks stalemates at severe global diplomatic/sanction cost and escalates retaliation risk.
6. **Level 5 — Strategic Exchange:** Devastates population, GDP, and control globally; AI Utility curves apply heavy survival vetoes unless regime extinction is imminent.

---

## 4. International Organizations & Dynamic Situations (`v1.0+`)

- **International Organizations (Data-Driven Blocs):** Unified schema supporting defensive alliances (NATO-style), economic unions (EU/USMCA-style), ideological pacts, and global assemblies (League of Nations → UN). Each org defines membership rules, shared market/tariff modifiers, mutual-defense triggers, and resolution votes.
- **Dynamic Situations:** Multi-year systemic crises (e.g., Great Depression, Oil Crisis, Global Pandemic, Arctic Resource Rush, Climate Migration) driven by world-state thresholds rather than railroading on fixed calendar dates — preserving sandbox replayability.
- **Seamless Off-Map → On-Map Promotion:** The 5 off-map geopolitical powers introduced in `v0.2` (USA, Europe, USSR/Russia, China, LatAm) share the exact `NationId` foreign-relation schema ([ADR-007](../adr/ADR-007-off-map-geopolitical-actors-in-mvp.md)), transitioning smoothly into full territorial actors in `v1.0`.

---

## 5. Global GIS Map Pipeline (`v1.0`)

Scaling from Mexico's INEGI pipeline ([ADR-003](../adr/ADR-003-eu5-inspired-mexico-map-hierarchy.md)) to a global 8,000–15,000 location map reuses the identical offline Python compiler (`tools/map-compiler`) with open-license global datasets:

| Dataset | Role in Offline Generator |
| :--- | :--- |
| **CShapes 2.1** | Historical international borders from `1886` to modern day (exact `1900`, `1936`, `1950`, `2025` start dates). |
| **Natural Earth (1:10m)** | Coastlines, rivers, mountain ranges, cities (Voronoi seed points), and admin-1 states/provinces. |
| **GEBCO Bathymetry & DEM** | Global elevation & ocean depth heightmap for the hybrid 3D ↔ 2D Godot terrain shader. |
| **HYDE / WorldPop** | Historical and modern population density estimates per location (`1900–2025`). |

### World-Scale Engine Readiness (Zero Core Rewrites)
- **`kuro-map` Seam:** Upgrade internal pathfinding from A\* (~80–195 nodes) to **HPA\* (Hierarchical Pathfinding)** over State/Macro-Region clusters for 15,000 nodes without changing `kuro-core`'s call interface.
- **`kuro-core` Parallelism:** Existing `PAR_THRESHOLD` Rayon fan-out + `ActiveCombatTable` + sleep states scale linearly across 8–16 CPU cores while preserving `BLAKE3` core-count determinism (`1 == 2 == 4 == 8`).
- **`kuro-godot` Streaming:** Keep the 2-texture `ID Map` (`16-bit R8G8`, up to 65,535 locations) + `Color LUT` (`256×256` holds all 15k locations in 256 KB) + Dirty-Region Compute JFA borders.
