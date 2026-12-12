# ADR-007: International Politics in Mexico MVP via Promotable Off-Map Actors

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`FR-05`), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

The Lean MVP focuses its playable map strictly on **Mexico**, yet international politics (buying/selling weapons, managing external trade, alliances, sanctions) is a core pillar of Total Horizon. Building 195 countries on the map in `v0.1` would destroy scope, while omitting external diplomacy entirely would delay validating our diplomatic data model.

---

## Options Considered

1. **Unified `NationTable` with `TerritoryPresence::OnMap | OffMap` (CHOSEN):** Supports real international trade/arms dealing in the Mexico MVP using the exact same `NationId` and diplomatic command schema that will drive the `v1.0` World Map.
2. **No External Diplomacy in MVP:** Leaves a core gameplay pillar untested until `v1.0`.
3. **Add Full USA + Central America to MVP Map:** Triples GIS, historical, and balance burden before validating core Mexican gameplay.

---

## Decision

1. **Unified Actor Model:** Every geopolitical entity in `kuro-core` carries `presence: TerritoryPresence`:
   - `OnMap`: Controls physical Mexican states (`8` regional blocs in `v0.1`; all countries in `v1.0`).
   - `OffMap`: External international actor capable of arms sales/purchases, industrial material trade, treaties, tech licenses (`v0.2`), loans, and sanctions (`v0.2`).
2. **Seamless Promotion to World Map (`v1.0`):** When `data/maps/world/` loads, external `NationId`s switch from `OffMap` to `OnMap` in scenario `.ron` files with zero changes to `kuro-core` diplomacy logic or UI bindings.

---

## Progressive Rollout (`v0.1` → `v0.2` → `v1.0`)

- **Lean MVP `v0.1`:** On-map diplomacy (*Relations, Alliance, Declare War, Simple Peace Treaty annexing occupied states*) + **1 unified `OffMap` External Market** (buy/sell weapons and Industrial Material with Money).
- **`v0.2`:** Expand data to **5 Off-Map Powers** (*USA, Europe, Asia/Eurasia Bloc, Latin America, UN/Global Markets*) with tech licenses, loans, sanctions, and full Peace Conferences (satellites/reparations).
- **`v1.0`:** Promote all `OffMap` powers to physical `OnMap` nations on the world map.
