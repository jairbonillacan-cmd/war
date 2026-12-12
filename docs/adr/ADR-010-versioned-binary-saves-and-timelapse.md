# ADR-010: Atomic Versioned Binary Saves (`.kurosave`) and Timelapse Log

- **Status:** Accepted
- **Date:** 2026-12-12
- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Related:** [PRD.md](../PRD.md) (`NFR-03`, `NFR-04`), [ADR-002](ADR-002-dod-soa-simulation-and-fx64-determinism.md), [ADR-013](ADR-013-modular-architecture-swappable-seams-and-migration.md)

---

## Context

Text-based Paradox savegames grow to 30–80 MB and freeze the game for seconds on autosave. Corrupt saves during power loss or silent mod/version mismatches ruin long `1900–2100+` campaigns.

---

## Decision

1. **Versioned Binary Container (`crates/kuro-save`, Seam #4):**
   - **Block 1 — Fixed Header (16 bytes):** Magic `b"KURO"`, `format_version: u32`, `header_json_len: u32`, `flags: u32`.
   - **Block 2 — Uncompressed Preview JSON:** `game_version`, `scenario_id`, `player_nation`, `sim_date`, `map_id`, `active_mods`, `state_checksum_blake3` — allows instant load-menu listing (< 5 ms) without decompressing `WorldState`.
   - **Block 3 — Compressed Payload (`postcard + zstd` level 3):** Full deterministic `WorldState` (SoA tables + PRNG state + event cooldowns) plus compact append-only `TimelapseLog` deltas in `v0.3`.
2. **Atomic Crash-Safe Writes:**
   - Background I/O thread compresses, writes to `<name>.kurosave.tmp`, calls `sync_all()`, and executes atomic `rename` onto `<name>.kurosave`. Zero corrupted saves on crash.
3. **Round-Trip Determinism Gate:**
   - Automated test verifies `run(100 days) == run(50 days) -> save -> load -> run(50 days)` with bit-identical `BLAKE3` checksum.

---

## Progressive Rollout (`v0.1` → `v0.3`)

- **Lean MVP `v0.1`:** Full `.kurosave` atomic container (`< 40 ms`), 1 manual slot + 1 annual autosave, and round-trip checksum test.
- **`v0.3`:** 3 rotating autosave slots, schema migrators (`v1 → v2`), and interactive post-campaign **Timelapse** playback.
