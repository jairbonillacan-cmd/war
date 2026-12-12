# Total Horizon

**Studio:** **Devand**  
**Engine:** **Kuro Engine** *(Pure-Rust Data-Oriented Simulation + Decoupled `kuro-runtime` + Thin Godot 4.7 `gdext` Client)*  
**Genre:** Accessible Grand Strategy — Warfare, Weapons Development, Politics, and Country Building (**1900–2100+**, infinitely extensible)  
**Lean MVP `v0.1` (~10–12 weeks):** **Mexico** *(~80 organic tactical locations across all 32 States · 8 distinct regional blocs · Land warfare + Combat Forecast + Weapon Designer + 10 Techs + 18 Mexican Events + Read-Only Utility AI + `F1` Console + Atomic Saves)*

---

## Single Source of Truth (Start Here)

| Document | Purpose |
| :--- | :--- |
| **[AGENTS.md](AGENTS.md)** | **Mandatory AI & Contributor Rulebook:** 100% English engineering standard, Lauren Tan (`@poteto`) principles, crate DAG walls, verification commands, and surgical optimization protocol. |
| **[docs/PROPOSAL.md](docs/PROPOSAL.md)** | **Executive Proposal:** Vision, EU5-inspired Mexico map adaptation, 6 core gameplay pillars, and modular expansion path (`v0.1 → v0.2 → v0.3 → v1.0+`). |
| **[docs/PRD.md](docs/PRD.md)** | **Product Requirements Document (`v3.2` — Lean MVP):** Exact `v0.1` content budget, 8 Mexican bloc identities, `FR-01`..`FR-08`, `NFR-01`..`NFR-08`, and Definition of Done. |
| **[docs/PLAN.md](docs/PLAN.md)** | **Execution Plan (`v0.1`: 5 Phases · 22 Tasks · ~10–12 Weeks):** Atomic polishable checklist (`T-01`..`T-22`), Anti-Over-Engineering Guardrails, and post-MVP modular backlog. |
| **[docs/adr/README.md](docs/adr/README.md)** | **14 Architecture Decision Records (`ADR-001`..`ADR-014`):** Formal decisions for Kuro Engine including `kuro-runtime`, 5 swappable seams, Split Borrow Views, and engineering philosophy. |

### Reference Knowledge Base
- **[docs/reference/01-industry-benchmarks-15-references.md](docs/reference/01-industry-benchmarks-15-references.md)** — Benchmark analysis of 15 real GSG engines/games (OpenVic, Project Alice, Imperator/Intel, Vic3 DD #76, Factorio FFF #204/#415, EU5, Godot GSG, HOPE, HOI4/OWB/MD, AoH3/Panzer Corps, Terra Invicta, Dave Mark AI, Acton/Fabian DOD, Red Blob Games, Jomini Tooling) + Decision Matrix + Over-Engineering Alerts.
- **[docs/reference/02-long-term-vision-1900-to-2100-plus.md](docs/reference/02-long-term-vision-1900-to-2100-plus.md)** — Post-MVP (`v1.0+`) 6-Era blueprint (1900–2100–∞), Nuclear Escalation Ladder, World GIS pipeline (CShapes 2.1 + Natural Earth + GEBCO + HYDE), International Organizations, and Dynamic Situations.

---

## Quick Start (Phase 2 Complete — Rust + Godot 4.7)

```powershell
# 1. Build the thin GDExtension DLL and copy it into client-godot/bin/
powershell -ExecutionPolicy Bypass -File tools\dev-build.ps1

# 2. Run the full verification gate (fmt, clippy -D warnings, cargo test, 10-yr headless,
#    per-module micro-benchmark, Godot 4.7 KuroBridge smoke test, and 10-frame main.tscn boot)
powershell -ExecutionPolicy Bypass -File tools\verify.ps1

# 3. Launch Total Horizon in Godot 4.7 (Space = Pause, 1-5 = Speed, F1 = Debug Console)
Godot_v4.7.2-stable_win64.exe --path client-godot
```

---

## Architecture Snapshot (5 Swappable Seams)

| Seam | Crate Boundary | `v0.1` Base | Future Swap Without Rewriting Core |
| :--- | :--- | :--- | :--- |
| **Presentation** | `kuro-runtime` (`RuntimeMessage` / `FrameSnapshot`) | Godot 4.7 (thin `kuro-godot` `gdext` adapter) | Godot 5, Bevy, or custom `wgpu` |
| **AI Engine** | `kuro-ai`: `(&WorldState) -> Vec<SimCommand>` | 2-tier Dave Mark Utility AI | 3-tier Theater/Influence AI or custom bots |
| **Spatial / Map** | `kuro-map`: CSR graph & O(1) picking | A\* + ~80 Mexico locations | HPA\* / Contraction Hierarchies + 15k World |
| **Persistence** | `kuro-save`: `.kurosave` versioned container | Atomic `postcard + zstd` (< 40 ms) | Versioned migrators + Timelapse |
| **Scripting / Data** | `kuro-script` / `kuro-data` | `.ron` + integer Bytecode | Optional Luau / WASM (`v0.2+`) |

---

## Current Progress

- **Phase 0 (`T-01`..`T-04`):** Complete and verified (`kuro-types` ABI, decoupled `kuro-runtime`, thin `kuro-godot` adapter, read-only `kuro-ai`, Split Borrow Views, DAG/HashMap gates, Godot 4.7 HUD + `F1` console).
- **Phase 1 (`T-05`..`T-08`):** Complete and verified (full `Fx64` + `DeterministicRng`, `MapGraphCsr` + ALT A\* `< 0.04 ms` on 15k nodes, Hot/Warm SoA tables + lazy dirty modifiers + sleep states + `rayon` Gather-Compute-Scatter, validated `.ron` loaders, and multi-core `RAYON_NUM_THREADS=1==2==4==8` determinism gate).
- **Phase 2 (`T-09`..`T-12`) — Visual Milestone #1:** Complete and verified (3D Globe ↔ Flat Map with `196` Natural Earth sovereign nations + real `32`-state / `84`-location Mexico GIS inset including `4` Sierra Madre impassables, unified `280 × 3` RGBA8 `Color LUT` + dual SDF borders + fragment hillshade, `strategic_camera.gd` + unified geographic picking, 3 map modes, cached 3-tier `Label3D` map labels (`66` total: `26` world nations, `8` Mexican blocs, `32` Mexican states), unified Mexico/Foreign `location_inspector.tscn`, and `EN / ES` localization toggle with `371` parity-checked keys).
- **Next Up — Phase 3 (`T-13`..`T-17`):** Land warfare (`CorpsTable`, combat engine + hover Combat Forecast, encirclements, EU5 State Capital auto-capture), supply corridors, 3-axis Weapon Designer, and Military Production Lines.
