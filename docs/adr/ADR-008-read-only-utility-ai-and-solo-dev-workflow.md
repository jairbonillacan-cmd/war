# ADR-008: Pure Read-Only Utility AI (Dave Mark Pattern) and Solo-Dev AI Workflow

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`FR-07`, `NFR-01`, `NFR-07`), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md), [ADR-014](ADR-014-engineering-philosophy-english-standard-and-ai-workflow.md)

---

## Context

GSG AI frequently fails in two ways: (1) brittle `if/else` spaghetti that oscillates armies back and forth ("strobing") or relies on hidden cheats, and (2) mutating `WorldState` directly, creating silent state corruption and making the AI impossible to swap cleanly.

---

## Options Considered

1. **Read-Only Utility AI (`&WorldState -> Vec<KuroCommand>`) Using Dave Mark's IAUS Math in `Fx64` (CHOSEN):** Deterministic, debuggable (scores are inspectable numbers), zero hidden cheating, zero strobing, and 100% swappable behind Seam #2.
2. **Direct `&mut WorldState` Behavior Trees:** Risks bypassing command validation, hard to balance across dynamic scenarios, and tightly couples AI to `kuro-core` internals.
3. **Runtime ML / Reinforcement Learning:** Opaque black box, unstable across rule changes, and excessive CPU/engineering cost for 1 developer.

---

## Decision

1. **Pure Read-Only Actor Contract (`crates/kuro-ai`):**
   - Signature: `pub fn evaluate_ai_commands(world: &WorldState) -> Vec<KuroCommand>`.
   - `kuro-ai` NEVER holds `&mut WorldState`. Every AI action passes through `apply_world_command` identically to human player commands — enforcing fair play and total state integrity at compile time.
2. **Dave Mark Utility Math (`utility.rs`, ~120 LOC in `Fx64`):**
   - **Normalized Considerations (`0..=10_000`) with Veto Rule (`0` = invalid action).**
   - **4 Response Curves** (linear, quadratic `x²`, square-root, step) tunable via `.ron`.
   - **Compensation Factor:** `score + (1 - score) * (1 - 1/N) * score` so multi-factor actions compete fairly against single-factor actions.
   - **Momentum / Hysteresis (`+12%` bonus to active objective):** Eliminates army strobing across adjacent provinces.
3. **Complexity Cap:** Diplomatic evaluation operates over a nation's Relevant Actors (`O(N * k)`, neighbors/allies/rivals) rather than full `O(N^2)` matrices.

---

## Progressive Rollout (`v0.1` → `v0.2`)

- **Lean MVP `v0.1`:** Clean **2-Tier Utility AI** (*Monthly Strategist*: buildings, production, weapons, tech, war/peace; *Daily Tactician*: defend borders, attack weak points, protect capital) validated by 20-year headless runs.
- **`v0.2`:** Add middle **Theater Planner Tier** using flat Dijkstra Influence Maps (`Vec<i32>`, Red Blob Games pattern) for multi-front campaigns and naval/air coordination.
