# ADR-004: Hybrid 3D ↔ 2D Godot 4 Map Rendering (2-Texture Indirection, SDF/JFA, and Cached Labels)

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`FR-01`, `NFR-02`), [ADR-003](ADR-003-eu5-inspired-mexico-map-hierarchy.md), [ADR-009](ADR-009-lock-free-kuro-runtime-and-command-protocol.md)

---

## Context

Total Horizon needs an EU5-style map that transitions smoothly from 3D sculpted terrain relief up close to a crisp 2D political cartographic map when zoomed out, maintaining 60–120 FPS and instant map-mode switching on Godot 4.7 Forward+.

---

## Options Considered

1. **Single Subdivided 3D Terrain Mesh + Heightmap Displacement + Imperator/Intel 2-Texture LUT + SDF + Cached Labels (CHOSEN):** 1 map draw call, zero geometry rebuilds on conquest or map-mode switch, smooth `zoom_progress` 3D↔2D morph.
2. **Individual `MeshInstance3D` Per Location:** Draw-call explosion and seam artifacts when scaling to 15,000 world locations.
3. **Pure 2D `Sprite2D` Map:** Fails the 3D/2D EU5 visual requirement.

---

## Decision

1. **Focus-Centered Tangent-Plane 3D Globe ↔ Flat Map Surface (`map_surface.gdshader`):**
   - A single subdivided `256 × 128` `PlaneMesh` with an expanded `custom_aabb` smoothly uncurls between a 3D Earth sphere (`globe_factor = 1.0`, `GLOBE_RADIUS = 20.0`) and a flat tangent cartographic plane (`globe_factor = 0.0`) centered on `(focus_lon, focus_lat)`. Because the `±180°` seam always sits opposite the camera, 360° globe rotation is completely seamless with zero antimeridian cut and exact first-order Jacobian continuity while uncurling.
   - **Subtle Relief + Fragment-Level Hillshade:** Low-amplitude vertex height displacement (`height_scale = 0.14`, attenuated on the high globe) eliminates spiky silhouette artifacts, while 4-tap finite-difference gradients over `mexico/heightmap.png` (inside the Mexico inset) and `world_mvp/world_heightmap.png` (globally) compute crisp *Imperator: Rome* / EU5 fragment-level directional hillshade.
2. **Dual-Resolution Imperator: Rome / Intel 2-Texture GPU Indirection:**
   - **Static ID Textures (`Nearest` filtering mandatory):** `world_mvp/world_ids.png` (`4096×2048`, foreign nations `84..279`) composited seamlessly beneath `mexico/map_ids.png` (`1024×664`, high-detail Mexican locations `0..83`).
   - **Dynamic Unified 3-Row `Color LUT` (`280 × 3` RGBA8, `Nearest`):** Re-uploaded from `kuro-runtime` ONLY when `lut_version` changes:
     - *Row 0 (`y = 0`):* Primary color (`Political` bloc/nation colors, `Terrain` biomes with polar ice for Antarctica, `Supply` gradient in Mexico with muted foreign slate globally), `A = 255`.
     - *Row 1 (`y = 1`):* Secondary military occupation stripe color (`A = 255` ONLY for occupied playable Mexican locations in Political mode; `A = 0` for peace, impassables, and all foreign nations).
     - *Row 2 (`y = 2`):* Highlight / border mask (`R` = selected, `G` = hovered, `B` = same Mexican State as selected, `A` = impassable mask; binary `0`/`255`).
3. **Crisp Borders (Dual Precomputed SDF → Compute JFA with Dirty Regions):**
   - In `v0.1`, precomputed SDF textures (`world_borders_sdf.png` globally + `borders_sdf.png` inside Mexico with `fwidth()`) render zero-cost anti-aliased coastlines, international borders, state borders, and location borders at every zoom level.
   - In `v0.2`/`v0.3`, GPU Compute Shader JFA restricted to *Dirty Regions* adds dynamic national border gradients without full-map frame spikes.
4. **Unified O(1) Geographic Picking (`KuroBridge::pick_location_at_lon_lat`):**
   - Analytical ray-sphere intersection on the 3D globe, ray-plane + height refinement on the flat map, and fixed-point surface projection during transition resolve `(lon_deg, lat_deg)` → O(1) fixed-point integer lookup in `Arc<MapStaticData>` (`0..83` Mexico inset first, falling through to `84..279` global raster, `-1` ocean, with `±180°` wrapping). `pick_location_at_uv` remains intact for Mexico UV backwards compatibility.
5. **3-Tier Cached Map Labels (Victoria 3 DD #76 Lesson):**
   - Label payloads rebuild ONLY when `labels_version` increments, emitting **Tier 0** (26 major world sovereign nations weighted by area), **Tier 1** (8 Mexican Regional Blocs), and **Tier 2** (32 Mexican State capitals for deep zoom). Godot builds `Label3D` nodes once per `labels_version` and smoothly fades tiers by camera altitude.

---

## Progressive Rollout (`v0.1` → `v0.3`)

- **Lean MVP `v0.1`:** Single `Node3D` Globe ↔ Flat Map surface with subtle vertex relief + fragment hillshade, unified `280 × 3` `Color LUT`, dual precomputed SDF borders, 3-tier cached labels, **3 map modes** (`Political`, `Terrain`, `Supply`), foreign country inspector, crisp 2D tactical unit counters, and war frontline ribbons.
- **`v0.3`:** Plug in instanced 3D unit/building models (`MultiMeshInstance3D`), animated 3D ocean shader, JFA dirty-region border gradients, and 6 map modes inside the same scene.
