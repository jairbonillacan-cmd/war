# ADR-014: Engineering Philosophy (Lauren Tan / `@poteto` Mode), 100% English Standard, and AI Workflow

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [AGENTS.md](../../AGENTS.md), [ADR-012](ADR-012-testing-benchmarking-golden-checksum-and-tooling.md), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

**Total Horizon** is built by **1 solo developer (Devand) working intensively with AI coding agents**. Two failure modes destroy solo-dev + AI projects faster than anything else:
1. **Unverified AI Slop & Drift:** Agents produce plausible-looking code that compiles, quietly introduces subtle regressions, adds speculative abstractions, or bloats scope.
2. **Bilingual Repository Friction:** Mixing Spanish and English across identifiers, comments, commits, and architecture docs creates inconsistent naming, degrades AI retrieval precision, and complicates open-source collaboration on GitHub (`war`).

---

## Decision

### 1. Lauren Tan (`@poteto` / `pstack`) Engineering Principles Baked into Kuro Engine

1. **Trust First, Then Parallelize ("Michelin Kitchen"):**
   - Devand defines architectural standards, domain models, and acceptance gates.
   - AI agents operate autonomously ONLY inside boundaries protected by hard automated checks (`tools/verify.ps1`, Clippy `#![deny(...)]`, crate DAG walls, Golden Checksum).
2. **All Code Is Slop Unless Verified (Evidence Before Confidence):**
   - Compiling is never proof of correctness.
   - Every bug fix MUST first reproduce the failure with an automated test, then fix it, then verify the pass.
   - Every optimization MUST prove both bit-identical determinism (`BLAKE3`) and empirical speedup (`kuro-headless --bench-module`).
   - Every Godot bridge change MUST pass live headless Godot 4.7 execution (`phase0_smoke.gd` + `main.tscn` boot test).
3. **Domain Modeling First & Types as Guardrails:**
   - Design domain types (`LocationId`, `StateId`, `Fx64`, `SimDate`, `KuroCommand`, Split Borrow Views) BEFORE writing implementation logic so invalid states fail to compile.
4. **Turn Corrections into Durable Constraints:**
   - Every real mistake encountered once is encoded permanently into a compiler lint, crate boundary, automated test, or `AGENTS.md` rule.
   - *Concrete example already applied:* Putting `#[global_allocator] MiMalloc` inside reloadable Windows `cdylib` `kuro-godot` caused `0xC0000005` on Godot Editor unload → permanently encoded into `AGENTS.md`, `ADR-002`, and `tools/verify.ps1` (`--import` exit code check).
5. **Subtract Before You Add & Redesign from First Principles:**
   - Eliminate duplicate documents, dead code paths, and speculative abstractions before adding new features.
   - Scope stays strictly locked to Lean MVP `v0.1` (**5 Phases · 22 Tasks · ~10–12 weeks**).
6. **Pragmatic Simplicity & Minimize Reader Load:**
   - Favor straightforward loops over clever generics; keep modules `< 400–500 LOC`; write concise, declarative documentation with zero fluff.

### 2. 100% English Engineering Standard
- **Engineering repository = 100% English:** All Rust code, GDScript, shaders, tooling scripts, identifiers, comments, tests, `.ron` keys/field names, commit messages, `AGENTS.md`, `README.md`, `PRD.md`, `PROPOSAL.md`, `PLAN.md`, and `ADR-001..014`.
- **Localized game content:** Player-facing text (events, UI labels, country/state descriptions) lives strictly in `data/localization/es/` and `data/localization/en/` so **Total Horizon** ships natively in Spanish and English without polluting the engineering codebase.

### 3. Authoritative Agent Entrypoint (`AGENTS.md`)
- `AGENTS.md` at the repository root acts as the single operational contract for every AI agent session, defining the crate DAG, banned patterns, mandatory verification commands, and the surgical optimization prompt template.

---

## Consequences

- **Positive:** Consistent, scannable, open-source-grade codebase; dramatically lower defect rate during AI-assisted iteration; durable guardrails that compound in value over every phase.
- **Negative / Cost:** Every feature and fix requires writing verification tests and running `tools/verify.ps1` before completion (adds ~2–5 seconds of execution time per check while preventing hours of silent regression hunting).
