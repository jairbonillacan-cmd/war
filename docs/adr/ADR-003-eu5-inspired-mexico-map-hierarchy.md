# ADR-003: 4-Tier EU5-Inspired Map Hierarchy for Mexico (Constrained Voronoi + Lloyd)

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (§4), [ADR-004](ADR-004-hybrid-3d-2d-godot4-map-rendering.md)

---

## Context

*Europa Universalis V* (*Tinto Maps #29*) demonstrates strong geographic mechanics: granular locations, province capitals with automatic occupation of unfortified neighbors, impassable terrain (*wastelands*) colored by surrounding owners, and mountain corridors. However, modeling Mexico's ~2,475 municipalities 1:1 creates visual clutter and tedious micromanagement that conflicts with Total Horizon's approachable gameplay philosophy.

---

## Options Considered

1. **4-Tier Hierarchy (`Location → 32 States → 8 MacroRegions → Nation`) Generated via Constrained Voronoi + Lloyd Relaxation on INEGI States (CHOSEN):** Preserves EU5 tactical depth and clean administration across Mexico's 32 recognizable states while avoiding municipal clutter.
2. **1:1 INEGI Municipal Map (~2,475 municipalities):** Unplayable micro-density (Oaxaca alone has 570 tiny municipalities).
3. **32 States Only (No Sub-Locations):** Too coarse for frontlines, encirclements, or Sierra Madre choke points.

---

## Decision

1. **Unified 4-Tier Hierarchy (Scales Mexico → World with Zero Code Changes):**
   - `LocationId`: Tactical movement, combat, terrain, rivers (`BIT_RIVER`), fortifications, supply hubs, and impassable barriers (`BIT_IMPASSABLE`).
   - `StateId`: All **32 Mexican States** — primary unit of construction, taxes, manpower, and Control. Each state defines one `capital_location_id`.
   - `MacroRegionId`: **8 Mexican Macro-Regions** — air zones (`v0.3`), climate/event regions, and the 8 starting blocs of the MVP scenario.
   - `NationId`: Sovereign actor (`OnMap` or `OffMap`).
2. **EU5 Anti-Micro Rules Adopted:**
   - **State Capital Auto-Capture:** Capturing a State's capital with no remaining enemy `Fortification >= 1` in that State automatically captures its uncontested locations after 10 days.
   - **Color-Adopted Impassables:** Steep Sierra Madre ridges block movement and adopt the surrounding owner's map color.
3. **Projection & Reproducible GIS Compiler (`tools/map-compiler`, Red Blob Games Technique):**
   - **Cropped Equirectangular Projection:** `lon -118.5°..-86.5°`, `lat 14.0°..33.0°` with `cos(23.5°) ≈ 0.917` horizontal aspect scaling (same UV math as the future `v1.0` global map).
   - **Constrained Voronoi + 1–2 Lloyd Relaxation Passes:** Seeds real state capitals and major cities inside each of the **32 official INEGI state polygons**, clips Voronoi cells to state borders and CEM/SRTM mountain ridges, and exports the Dual Mesh directly into `map_ids.r16ui`, `heightmap.r16`, `borders_sdf.png`, `map_graph.csr`, and shared border polylines.

---

## Progressive Rollout (`v0.1` → `v0.2` → `v1.0`)

- **Lean MVP `v0.1` (Dual-Resolution Simple World + High-Detail Mexico Inset):**
  - **High-Detail Mexico Inset (`data/maps/mexico/`):** **80 playable tactical locations** (1–4 per state across all **32 INEGI states**) + **4 Sierra Madre impassable ridges (`84` total, `id: 0..83`)**, `lon -118.5°..-86.5°`, `lat 14.0°..33.0°`, no sea zones (Baja California connected via Sonora land border). `WorldState` simulation tables (`LocationHot`, `StateTable`, `NationTable`) stay strictly scoped to these 84 locations so `step_day` remains `< 0.002 ms`.
  - **Simple World Overlay (`data/maps/world_mvp/`):** **196 Natural Earth sovereign nations (`id: 84..279`, `4096×2048` lossless RGBA8 `world_ids.png` + `world_meta.ron`)** surrounding Mexico with seam-free border dilation (`0` ocean slivers) for global 3D Globe ↔ Flat Map navigation, unified O(1) geographic picking (`pick_location_at_lon_lat_x100`), unified `280 × 3` GPU Color LUT, and foreign country inspection.
- **`v0.2`:** Pure data swap in `data/maps/mexico/` to **~195 locations + ~30 sea zones + Sea of Cortez crossings (`BIT_STRAIT`)**.
- **`v1.0`:** Pure data swap to `data/maps/world/` (**~12,000–15,000 playable locations** compiled from CShapes 2.1 + Natural Earth + GEBCO), promoting Simple World nations into full tactical multi-location states.
