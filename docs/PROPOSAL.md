# Total Horizon — Executive Proposal (Devand · Kuro Engine)

**Studio:** Devand · **Game:** Total Horizon · **Engine:** Kuro Engine (Pure-Rust DOD/SoA + Decoupled `kuro-runtime` + Thin Godot 4.7 Client)

---

## 1. Core Concept

**Total Horizon** is an approachable, high-speed Grand Strategy game built for players who love **warfare, designing and producing weapons, enacting policies, building up their country, researching technology, and conducting international politics** — without late-game lag or tedious spreadsheet fatigue.

- **Lean MVP `v0.1` (~10–12 weeks):** Focuses strictly on **Mexico** (all 32 States, ~80 organic tactical locations, 8 distinct regional blocs, land warfare, weapon designer, country building, external arms market, and 18 curated Mexican events) to establish a rock-solid, genuinely fun playable base.
- **Modular Expansion Path (Zero Engine Rewrites):**
  - **`v0.2` (Mexico Depth):** ~195 locations, 6 resources, 10 buildings, 5 Off-Map International Powers, 80–120 Mexican events, Power Blocs/Ministers, and 3 additional Mexican scenarios (*United Mexico*, *1910 Revolution*, *32 Free States*).
  - **`v0.3` (Air/Naval & Rich 3D):** Coastal Naval & Macro-Region Air warfare, instanced 3D unit/building models (`MultiMeshInstance3D`), animated 3D water, JFA border gradients, audio, and Timelapse playback.
  - **`v1.0+` (World 1900–2100+ Endless):** Full World Map (~12k–15k locations via CShapes 2.1), Nuclear Escalation Ladder, International Organizations, Cyber/Orbital domains, Lockstep multiplayer, and user-extensible post-2100 `EraPacks`.

---

## 2. EU5-Inspired Mexico Map Adaptation (Playable, Not 1:1 Municipal Chaos)

*Europa Universalis V* (*Tinto Maps #29*) proves the value of granular locations, impassable mountain barriers, and State Capital auto-capture, but mapping Mexico's ~2,475 municipalities 1:1 overwhelms players.

We adopt a **4-tier hierarchy** that scales identically from Mexico to the World:

```mermaid
flowchart LR
    LOC["~80 Tactical Locations in v0.1\n(~195 in v0.2 · ~15k in v1.0)\nCombat, Terrain, Forts, Supply"] --> ST["32 Mexican States (Provinces)\nConstruction, Factories, Taxes,\nManpower, State Capital"]
    ST --> MR["8 Macro-Regions\nMVP Blocs, Climate, Air Zones"]
    MR --> NAT["Nations / Factions\nLaws, Tech, Weapons, Diplomacy"]
```

- **Build and govern at State level (32 recognizable states):** Intuitive and fast.
- **Fight tactically across ~80 organic locations (`v0.1`):** Generated cleanly inside INEGI state borders using Constrained Voronoi + Lloyd Relaxation (Red Blob Games), with Sierra Madre impassable ridges and **EU5 State Capital Auto-Capture** (capturing an unfortified state's capital takes its remaining empty tiles automatically after 10 days).

---

## 3. Six Core Gameplay Pillars

1. **Warfare & Weapons Development (Star Pillar):** Operational Corps (anti-division spam), Panzer Corps-style hover Combat Forecast, real rail/hub supply and encirclements, and a crisp Weapon Designer naming national models (e.g., *Jaguar Mk.I Tank*) fed by military factories.
2. **Country Building:** Clear state-level construction (`Civilian Factory`, `Military Factory`, `Infrastructure/Rail`, `Fortification` in `v0.1`, scaling to 10 buildings in `v0.2`) with immediate visible impact.
3. **Clear Internal Politics:** Direct national laws (`Taxes`, `Conscription`, `Economy` in `v0.1`), Stability, Political Power, and Territorial Control (EU5 style).
4. **Technology (`1900–2100+`):** Tangible unlocks per node (new weapon generations, buildings, logistics) plus repeatable frontier nodes proving unbounded `2100+` play.
5. **International Politics (Even in Mexico MVP):** On-map diplomacy (alliances, war, state-annexing peace treaties) paired with `TerritoryPresence::OffMap` external actors (1 unified External Market in `v0.1` → 5 International Powers in `v0.2` → On-Map nations in `v1.0`).
6. **Living Mexican Events:** Data-driven `.ron` + compiled integer Bytecode event engine with chains and pacing control across political, military, economic, natural disaster (earthquakes/hurricanes), infrastructure, and diplomatic categories.

---

## 4. Kuro Engine Architecture (Built for Migration & AI Safety)

- **Strict Acyclic Crate DAG (`ADR-013`):** `kuro-types` (stable ABI) → `kuro-map` / `kuro-data` / `kuro-script` → `kuro-core` (pure sync SoA + Split Borrow Views) → `kuro-ai` (pure read-only `&WorldState -> Vec<KuroCommand>`) → `kuro-runtime` (client-agnostic `SimWorkerThread` + `ArcSwap<FrameSnapshot>`) → `kuro-godot` (thin ~200 LOC adapter).
- **Zero-Cost Modularity:** 5 hard swappable seams (Client Engine, AI, Spatial Graph, Save Codec, Scripting) with zero `dyn Trait` overhead in hot paths.
- **100% English Engineering Standard & Lauren Tan (`@poteto`) Workflow (`ADR-014`, `AGENTS.md`):** Evidence-driven verification (`tools/verify.ps1`, Golden `BLAKE3` Checksum, per-module micro-benchmarks, live Godot 4.7 boot tests) with localized player text isolated in `data/localization/{es,en}/`.

---

## 5. Linked Formal Specifications

- **[AGENTS.md](../AGENTS.md)** — Engineering and AI agent rulebook.
- **[PRD.md](PRD.md)** — Complete Lean MVP `v3.2` Product Requirements Document.
- **[PLAN.md](PLAN.md)** — 5-Phase, 22-Task execution checklist (`T-01`..`T-22`) with Polish Gates and Anti-Over-Engineering Guardrails.
- **[adr/README.md](adr/README.md)** — All 14 Architecture Decision Records (`ADR-001`..`ADR-014`).
