# ADR-006: Data-Driven Event Engine (`.ron` + Bytecode) and `1900 → ∞` Extensibility

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`FR-04`, `FR-06`, `NFR-05`, `NFR-06`), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

Total Horizon requires (1) rich, varied events across Mexico (political, military, economic, natural disasters, infrastructure, diplomatic) and (2) an open timeline (`1900–2100+`, user-extensible indefinitely) without repeating the interpreted-script lag of HOI4 total conversions (*Millennium Dawn*).

---

## Options Considered

1. **Declarative `.ron` Definitions Compiled at Startup to Integer Bytecode + Optional Luau in `v0.2+` (CHOSEN):** Human/AI-readable content files, nanosecond zero-string runtime evaluation, strict startup validation, and unbounded timeline support.
2. **Hardcoded Rust Events:** Requires recompilation for every event; kills modding and user post-2100 packs.
3. **Raw Interpreted Scripts Evaluated Daily:** Major cause of late-game lag.

---

## Decision

1. **Zero Hardcoded Year Caps or Era Switches:**
   - Calendar uses `SimDate { day_index: i64 }` (`0 = 1900-01-01`, unlimited horizon).
   - Mechanics activate via data-driven `CapabilityFlags` unlocked by technologies and eras, never `if year >= 1945`.
2. **Declarative `.ron` Event Contract Compiled to Integer Bytecode (`kuro-script`):**
   - Startup loader resolves all symbolic names (`"veracruz"`, `"oaxaca"`, `"Industry"`) into dense `u16`/`u32` IDs and compiles boolean trigger trees into compact integer opcodes (`Op::ControlsState(u16)`, `Op::TreasuryAtLeast(i64)`, `Op::AtWar`).
   - Example `.ron` contract (100% English keys/identifiers; player text resolved via localization keys):
     ```ron
     EventDef(
         id: "mx_isthmus_rail_corridor",
         category: Infrastructure,
         cooldown_days: 3650,
         weight: 40,
         trigger: AllOf([
             ControlsState("veracruz"),
             ControlsState("oaxaca"),
             TreasuryAtLeast(400),
             Not(HasFlag("isthmus_corridor_built")),
         ]),
         options: [
             EventOption(
                 label_key: "evt_isthmus_opt_build",
                 effects: [
                     AddMoney(-350),
                     SetFlag("isthmus_corridor_built"),
                     AddStateInfra("veracruz", 1),
                     AddStateInfra("oaxaca", 1),
                     ScheduleEvent(id: "mx_isthmus_rail_completed", delay_days: 360),
                 ],
             ),
             EventOption(
                 label_key: "evt_isthmus_opt_defer",
                 effects: [AddPoliticalPower(20)],
             ),
         ],
     )
     ```
3. **Monthly + Hook Evaluation + Pacing Director:**
   - Events evaluate monthly (plus discrete hooks like `OnWarDeclared`, `OnCapitalCaptured`), never in daily loops.
   - An *Event Pacing Director* enforces per-nation cooldowns (~1 event every 3–5 months) to prevent pop-up spam.
4. **Unbounded Post-2100 Extensibility:**
   - Tech trees support `repeatable: true` terminal frontier nodes (logarithmic diminishing returns) and `mods/` overrides any `data/` table with exact file/line validation on boot.

---

## Progressive Rollout (`v0.1` → `v0.2` → `v1.0+`)

- **Lean MVP `v0.1`:** `.ron` → Bytecode compiler, `ScheduleEvent` chains, **18 curated Mexico events** (6 categories × 3, incl. 3 two-step chains), **10 tech nodes** (incl. 1 repeatable `2100+` node), and `data/localization/es/` + `en/`.
- **`v0.2`:** Expand to **80–120 Mexico events** (pure `.ron` data) + optional sandboxed **Luau (`mlua`)** layer for total-conversion mods.
- **`v1.0+`:** Global Dynamic Situations and user `EraPacks` for `2100–2300+`.
