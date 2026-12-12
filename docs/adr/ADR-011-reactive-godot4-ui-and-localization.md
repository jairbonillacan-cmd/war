# ADR-011: Unidirectional Reactive Godot 4 UI (`UiStore`) and Localization Separation

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`FR-08`, `NFR-02`, `NFR-08`), [ADR-009](ADR-009-lock-free-kuro-runtime-and-command-protocol.md), [ADR-014](ADR-014-engineering-philosophy-english-standard-and-ai-workflow.md)

---

## Context

Grand Strategy games are ~80% UI. Ad-hoc GDScript panels calling native methods directly produce spaghetti coupling, wasted CPU updating hidden tabs, and expensive layout reflows (a documented Victoria 3 DD #76 pitfall). Additionally, engineering code must remain 100% English while gameplay supports Spanish and English seamlessly.

---

## Decision

1. **Strict Unidirectional Data Flow (UDF):**
   - `Panel click → UiStore.dispatch() → KuroBridge → SimRuntime → FrameSnapshot → UiStore signals → ONLY visible panels redraw`.
   - `UiStore.gd` polls `poll_snapshot_version()` each frame and skips all work when the version has not changed.
2. **Single Primary Left-Panel Rule + 3-Click Rule:**
   - At most ONE primary tab is open at a time, keeping `>= 65%` of the 3D/2D map visible.
   - Frequent actions (build, design weapon, change law, declare war, trade) require `<= 3` clicks from the map.
3. **Victoria 3 DD #76 UI & Map Text Performance Guardrails:**
   - Use fixed-width `tabular-nums` styling and skip assigning unchanged text values to avoid Godot layout reflow churn.
   - Map labels recalculate ONLY on `labels_version` change, never per frame.
4. **Built-In Jomini-Style `F1` Debug Console (`debug_console.tscn`):**
   - Lightweight overlay shipping from Phase 0 (`help`, `observe`, `reload_data`, `dump_checksum`, `speed`, `pause`, `ping`, `give_resources`, `fire_event`, `pick`, `toggle_debug_ids`).
5. **Localization Boundary (ADR-014):**
   - All GDScript, `.tscn` node names, theme tokens, and `.ron` keys are 100% English.
   - Player-facing strings live exclusively in `data/localization/es/` and `data/localization/en/`.

---

## Progressive Rollout (`v0.1` → `v0.2` → `v0.3`)

- **Lean MVP `v0.1`:** `UiStore` UDF + **4 clean tabs** (`Country & Laws`, `Weapons & Tech`, `Diplomacy & Market`, `Army`), top bar, state inspector, event modal, `F1` debug console, standard tooltips, and `data/localization/{es,en}.ron`.
- **`v0.2`:** Expand to 6 tabs and migrate localization tables to **Fluent (`.ftl`)**.
- **`v0.3`:** Add CK3/EU5 lockable nested tooltips, 5-step interactive tutorial, and tactical audio feedback.
