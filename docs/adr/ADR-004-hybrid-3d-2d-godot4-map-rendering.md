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

1. **Hybrid 3D ↔ 2D Surface (`map_surface.gdshader`):**
   - Vertex shader reads `heightmap.r16` (INEGI CEM/SRTM) and displaces `VERTEX.y = h * height_scale * (1.0 - zoom_progress)`.
   - Camera pitch smoothly tilts from ~42° (`zoom_progress = 0.0`) to ~85° top-down (`zoom_progress = 1.0`), while the fragment shader blends 3D shaded relief with clean 2D cartographic fills.
2. **Imperator: Rome / Intel 2-Texture GPU Indirection:**
   - **Texture 1 (Static):** `map_ids.r16ui` (`Nearest` filtering mandatory to avoid ID bleeding).
   - **Texture 2 (Dynamic 3-Row `Color LUT`, `N_locs × 3` RGBA8, `Nearest`):** Re-uploaded from `kuro-runtime` ONLY when `lut_version` changes:
     - *Row 0 (`y = 0`):* Primary color (owner or active map mode: Political / Terrain / Supply).
     - *Row 1 (`y = 1`):* Secondary color (military occupant for diagonal occupation stripes).
     - *Row 2 (`y = 2`):* Highlight / border mask (`R` = hover/selected, `G` = active state, `B` = war border, `A` = overlay alpha).
3. **Crisp Borders (Precomputed SDF → Compute JFA with Dirty Regions):**
   - In `v0.1`, precomputed SDF (`borders_sdf.png` + `fwidth()`) yields zero-cost crisp anti-aliased borders at all zooms (no jagged raster edges).
   - In `v0.2`/`v0.3`, GPU Compute Shader JFA restricted to *Dirty Regions* adds dynamic Imperator/EU5 national border gradients without full-map frame spikes.
4. **O(1) 3D Terrain Picking (`KuroBridge::pick_location_at_uv`):**
   - Ray-plane hit when `zoom_progress > 0.85`; 24-step heightmap raymarch + 4-step bisection when tilted in 3D, followed by O(1) UV lookup into `Arc<MapStaticData>` inside Rust (OpenVic pattern).
5. **Cached Map Labels (Victoria 3 DD #76 Lesson):**
   - Nation and state label positions/rotations are recalculated ONLY when `labels_version` increments (border change), never per frame.

---

## Progressive Rollout (`v0.1` → `v0.3`)

- **Lean MVP `v0.1`:** `Node3D` scene with subtle 3D↔2D heightmap relief, 3-row `Color LUT`, precomputed SDF, cached labels, **3 map modes** (Political, Terrain, Supply), crisp 2D tactical unit counters, and war frontline ribbons.
- **`v0.3`:** Plug in instanced 3D unit/building models (`MultiMeshInstance3D`), animated 3D ocean shader, JFA dirty-region gradients, and 6 map modes inside the same scene.
