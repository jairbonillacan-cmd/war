# Total Horizon — Historical Systems, Geopolitical Knowledge Graph & Lore Architecture

- **Studio / Project / Engine:** Devand · Total Horizon · Kuro Engine
- **Timeline Coverage:** `1900 → 2100+` across all 6 canonical eras (`data/eras/eras.ron`)
- **Geographic Coverage:** `100%` of the world map (`196` external ISO-A3 countries + `country:MEX` + `8` Mexican regional blocs + `32` Mexican states + `27` international organizations + `19` strategic chokepoints = **`283` canonical graph nodes**)
- **Localization Contract:** `100%` bilingual key parity across `data/lore/localization/en/*.ron` and `data/lore/localization/es/*.ron`
- **Verification Gate:** Zero-dependency Python validator [`tools/lore-validator/validate_lore.py`](../../tools/lore-validator/validate_lore.py)

---

## 1. Master Architecture & Specification Documents

| Document | Scope |
| :--- | :--- |
| [SCHEMA_SPEC.md](SCHEMA_SPEC.md) | Authoritative `schema_version: 1` `.ron` specification: fixed-point `bp` bounds, enum whitelists, `kuro-script` Trigger/Effect opcodes, Graph ontology, and EN/ES localization parity rules. |
| [08-geopolitical-graph-and-ai-context.md](08-geopolitical-graph-and-ai-context.md) | Multi-hop causality ripple math, chokepoint disruption cascades, `v0.1 → v0.2 → v1.0` Off-Map promotion pipeline, and deterministic `kuro-ai` Dave Mark Utility AI (`O(N * k)`) integration. |
| [09-verification-audit-report.md](09-verification-audit-report.md) | Wave 1 automated QA and historical-rigor verification audit covering syntax, zero-float enforcement, 283-node coverage, referential integrity, bilingual parity, and git scope safety. |
| [VALIDATION_REPORT.md](VALIDATION_REPORT.md) | Final Wave 2 hardened validator gate report recording verified corpus counts, 283/283 single-component connectivity, 210/210 `kuro-ai` readiness, 19/19 chokepoint cascade coverage, and zero-error/zero-warning exit status. |

---

## 2. Regional Historical & Geopolitical Dossiers (`1900 → 2100+`)

| # | Dossier | Region / Scope | Assigned Nodes | Primary Data Shards |
| :-: | :--- | :--- | :---: | :--- |
| **01** | [01-mexico-flagship-dossier.md](01-mexico-flagship-dossier.md) | **Mexico Flagship** (8 Regional Blocs & 32 States) | 41 (`MEX` + 8 blocs + 32 states) | `mexico_situations`, `mexico_flagship`, `mexico_decisions`, `mexico_news`, `nodes_countries_mexico_blocs`, `edges_mexico` |
| **02** | [02-north-america-caribbean-dossier.md](02-north-america-caribbean-dossier.md) | **North America, Central America & Caribbean** | 23 countries | `regional_situations_americas_north`, `americas_north*`, `nodes/edges_americas_north` |
| **03** | [03-south-america-dossier.md](03-south-america-dossier.md) | **South America** | 12 countries | `regional_situations_americas_south`, `americas_south*`, `nodes/edges_americas_south` |
| **04** | [04-western-northern-europe-dossier.md](04-western-northern-europe-dossier.md) | **Western, Northern & Southern Europe** | 22 countries | `regional_situations_europe_west`, `europe_west*`, `nodes/edges_europe_west` |
| **05** | [05-eastern-europe-eurasia-dossier.md](05-eastern-europe-eurasia-dossier.md) | **Eastern Europe, Balkans, Russia/USSR, Caucasus & Central Asia** | 29 countries | `regional_situations_eurasia_east`, `eurasia_east*`, `nodes/edges_eurasia_east` |
| **06a** | [06a-mena-dossier.md](06a-mena-dossier.md) | **Middle East & North Africa (MENA)** | 23 countries | `regional_situations_mena`, `mena*`, `nodes/edges_mena` |
| **06b** | [06b-sub-saharan-africa-dossier.md](06b-sub-saharan-africa-dossier.md) | **Sub-Saharan Africa** | 48 countries | `regional_situations_africa_sub`, `africa_sub*`, `nodes/edges_africa_sub` |
| **07a** | [07a-east-asia-oceania-dossier.md](07a-east-asia-oceania-dossier.md) | **East Asia, Oceania & Antarctica** | 20 countries | `regional_situations_east_asia_oceania`, `east_asia_oceania*`, `nodes/edges_east_asia_oceania` |
| **07b** | [07b-south-se-asia-dossier.md](07b-south-se-asia-dossier.md) | **South & Southeast Asia** | 19 countries | `regional_situations_south_se_asia`, `south_se_asia*`, `nodes/edges_south_se_asia` |
| **Core** | [08-geopolitical-graph-and-ai-context.md](08-geopolitical-graph-and-ai-context.md) | **Global Eras, Situations, News, Orgs, Chokepoints & AI Context** | 46 (`27 org:*` + `19 chokepoint:*`) | `schema_manifest`, `eras_extended`, `global_situations`, `global_news`, `nodes_global_orgs_chokepoints`, `edges_global_cross_regional`, `ai_strategic_context` |

---

## 3. Six-Era Timeline Backbone

Defined in [`data/eras/eras.ron`](../../data/eras/eras.ron) and extended in [`data/lore/eras/eras_extended.ron`](../../data/lore/eras/eras_extended.ron):

| Era ID | Key | Span | Status | Nuclear Ladder Max | Strategic Signature |
| :-: | :--- | :---: | :--- | :-: | :--- |
| `0` | `industrial_empires` | `1900–1918` | `VerifiedHistorical` | Level 3 | Rail mobilization, trench artillery, dreadnought blockades. |
| `1` | `total_war` | `1919–1945` | `VerifiedHistorical` | Level 4 | Mechanized spearheads, strategic bombing, carrier warfare, 1945 atomic dawn. |
| `2` | `cold_war` | `1946–1991` | `VerifiedHistorical` | Level 5 | Thermonuclear triad, MAD deterrence, decolonization, proxy wars, space race. |
| `3` | `modern_era` | `1992–2025` | `VerifiedHistorical` | Level 5 | Precision ISR, drone saturation, cyber/sanctions grids, semiconductor supply chains. |
| `4` | `near_future` | `2026–2100` | `Projected` | Level 5 | Autonomous swarms, hypersonic anti-access, AI-grid buildouts, climate corridor shifts. |
| `5` | `endless_horizon` | `2101 → ∞` | `Projected` | Level 5 | Cislunar logistics, orbital solar power, directed-energy defense, repeatable frontier research. |

---

## 4. Data Directory Layout (`data/lore/`)

All `80` data and localization shards are registered in [`data/lore/schema_manifest.ron`](../../data/lore/schema_manifest.ron):

- **`data/lore/eras/`** — Extended era capabilities, warfare signatures, global modifiers, and AI doctrine shifts (`eras_extended.ron`).
- **`data/lore/situations/`** — Global systemic crises (`global_situations.ron`, 11 situations) plus 9 regional situation shards (`mexico` + 8 global regions).
- **`data/lore/events/`** — ADR-006 declarative `EventDef` packs with multi-step `ScheduleEvent` narrative chains across all 9 territorial shards.
- **`data/lore/decisions/`** — Strategic `DecisionDef` acts costing Political Power, Money, and Industrial Material across all 9 territorial shards.
- **`data/lore/news/`** — Breaking world, regional, and national `NewsDispatchDef` feeds (`global_news.ron` + 9 regional news shards).
- **`data/lore/graph/`** — `283` `GraphNode` definitions (`nodes_*.ron`), `850+` typed weighted `GraphEdge` causality records (`edges_*.ron`), and `ai_strategic_context.ron`.
- **`data/lore/localization/{en,es}/`** — Parallel English and natural Spanish string tables (`global_core.ron`, `mexico.ron`, and 8 regional shards) enforcing 100% 1:1 key parity.

---

## 5. Historical Rigor & Temporal Separation Policy

1. **Verified Historical (`1900–2025`):** Every event, situation, organization founding, chokepoint milestone, and dependency edge anchored in `1900–2025` carries `historical_status: VerifiedHistorical` alongside an English `verification_note` citing dates, treaties, or verifiable geopolitical facts.
2. **Projected Horizon (`2026–2100+`):** Every near-future and endless-horizon record (`reference_year >= 2026` or `era_start` in `near_future`/`endless_horizon`) MUST carry `historical_status: Projected` and is grounded in structural demographic, climate, energy, semiconductor, and corridor trends rather than speculative fiction.
3. **Zero Engine Contamination:** The lore and knowledge graph layers under `data/lore/`, `docs/history/`, and `tools/lore-validator/` remain strictly isolated from Lean MVP `v0.1` Rust/Godot crates (`crates/`, `client-godot/`), ready to mount cleanly behind `kuro-data` and `kuro-script` seams ([ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)).

---

## 6. Running Automated Validation

```powershell
# Full cross-shard validation (RON syntax, zero floats, 283-node coverage, referential integrity, EN/ES parity, git scope)
python tools/lore-validator/validate_lore.py

# Single-shard validation during authoring
python tools/lore-validator/validate_lore.py --shard global_core
```
