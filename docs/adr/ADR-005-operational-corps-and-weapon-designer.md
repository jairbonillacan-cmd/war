# ADR-005: Operational Corps, Simple Weapon Designer, and Anti-Bloat Stockpile

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`FR-02`, `FR-03`, `NFR-01`), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

Warfare and weapons development are the centerpiece of **Total Horizon**, yet HOI4's late-game lag stems directly from two military design traps: *division spam* (10,000+ micro-divisions) and *stockpile bloat* (hundreds of captured/obsolete equipment variants iterated daily). Simultaneously, the game must remain fast, readable, and simple to play.

---

## Options Considered

1. **Operational Corps + Simple Axis Weapon Designer + Consolidated Fixed-Size Stockpile + Shared `CombatForecast` (CHOSEN):** High tactical & armament identity, low entity count (~4–18 Corps per Mexican bloc; < 3,000 globally), O(1) stockpile lookup, and Panzer Corps-level combat clarity.
2. **15-Slot Hyper-Granular Designer + Micro-Divisions (HOI4 NSB style):** Overwhelming UI, severe balance burden, and O(N) daily inventory churn.
3. **Flat "+10% Attack" Tech Buttons (No Weapon Designer):** Fails the core player fantasy of designing and fielding national weapon models.

---

## Decision

1. **Single Land Map Entity — Operational Corps (`CorpsId`):**
   - Fixed-capacity brigade array (`3–5` brigades in `v0.1`, up to `6` in `v0.2+`: Infantry, Artillery, Armor).
   - Controlled via direct orders (right-click / Shift-queue) or simple Assisted Frontline (`Defend` / `Attack`).
2. **Simple Weapon Designer (`WeaponModel`):**
   - Unlocking a tech generation lets the player name a national model (e.g., *"Jaguar Mk.I Tank"*, *"Mondragon-36 Rifle"*) and allocate Design Points across **3 clear axes in `v0.1`** (`Attack`, `Defense/Armor`, `Mass Production / Lower Cost`), expanding to a 4th axis (`Mobility/Range`) + 2 special module slots in `v0.2`.
3. **Consolidated Flat Stockpile (Zero Bloat):**
   - Fixed array `stockpile[FamilyIdx][TierBucket]` (`Current`, `Previous`, `Reserve`) per nation — O(1) reinforcement and capture consolidation (35% of encircled enemy weapons are normalized into the winner's equivalent tier).
4. **Single-Source Transparent Combat Math (`evaluate_combat_modifiers()`):**
   - Both the hover **Combat Forecast** (*Clear Advantage / Contested / Disadvantage*, Panzer Corps lesson) and the active **Battle Card** call the exact same pure `Fx64` function in `kuro-core`, exposing terrain, entrenchment, fortification, flanking, and supply modifiers explicitly with zero hidden math.
   - Internal execution uses a Split Borrow `CombatView<'a>` + existence-based `ActiveCombatTable` (`swap_remove`).

---

## Progressive Rollout (`v0.1` → `v0.2` → `v0.3`)

- **Lean MVP `v0.1`:** Land warfare only; **3 families** (`Infantry`, `Artillery`, `Armor`); **3-axis designer**; rail/hub supply; encirclements; EU5 state-capital auto-capture.
- **`v0.2`:** 4th axis (`Mobility/Range`), special modules (Night Vision, Reactive Armor, AI Link), and 4 Military Doctrines.
- **`v0.3`:** Add 3 families (`AirDrone`, `AirDefenseEW`, `Naval`) via `.ron` and enable Air/Coastal Naval systems.
