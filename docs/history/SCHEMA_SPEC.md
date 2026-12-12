# Total Horizon Lore Schema Specification (`data/lore/**`)

- **Status:** Authoritative for `schema_version: 1`
- **Owner:** graph-architect
- **Related:** [ADR-006](../adr/ADR-006-data-driven-events-and-post-2100-extensibility.md) (events, bytecode, `1900 → ∞`), [ADR-007](../adr/ADR-007-off-map-geopolitical-actors-in-mvp.md) (off-map actors), [ADR-008](../adr/ADR-008-read-only-utility-ai-and-solo-dev-workflow.md) (read-only Utility AI), [ADR-011](../adr/ADR-011-reactive-godot4-ui-and-localization.md) (localization), [ADR-014](../adr/ADR-014-engineering-philosophy-english-standard-and-ai-workflow.md) (English standard)
- **Validator:** `tools/lore-validator/validate_lore.py`

This file is the single contract between content authors, the validator, and the future `kuro-data` / `kuro-script` loaders. Field names and enum variants listed here are the whitelist. Anything else is a validation error.

---

## 1. Global Rules

| Rule | Contract |
| :--- | :--- |
| Encoding | UTF-8 without BOM. RON syntax only. |
| Language | Identifiers, keys, comments, `verification_note`: English. Player copy lives only in `data/lore/localization/{en,es}/*.ron`. |
| Numbers | **Integers only.** Any float literal (`1.5`, `2e3`) fails validation. |
| Basis points | `*_bp` fields are fixed-point basis points. `10000 bp = 100%`. Signed deltas: `-10000..=10000`. Unsigned weights (`weight_bp`, `stability_bp`, `base_power_bp`, `economic_weight_bp`, `military_weight_bp`, `ai_weight_bp`, `salience_bp`, doctrine curve weights, `ripple_decay_bp`): `0..=10000`. |
| Dates | `reference_date: "YYYY-MM-DD"` string; `reference_year: i32`. The simulation uses `SimDate { day_index: i64 }` (`0 = 1900-01-01`). |
| No year switches | Triggers never compare raw years. Temporal gating uses `EraAtLeast`, `EraIs`, `HasCapability`, `HasGlobalFlag` (scenario bookmarks set flags). |
| Historical rigor | `reference_year <= 2025` + `VerifiedHistorical` ⇒ `verification_note` length `>= 12`. `reference_year >= 2026` ⇒ `historical_status: Projected` (never `VerifiedHistorical`). |
| IDs | Globally unique per entity class across all shards. Prefixes below are mandatory. |

### 1.1 ID Prefixes

| Entity | Prefix | Example |
| :--- | :--- | :--- |
| Country node | `country:<ISO_A3>` | `country:MEX` |
| Mexican regional bloc node | `bloc:bloc_<name>` | `bloc:bloc_bajio` |
| Mexican state node | `state:state_<name>` | `state:state_veracruz` |
| International organization node | `org:<name>` | `org:usmca` |
| Chokepoint node | `chokepoint:<name>` | `chokepoint:strait_of_hormuz` |
| Off-map power (AI catalog only) | `offmap_<name>` | `offmap_usa` |
| v0.1 external market (AI catalog only) | `v01_external_market` | — |
| Situation | `sit_` | `sit_global_great_depression` |
| Situation resolution | `res_` | `res_global_depression_new_deal_recovery` |
| Event | `evt_` | `evt_mx_oil_expropriation` |
| Event option | `opt_` (unique within its event) | `opt_a` |
| Decision | `dec_` | `dec_mx_isthmus_rail` |
| News dispatch | `news_` | `news_global_black_tuesday_1929` |
| Graph edge | `edge_` | `edge_global_chn_malacca_energy` |

### 1.2 Canonical Era Keys

From [`data/eras/eras.ron`](../../data/eras/eras.ron). Every `era_key`, `era_keys[]`, `era_start`, `era_end` must be one of:

| Key | Years |
| :--- | :--- |
| `industrial_empires` | 1900–1918 |
| `total_war` | 1919–1945 |
| `cold_war` | 1946–1991 |
| `modern_era` | 1992–2025 |
| `near_future` | 2026–2100 |
| `endless_horizon` | 2101 → ∞ |

`era_end: None` means "still active in the latest loaded era". `era_end: Some(k)` means the record is inactive after era `k` ends (inclusive).

---

## 2. Enum Whitelists

The whitelist is the union of the coordinator briefs (board #1–#9) and the refined vocabulary (board #13, #14).

| Enum | Variants |
| :--- | :--- |
| `HistoricalStatus` | `VerifiedHistorical`, `Projected` |
| `Scope` | `World`, `Regional`, `National`, `Subnational` |
| `Severity` | `Flash`, `Urgent`, `Major`, `Bulletin`, `Routine`, `Feature` |
| `Category` | `Political`, `Military`, `Economic`, `Infrastructure`, `Disaster`, `Diplomatic`, `Technology`, `Social` |
| `NodeKind` | `Country`, `RegionalBloc`, `SubnationalState`, `InternationalOrg`, `Chokepoint`, `ResourceCorridor` |
| `PromotionTier` | `MvpOnMap`, `V02OffMapPower`, `V10WorldOnMap`, `GlobalSystemic` |
| `Direction` | `Bidirectional`, `Directed` |
| `AiPosture` | `HegemonicGuarantor`, `RevisionistChallenger`, `PragmaticBalancer`, `MercantileTrader`, `RegionalHegemon`, `NonAlignedHedger`, `FrontlineDefender`, `ResourceRentier`, `FortressIsolationist`, `FragileSurvivor`, plus sentinel `NonActor` (chokepoints / corridors that never emit commands). Additional author variants resolve through `posture_aliases` in [`ai_strategic_context.ron`](../../data/lore/graph/ai_strategic_context.ron). |
| `ResponseCurve` | `Linear`, `Quadratic`, `SquareRoot`, `Step` |

### 2.1 `EdgeKind` (also `EdgeDelta.relation`, `RelevantActor.relation`, `RippleRule.edge_kind`)

| Variant | Direction semantics (`Directed`) |
| :--- | :--- |
| `Alliance` | Mutual defense / formal treaty alliance. |
| `DiplomaticAlignment` | Positive political alignment without a defense clause. |
| `Rivalry` | Strategic competition. |
| `TerritorialDispute` | Contested territory or maritime claim. |
| `Membership` / `InstitutionalMembership` | `source` is member of `target` (`org:*`). |
| `TradeDependency` | `source` depends on `target` as a market or supplier. |
| `EnergyDependency` | `source` imports energy from / through `target`. |
| `SemiconductorDependency` | `source` depends on chips or tooling from `target`. |
| `FoodDependency` | `source` imports staple food from `target`. |
| `CriticalMineralDependency` | `source` depends on minerals mined or refined by `target`. |
| `SupplyChainDependency` | `source` production network depends on `target`. |
| `ArmsSupply` | `source` supplies weapons to `target`. |
| `FinancialExposure` | `source` is financially exposed to `target` (contagion path). |
| `MigrationCorridor` | Net migration flows `source → target`. |
| `ChokepointExposure` | `source` trade/energy transits `target` (`chokepoint:*`). |
| `ChokepointControl` | `source` physically controls or can close `target`. |
| `ProxySupport` / `ProxyConflict` | `source` backs forces against or within `target`. |
| `SanctionsPressure` | `source` sanctions `target`. |
| `InfrastructureLink` | Physical link (pipeline, rail, cable, canal bypass). |
| `EventRipple` | Pure causal coupling used by cascades (`chokepoint → chokepoint`, `org → org`). |
| `CulturalHistoricalTie` | Language, diaspora, colonial or historical tie. |
| `EraTransition` | Sovereignty or hegemony shift from `source` to `target` across eras. |

Rule: a dependency edge always points from the **exposed** actor to the **provider**. Ripple propagation walks edges in reverse for supply shocks (provider shock → exposed actors) and forward for demand shocks.

---

## 3. Trigger Opcodes (compiled by `kuro-script` to integer bytecode)

Symbolic names resolve to dense `u16`/`u32` IDs at load. Unknown symbols fail boot with `file:line`.

| Opcode | Arguments | Notes |
| :--- | :--- | :--- |
| `AllOf([..])`, `AnyOf([..])`, `Not(..)` | trigger tree | Boolean combinators. |
| `Always` | — | Constant true. |
| `HasFlag("x")` | nation flag | Evaluated for the scoped actor. |
| `HasGlobalFlag("x")` | world flag | Scenario bookmarks set these. |
| `HasCapability("cap_x")` | capability flag | Unlocked by eras/techs (ADR-006). |
| `IsActor("country:X")` | node ID | Scopes an event to one actor. |
| `EraAtLeast("era_key")`, `EraIs("era_key")` | era key | Preferred temporal gate. |
| `DateAtLeast("YYYY-MM-DD")` | date | Historical bookmark anchor only; compiled to a `day_index` compare. Not for mechanics gating. |
| `ControlsState("state_x")` | state key | — |
| `TreasuryAtLeast(i64)` | money | — |
| `StabilityBelow(bp)` (alias `StabilityBelowBp`), `StabilityAtLeast(bp)` (alias `StabilityAtLeastBp`) | bp | — |
| `AtWar`, `AtWarWith("country:X")` | — | — |
| `WorldTensionAtLeast(bp)` (alias `WorldTensionAtLeastBp`) | bp | Global tension meter. |
| `ChokepointDisrupted("chokepoint:x")` | node ID | True while a disruption is active. |
| `EdgeWeightAtLeast(source: "..", target: "..", kind: EdgeKind, value_bp: u16)` | graph query | Read-only. `weight_bp:` accepted as alias. |
| `SituationProgressAtLeast(id: "sit_..", value_bp: u16)` | situation | `progress_bp:` accepted as alias. |
| `GlobalModifierAtLeast(stat: "..", value_bp: i32)` | modifier | — |

## 4. Effect Opcodes

| Opcode | Arguments |
| :--- | :--- |
| `AddMoney(i64)`, `AddMaterial(i64)`, `AddManpower(i64)`, `AddPoliticalPower(i32)` | scalar |
| `AddStability(bp)` (alias `AddStabilityBp`) | bp |
| `SetFlag("x")`, `ClearFlag("x")`, `SetGlobalFlag("x")`, `ClearGlobalFlag("x")` | flag |
| `AddStateInfra("state_x", i32)` | state + levels |
| `ScheduleEvent(id: "evt_..", delay_days: u32)` | must resolve to an `EventDef.id` |
| `AddGlobalModifier(stat: "..", value_bp: i32, duration_days: u32)` | world modifier |
| `AddTension(bp)` (alias `AddWorldTensionBp`) | bp |
| `AddSituationProgress(id: "sit_..", delta_bp: i32)` | situation |
| `DisruptChokepoint(id: "chokepoint:..", severity_bp: u16, duration_days: u32)` | starts a cascade (see §7) |
| `ShiftEdge(source: "..", target: "..", relation: EdgeKind, delta_bp: i32)` | graph mutation via command |
| `UnlockCapability("cap_x")` | capability |
| `StartSituation("sit_..")`, `EndSituation("sit_..")` | situation lifecycle |

`EventOption.graph_ripples` holds either `EdgeDelta(source: "..", target: "..", relation: EdgeKind, delta_bp: i32)` (preferred, explicit pair) or `GraphRipple(source: "..", edge_kind: EdgeKind, delta_bp: i32, max_hops: u8)` (fan-out along every matching edge). Propagation constants come from `ripple_rules`.

---

## 5. File Schemas

All files start with `schema_version: 1`. Content files carry `region_id` (situations, events, decisions, news) or `shard_id` (graph).

### 5.1 Situations (`data/lore/situations/*.ron`)

```ron
(
    schema_version: 1,
    region_id: "global",
    situations: [
        SituationDef(
            id: "sit_...", title_key: "...", desc_key: "...",
            era_keys: ["total_war"], scope: World,
            historical_status: VerifiedHistorical, reference_year: 1929, reference_date: "1929-10-29",
            verification_note: "...",
            primary_actors: ["country:USA"],
            trigger: AllOf([EraIs("total_war"), HasGlobalFlag("bookmark_1929")]),
            monthly_progress_bp: 250, max_progress_bp: 10000,
            monthly_effects: [AddGlobalModifier(stat: "trade_volume", value_bp: -300, duration_days: 30)],
            milestones: [
                SituationMilestone(threshold_bp: 5000, label_key: "...", trigger_event_id: None, news_dispatch_id: Some("news_...")),
            ],
            resolutions: [
                SituationResolution(
                    id: "res_...", label_key: "...", trigger: HasGlobalFlag("..."), effects: [...],
                    graph_edge_deltas: [EdgeDelta(source: "country:MEX", target: "country:USA", relation: DiplomaticAlignment, delta_bp: 300)],
                ),
            ],
        ),
    ],
)
```

### 5.2 Events (`data/lore/events/*.ron`)

`EventDef(id, title_key, desc_key, era_key, category, historical_status, reference_year, reference_date, verification_note, actor_tags, cooldown_days, weight, is_chain_followup, news_dispatch_id, trigger, options: [EventOption(id, label_key, ai_weight_bp, effects, graph_ripples)])`

- `is_chain_followup: true` events never fire from the monthly pulse; only `ScheduleEvent` reaches them.
- Pacing Director (ADR-006): per-nation cooldown ~90–150 days between pulses.

### 5.3 Decisions (`data/lore/decisions/*.ron`)

`DecisionDef(id, title_key, desc_key, era_keys, category, historical_status, reference_year, verification_note, actor_tags, cost_pp, cost_money, cost_material, cooldown_days, ai_utility_base_bp, trigger, effects, news_dispatch_id)`

### 5.4 News (`data/lore/news/*.ron`)

`NewsDispatchDef(id, scope, severity, era_key, historical_status, reference_year, reference_date, verification_note, headline_key, body_key, flavor_response_key, origin_actor, affected_actors, trigger_source)`

- `trigger_source: Some(id)` resolves to an `EventDef.id`, `SituationDef.id`, or `DecisionDef.id`; otherwise `None`.

### 5.5 Graph Nodes (`data/lore/graph/nodes_*.ron`)

`GraphNode(id, kind, iso_a3, world_key, region_key, promotion_tier, offmap_power_group, name_key, summary_key, strategic_tags, base_power_bp, ai_posture, era_profiles: [EraSnapshot(era_key, alignment_tag, stability_bp, economic_weight_bp, military_weight_bp)])`

- `Country`: `iso_a3: Some("XXX")`, `world_key: Some("country_<name>")` matching `data/maps/world_mvp/world_meta.ron`.
- `RegionalBloc`, `SubnationalState`, `InternationalOrg`, `Chokepoint`: `iso_a3: None`, `world_key: None`.
- `InternationalOrg` uses `promotion_tier: GlobalSystemic`. Chokepoints inside Mexico use `MvpOnMap`; others `V10WorldOnMap`.
- Era profiles are listed only for eras where the node exists.

### 5.6 Graph Edges (`data/lore/graph/edges_*.ron`)

`GraphEdge(id, source, target, kind, direction, weight_bp, era_start, era_end, historical_status, trigger_event_id, rationale_key, verification_note)`

- `source`, `target` resolve to existing `GraphNode.id`. `rationale_key` may be shared by thematically identical edges.

### 5.7 Eras Extended (`data/lore/eras/eras_extended.ron`)

`EraExtendedDef(era_key, era_id, start_year, end_year, name_key, summary_key, historical_status, reference_year, verification_note, capability_flags, warfare_signatures: [WarfareSignature(id, weight_bp)], global_modifiers_bp: [GlobalModifierBp(stat, value_bp)], nuclear_ladder_unlocked, nuclear_ladder_max_level, ai_doctrine_shifts: [DoctrineShift(posture, expansion_bias_delta_bp, trade_priority_delta_bp, deterrence_weight_delta_bp, intervention_threshold_delta_bp)])`

- `era_id`, `start_year`, `end_year` must equal `data/eras/eras.ron`. `research_cost_scale_bp` stays in `eras.ron` only (no duplication).
- `nuclear_ladder_max_level`: `0..=5` (ladder in [02-long-term-vision](../reference/02-long-term-vision-1900-to-2100-plus.md#3-nuclear-escalation-ladder--gray-zone-warfare-v10)). Levels `>= 4` still require `HasCapability("cap_fission_weapons")`.

### 5.8 AI Strategic Context (`data/lore/graph/ai_strategic_context.ron`)

Top-level fields: `schema_version`, `context_id`, `v01_external_market`, `offmap_powers`, `promotion_path`, `posture_archetypes`, `posture_aliases`, `strategic_profiles`, `ripple_rules`, `chokepoint_cascades`.

- `OffMapPowerDef(id, name_key, summary_key, anchor_actor, member_actors, v10_promotes_to)` — every listed `country:*` must match the node's `offmap_power_group`. Only the `9` anchor powers (`USA`, `CHN`, `RUS`, `IND`, `DEU`, `FRA`, `GBR`, `JPN`, `BRA`) hold `promotion_tier: V02OffMapPower` (and `country:MEX` holds `MvpOnMap`); the other `15` `member_actors` (`CAN`, `ITA`, `ESP`, `POL`, `KOR`, `ARG`, `COL`, `CHL`, `PER`, `VEN`, `SAU`, `TUR`, `EGY`, `NGA`, `ZAF`) hold `promotion_tier: V10WorldOnMap`.
- `PromotionStage(stage_id, milestone, onmap_actors, offmap_groups, notes)`
- `DoctrineArchetype(posture, name_key, summary_key, response_curve, expansion_bias_bp, trade_priority_bp, alliance_loyalty_bp, deterrence_weight_bp, infrastructure_bias_bp, intervention_threshold_bp, nuclear_veto_bp, hysteresis_bonus_bp)`
- `PostureAlias(alias, canonical)`
- `StrategicProfile(actor, posture, promotion_tier, offmap_power_group, relevant_actor_cap, relevant_actors: [RelevantActor(actor, relation, salience_bp)], priorities)` — `len(relevant_actors) <= relevant_actor_cap <= 12` (ADR-008 `O(N * k)`).
- `RippleRule(edge_kind, ripple_decay_bp, max_hops, ai_alert_delta_bp)`
- `ChokepointCascade(chokepoint, reroute_to, trade_volume_shock_bp, energy_price_shock_bp, insurance_shock_bp, recovery_days)`

### 5.9 Localization (`data/lore/localization/{en,es}/<shard>.ron`)

```ron
( language: "en", entries: { "key": "Text", } )
```

**Parity contract:**
1. Every `*_key` value referenced by a non-localization lore file exists in both `en` and `es` with a non-empty string.
2. `en` key set == `es` key set, shard by shard.
3. No key is defined in two shards of the same language.
4. Orphan keys (defined, never referenced) are warnings.
5. `es` strings are natural Spanish; untranslated English is a review failure.

### 5.10 Manifest (`data/lore/schema_manifest.ron`)

Lists every `.ron` file under `data/lore/` by path relative to `data/lore/`, grouped by role. The manifest does not list itself. Every listed file must exist; every file on disk must be listed.

---

## 6. Fixed-Point Conventions

- Weights compose multiplicatively in bp: `combined = a * b / 10000` (integer division, round toward zero).
- Ripple at hop `h`: `delta_h = delta_0 * decay^h / 10000^h`, stop when `|delta_h| < 50 bp` or `h > max_hops`.
- Utility scores: considerations in `0..=10000`; any `0` vetoes the action; compensation factor per ADR-008 computed in `Fx64`.

## 7. Chokepoint Disruption Cascade

1. `DisruptChokepoint(id, severity_bp, duration_days)` marks the chokepoint disrupted.
2. Every `ChokepointExposure` edge into the node scales `trade_volume_shock_bp * severity_bp / 10000` onto the exposed actor.
3. `reroute_to` chokepoints receive congestion via `EventRipple` edges (`ripple_rules[EventRipple]`).
4. Exposed actors with `ai_alert_delta_bp` crossing their posture `intervention_threshold_bp` add the controller (`ChokepointControl` source) to their transient relevant-actor set for the duration.

Detailed causality design: [08-geopolitical-graph-and-ai-context.md](08-geopolitical-graph-and-ai-context.md).
