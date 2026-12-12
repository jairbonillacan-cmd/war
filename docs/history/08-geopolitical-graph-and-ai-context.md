# Geopolitical Knowledge Graph & `kuro-ai` Strategic Context Architecture

- **Project / Studio / Engine:** Total Horizon · Devand · Kuro Engine
- **Scope:** Cross-regional causality graph (`283` canonical nodes, `850+` typed edges), 19/19 chokepoint disruption cascades, `v0.1 → v0.2 → v1.0` Off-Map promotion pipeline, and deterministic `kuro-ai` Utility AI (`O(N * k)`) integration.
- **Related:** [SCHEMA_SPEC.md](SCHEMA_SPEC.md), [09-verification-audit-report.md](09-verification-audit-report.md), [VALIDATION_REPORT.md](VALIDATION_REPORT.md), [ADR-006](../adr/ADR-006-data-driven-events-and-post-2100-extensibility.md), [ADR-007](../adr/ADR-007-off-map-geopolitical-actors-in-mvp.md), [ADR-008](../adr/ADR-008-read-only-utility-ai-and-solo-dev-workflow.md), [ADR-013](../adr/ADR-013-modular-architecture-swappable-seams-and-migration.md)
- **Canonical Data:** [`nodes_global_orgs_chokepoints.ron`](../../data/lore/graph/nodes_global_orgs_chokepoints.ron), [`edges_global_cross_regional.ron`](../../data/lore/graph/edges_global_cross_regional.ron), [`ai_strategic_context.ron`](../../data/lore/graph/ai_strategic_context.ron)

---

## 1. Architectural Role in Kuro Engine

Grand strategy worlds fail in one of two ways: either nations behave as isolated islands that ignore shocks outside their borders, or diplomacy runs an `O(N^2)` pairwise matrix that collapses late-game tick times and breaks determinism. Total Horizon resolves both tensions with a **data-driven, integer-weighted Geopolitical Knowledge Graph** compiled at startup into dense SoA adjacency arrays inside `kuro-data` and read immutably by `kuro-ai`.

```mermaid
flowchart LR
    RON["data/lore/graph/*.ron\n(283 Nodes · 850+ Edges · AI Context)"]
    COMP["kuro-data Startup Compiler\n(Dense u16 IDs · CSR Adjacency)"]
    SIM["kuro-core WorldState\n(SimDate · Situations · Edge Weights)"]
    RIP["Ripple & Chokepoint Engine\n(Integer bp Decay · Hop Cap <= 4)"]
    AI["kuro-ai Read-Only Utility AI\n(&WorldState -> Vec<SimCommand>)"]

    RON --> COMP
    COMP --> SIM
    SIM --> RIP
    RIP --> SIM
    SIM -->|"Immutable &WorldState + O(N*k) Slice"| AI
    AI -->|"Validated SimCommand Only"| SIM
```

### Hard Determinism Guarantees
- **Zero floats:** Every edge weight, ripple decay, chokepoint shock, and AI consideration uses integer basis points (`0..=10000` or `-10000..=10000`) and `Fx64` arithmetic.
- **Zero `HashMap`:** Adjacency lists compile to sorted Compressed Sparse Row (`CSR`) `Vec<EdgeEntry>` ordered by `(source_id, target_id, edge_kind_id)`. Iteration order is identical across operating systems and CPU core counts (`BLAKE3` parity `1 == 2 == 4 == 8`).
- **Read-only AI boundary:** `kuro-ai` inspects `&WorldState` and static graph projections; any graph mutation (sanctions, alliances, chokepoint interdiction) passes through `kuro-core` command validation identically to human player orders.

---

## 2. Graph Ontology & Node Topology (`283` Canonical Nodes)

| Node Class | Prefix | Count | Runtime Presence | Purpose |
| :--- | :--- | :---: | :--- | :--- |
| Sovereign Countries (External) | `country:<ISO_A3>` | 196 | `OffMap` (`v0.2`) → `OnMap` (`v1.0`) | Matches `world_meta.ron` 1:1 across 8 regional shards. |
| Mexico Flagship Nation | `country:MEX` | 1 | `MvpOnMap` | Anchors `v0.1` unified narrative & `v1.0` world map. |
| Mexican Regional Blocs | `bloc:bloc_*` | 8 | `MvpOnMap` (`v0.1` playable factions) | Matches `data/scenarios/mexico_blocks.ron`. |
| Mexican Subnational States | `state:state_*` | 32 | `MvpOnMap` (`v0.1` map states) | Targets for `ControlsState`, `AddStateInfra`, and events. |
| International Organizations | `org:*` | 27 | `GlobalSystemic` | Collective defense, single markets, customs unions, cartels, forums. |
| Strategic Chokepoints | `chokepoint:*` | 19 | `MvpOnMap` (2 MX) / `V10WorldOnMap` (17) | Maritime canals, straits, and cross-border freight arteries. |
| **Total Canonical Nodes** | — | **283** | — | **Zero duplicates, 100% referential integrity.** |

### Era-Windowed Graph Projection
Every `GraphEdge` carries `(era_start, era_end)`. When a campaign initializes at any bookmark (`1900`, `1936`, `1947`, `1992`, `2026`, `2101+`), `kuro-data` activates only edges whose era window covers the active era. As the simulation advances across eras (or fires `EraTransition` edges and `SituationResolution` `EdgeDelta`s), historical empires dissolve into successor blocs (e.g., `country:GBR → country:USA` Atlantic financial handover, `country:FRA / country:DEU → org:eu` supranational pooling, `country:MEX → org:usmca` nearshoring pivot) without hardcoding calendar branches in Rust.

---

## 3. Multi-Hop Causality Ripple Engine

When an event option, situation resolution, or war declaration emits a shock on node `u`, the ripple engine propagates deterministic integer deltas across outgoing/reverse dependency edges using [`ripple_rules`](../../data/lore/graph/ai_strategic_context.ron):

```text
Given initial shock delta_0 (bp) on node u with edge_kind k:
  rule = ripple_rules[k]   // (ripple_decay_bp, max_hops, ai_alert_delta_bp)
  queue = [(u, hop = 0, mag = delta_0)]
  while queue not empty:
      (curr, h, mag) = pop_front_sorted(queue)
      if h >= rule.max_hops: continue
      for edge in csr_neighbors(curr, k):
          // Weight-scaled fixed-point integer attenuation (truncate toward zero)
          next_mag = (mag * edge.weight_bp / 10000) * rule.ripple_decay_bp / 10000
          if abs(next_mag) < 50: continue   // Noise floor prevents graph-wide churn
          apply_actor_ripple(edge.neighbor, next_mag, rule.ai_alert_delta_bp)
          enqueue(edge.neighbor, h + 1, next_mag)
```

### Traversal Direction by Vector Class
- **Supply-side shocks** (`EnergyDependency`, `SemiconductorDependency`, `FoodDependency`, `CriticalMineralDependency`, `SupplyChainDependency`, `ChokepointExposure`): traverse **reverse** from disrupted supplier/chokepoint `target` to dependent `source` actors.
  - *Example:* A disruption at `country:NLD` (EUV lithography) traverses reverse to `country:TWN` (`9400 bp`), then hop-2 reverse along `SemiconductorDependency` (`decay 8200 bp`, `max_hops 3`) to `country:USA`, `org:eu`, `country:CHN`, `country:IND`, and `country:MEX`.
- **Financial & alliance contagion** (`FinancialExposure`, `Alliance`, `Rivalry`, `EventRipple`): traverse **forward/bidirectional** up to `max_hops` (`4` hops for `FinancialExposure` to reproduce 1929 and 2008 global credit freezes; `3` hops for `Alliance` and `Rivalry` to model 1914 mobilization cascades).
- **Noise floor (`50 bp` = `0.5%`):** Guarantees finite, bounded propagation and eliminates floating-point drift or microscopic global oscillations.

---

## 4. Chokepoint Disruption Cascades

Chokepoints are first-class `GraphNode`s coupled to exposed countries (`ChokepointExposure`), controlling states (`ChokepointControl`), and overflow bypasses (`EventRipple`). All `19` chokepoints define deterministic cascade tables in [`ai_strategic_context.ron`](../../data/lore/graph/ai_strategic_context.ron) backed by corresponding `EventRipple` edges in [`edges_global_cross_regional.ron`](../../data/lore/graph/edges_global_cross_regional.ron):

```mermaid
flowchart TD
    BAB["chokepoint:bab_el_mandeb\n(Interdiction Shock)"]
    SUEZ["chokepoint:suez_canal\n(EventRipple 9500 bp)"]
    CAPE["chokepoint:cape_of_good_hope\n(Reroute Overflow 8800 bp)"]
    NSR["chokepoint:northern_sea_route\n(Near-Future Seasonal Bypass 6100 bp)"]
    EU["org:eu · country:DEU · country:GBR\n(ChokepointExposure 7900-8700 bp)"]
    CHN["country:CHN\n(ChokepointExposure 8600 bp)"]
    EGY["country:EGY\n(ChokepointControl 9500 bp -> Canal Revenue Loss)"]

    BAB --> SUEZ
    BAB --> CAPE
    SUEZ --> CAPE
    SUEZ --> NSR
    SUEZ --> EU
    SUEZ --> CHN
    SUEZ --> EGY
```

### Dual-Hemisphere Resonance (`Panama` ↔ `Tehuantepec` ↔ `Laredo`)
Total Horizon explicitly bridges Mexico's `v0.1` map into the global chokepoint network:
1. **`chokepoint:laredo_border_corridor`** (`MvpOnMap`, controlled by `bloc:bloc_northeast`) couples `country:USA`, `country:MEX`, and `bloc:bloc_bajio` (`8600–9200 bp`). Disruptions propagate directly into North American automotive and industrial output.
2. **`chokepoint:tehuantepec_isthmus`** (`MvpOnMap`, controlled by `bloc:bloc_gulf_south`) starts as an interior Mexican bridge (`industrial_empires`–`cold_war`), modernizes into the CIIT Line Z interoceanic rail (`modern_era`, December 2023), and acts as a projected dry-canal relief valve when drought constrains `chokepoint:panama_canal` (`near_future`, `EventRipple 6800 bp`).

---

## 5. Off-Map → On-Map Promotion Path (`v0.1 → v0.2 → v1.0`)

Per [ADR-007](../adr/ADR-007-off-map-geopolitical-actors-in-mvp.md), every external power uses the exact same `NationId` and diplomatic command contract before and after it gains physical map provinces:

```mermaid
flowchart LR
    V01["v0.1 Lean MVP (Mexico)\n8 OnMap Regional Blocs\n+ 1 Unified External Market"]
    V02["v0.2 Mexico Complete\n8 OnMap Regional Blocs\n+ 5 OffMap Geopolitical Powers\n(USA · Europe · Eurasia/Asia · LatAm · Global Markets)"]
    V10["v1.0 World 1900-2100+\n197 Physical OnMap Countries\n+ 27 Orgs + 19 Chokepoints"]

    V01 -->|"Split offmap_global_markets\nvia ai_strategic_context.ron"| V02
    V02 -->|"Promote TerritoryPresence::OffMap -> OnMap\nZero kuro-core rewrites"| V10
```

| Milestone | On-Map Actors | Off-Map Actors | Diplomatic Capabilities |
| :--- | :--- | :--- | :--- |
| **`v0.1` Lean MVP** | 8 Mexican Blocs (`bloc:*`) | `v01_external_market` (mapped to `offmap_global_markets`) | Arms/material buy & sell, price spreads, on-map alliances & wars. |
| **`v0.2` Mexico Complete** | 8 Mexican Blocs (`bloc:*`) | `offmap_usa`, `offmap_europe`, `offmap_eurasia_asia`, `offmap_latam`, `offmap_global_markets` | Competing arms/tech licenses, sovereign loans, sanctions pressure, peace conferences. |
| **`v1.0` World Map** | `country:MEX` + 196 External Countries (`197` total) | None (all promoted via `v10_promotes_to`) | Full multi-front war, nuclear escalation ladder (`0..=5`), global situations, UN/NATO/BRICS diplomacy. |

Every `GraphNode` carries `promotion_tier` (`MvpOnMap`, `V02OffMapPower`, `V10WorldOnMap`, `GlobalSystemic`) and `offmap_power_group`, allowing scenario loaders to aggregate regional events onto the active `v0.2` off-map power automatically (e.g., an energy shock in `country:SAU` shifts `offmap_global_markets` material prices for Mexican blocs in `v0.2` without spawning Saudi provinces).

---

## 6. Dave Mark Utility AI Integration (`kuro-ai`, `O(N * k)`)

Per [ADR-008](../adr/ADR-008-read-only-utility-ai-and-solo-dev-workflow.md), `kuro-ai` evaluates decisions deterministically in `Fx64` without `O(N^2)` scans:

1. **Bounded Relevant Actors (`k <= 8` per nation, hard cap `12`):**
   - Each actor in [`ai_strategic_context.ron`](../../data/lore/graph/ai_strategic_context.ron) declares a prioritized `relevant_actors` slice (`salience_bp` in `0..=10000`) covering neighbors, allies, rivals, chokepoints, and key suppliers.
   - At `N = 197` nations and `k = 8`, the Monthly Strategist evaluates at most `1,576` directed relations per month instead of `38,612` (`24.5×` work reduction), keeping monthly strategic ticks comfortably inside sub-millisecond budgets.
   - Dynamic shocks (`DisruptChokepoint`, `AtWarWith`, high `ai_alert_delta_bp`) may temporarily promote up to `4` transient actors into the actor's active slots (staying within the hard `12`-actor cap).
2. **Ten Doctrine Archetypes + Era Shifts:**
   - Base weights come from `posture_archetypes` (`expansion_bias_bp`, `trade_priority_bp`, `alliance_loyalty_bp`, `deterrence_weight_bp`, `infrastructure_bias_bp`, `intervention_threshold_bp`, `nuclear_veto_bp`, `hysteresis_bonus_bp`) and `response_curve` (`Linear`, `Quadratic`, `SquareRoot`, `Step`).
   - Active era modifiers from [`eras_extended.ron`](../../data/lore/eras/eras_extended.ron) (`ai_doctrine_shifts`) add signed bp deltas per posture—for example, raising `deterrence_weight_bp` by `+1400..+1500 bp` during `cold_war` MAD deterrence and boosting `trade_priority_bp` by `+1200 bp` for `MercantileTrader` nations during `modern_era` globalization.
3. **Veto Rule, Compensation Factor & Hysteresis:**
   - Any consideration scoring `0` immediately vetoes the candidate command (e.g., `nuclear_veto_bp >= 9400` blocks strategic nuclear release unless homeland existential collapse exceeds threshold).
   - Multi-consideration actions apply Dave Mark's compensation factor in `Fx64`: `score + (1 - score) * (1 - 1/N) * score`.
   - Active strategic objectives receive `hysteresis_bonus_bp` (`+1000..+1600 bp`, default `+12%`) to eliminate front-line army strobing and diplomatic flip-flopping.
