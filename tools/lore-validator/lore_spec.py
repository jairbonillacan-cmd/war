"""Shard specifications, enum whitelists, and schema contracts for validate_lore.py."""
from __future__ import annotations

REGIONAL_SHARDS = [
    "americas_north", "americas_south", "europe_west", "eurasia_east",
    "mena", "africa_sub", "east_asia_oceania", "south_se_asia",
]

DOCS = {
    "mexico": ["01-mexico-flagship-dossier.md"],
    "americas_north": ["02-north-america-caribbean-dossier.md"],
    "americas_south": ["03-south-america-dossier.md"],
    "europe_west": ["04-western-northern-europe-dossier.md"],
    "eurasia_east": ["05-eastern-europe-eurasia-dossier.md"],
    "mena": ["06a-mena-dossier.md"],
    "africa_sub": ["06b-sub-saharan-africa-dossier.md"],
    "east_asia_oceania": ["07a-east-asia-oceania-dossier.md"],
    "south_se_asia": ["07b-south-se-asia-dossier.md"],
    "global_core": ["README.md", "SCHEMA_SPEC.md", "08-geopolitical-graph-and-ai-context.md"],
}

WORKER_TO_SHARD = {
    "mexico-lead": "mexico", "graph-architect": "global_core",
    "americas-north": "americas_north", "americas-south": "americas_south",
    "europe-west": "europe_west", "eurasia-east": "eurasia_east", "mena-lead": "mena",
    "africa-sub": "africa_sub", "east-asia-oceania": "east_asia_oceania", "south-se-asia": "south_se_asia",
}
SHARD_TO_WORKER = {v: k for k, v in WORKER_TO_SHARD.items()}


def shard_files(shard: str) -> list[str]:
    """Owned data/lore files (relative to data/lore/) per shard."""
    if shard == "mexico":
        return [
            "situations/mexico_situations.ron", "events/mexico_flagship.ron",
            "decisions/mexico_decisions.ron", "news/mexico_news.ron",
            "graph/nodes_countries_mexico_blocs.ron", "graph/edges_mexico.ron",
            "localization/en/mexico.ron", "localization/es/mexico.ron",
        ]
    if shard == "global_core":
        return [
            "schema_manifest.ron", "eras/eras_extended.ron", "situations/global_situations.ron",
            "news/global_news.ron", "graph/nodes_global_orgs_chokepoints.ron",
            "graph/edges_global_cross_regional.ron", "graph/ai_strategic_context.ron",
            "localization/en/global_core.ron", "localization/es/global_core.ron",
        ]
    if shard in REGIONAL_SHARDS:
        s = shard
        return [
            f"situations/regional_situations_{s}.ron", f"events/{s}.ron",
            f"decisions/{s}_decisions.ron", f"news/{s}_news.ron",
            f"graph/nodes_countries_{s}.ron", f"graph/edges_{s}.ron",
            f"localization/en/{s}.ron", f"localization/es/{s}.ron",
        ]
    raise KeyError(shard)


ALL_SHARDS = ["mexico", *REGIONAL_SHARDS, "global_core"]

# Content quotas from coordinator briefs: situations, events, decisions, news, nodes, edges, chains.
QUOTAS = {
    "mexico": (6, 36, 14, 24, 41, 60, 6),
    "americas_north": (5, 22, 10, 16, 23, 50, 2),
    "americas_south": (5, 20, 10, 14, 12, 45, 2),
    "europe_west": (6, 24, 10, 16, 22, 55, 2),
    "eurasia_east": (6, 24, 10, 16, 29, 55, 2),
    "mena": (6, 22, 10, 16, 23, 55, 2),
    "africa_sub": (5, 20, 10, 14, 48, 55, 2),
    "east_asia_oceania": (6, 22, 10, 16, 20, 55, 2),
    "south_se_asia": (5, 22, 10, 16, 19, 55, 2),
    "global_core": (10, 0, 0, 16, 46, 70, 0),
}

# Enum whitelists: union of coordinator briefs (#1-#9), graph-architect #13, coordinator #14.
ENUMS = {
    "NodeKind": {"Country", "RegionalBloc", "SubnationalState", "InternationalOrg", "Chokepoint", "ResourceCorridor"},
    "PromotionTier": {"MvpOnMap", "V02OffMapPower", "V10WorldOnMap", "GlobalSystemic"},
    "AiPosture": {
        "HegemonicGuarantor", "RevisionistChallenger", "PragmaticBalancer", "MercantileTrader",
        "RegionalHegemon", "NonAlignedHedger", "FrontlineDefender", "ResourceRentier",
        "FortressIsolationist", "FragileSurvivor",
    },
    "EdgeKind": {
        "Alliance", "DiplomaticAlignment", "Rivalry", "TerritorialDispute", "Membership",
        "TradeDependency", "EnergyDependency", "SemiconductorDependency", "FoodDependency",
        "CriticalMineralDependency", "ArmsSupply", "FinancialExposure", "MigrationCorridor",
        "ChokepointExposure", "ChokepointControl", "ProxySupport", "InfrastructureLink", "EraTransition",
        "CulturalHistoricalTie", "SanctionsPressure", "InstitutionalMembership", "EventRipple",
        "SupplyChainDependency", "ProxyConflict",
    },
    "Direction": {"Bidirectional", "Directed"},
    "HistoricalStatus": {"VerifiedHistorical", "Projected"},
    "Scope": {"World", "Regional", "National", "Subnational", "Global"},
    "Severity": {"Flash", "Major", "Routine", "Urgent", "Bulletin", "Feature"},
    "Category": {"Political", "Military", "Economic", "Infrastructure", "Disaster", "Diplomatic", "Technology", "Social"},
}

# (struct type, field) -> enum name
ENUM_FIELDS = {
    ("GraphNode", "kind"): "NodeKind",
    ("GraphNode", "promotion_tier"): "PromotionTier",
    ("GraphNode", "ai_posture"): "AiPosture",
    ("GraphEdge", "kind"): "EdgeKind",
    ("GraphEdge", "direction"): "Direction",
    ("EdgeDelta", "relation"): "EdgeKind",
    ("SituationDef", "scope"): "Scope",
    ("NewsDispatchDef", "scope"): "Scope",
    ("NewsDispatchDef", "severity"): "Severity",
    ("EventDef", "category"): "Category",
    ("DecisionDef", "category"): "Category",
}

REQUIRED_FIELDS = {
    "SituationDef": "id title_key desc_key era_keys scope historical_status reference_year reference_date verification_note primary_actors trigger monthly_progress_bp max_progress_bp monthly_effects milestones resolutions",
    "SituationMilestone": "threshold_bp label_key trigger_event_id news_dispatch_id",
    "SituationResolution": "id label_key trigger effects graph_edge_deltas",
    "EdgeDelta": "source target relation delta_bp",
    "EventDef": "id title_key desc_key era_key category historical_status reference_year reference_date verification_note actor_tags cooldown_days weight is_chain_followup news_dispatch_id trigger options",
    "EventOption": "id label_key ai_weight_bp effects graph_ripples",
    "DecisionDef": "id title_key desc_key era_keys category historical_status reference_year verification_note actor_tags cost_pp cost_money cost_material cooldown_days ai_utility_base_bp trigger effects news_dispatch_id",
    "NewsDispatchDef": "id scope severity era_key historical_status reference_year reference_date verification_note headline_key body_key flavor_response_key origin_actor affected_actors trigger_source",
    "GraphNode": "id kind iso_a3 world_key region_key promotion_tier offmap_power_group name_key summary_key strategic_tags base_power_bp ai_posture era_profiles",
    "EraSnapshot": "era_key alignment_tag stability_bp economic_weight_bp military_weight_bp",
    "GraphEdge": "id source target kind direction weight_bp era_start era_end historical_status trigger_event_id rationale_key verification_note",
}
REQUIRED_FIELDS = {k: v.split() for k, v in REQUIRED_FIELDS.items()}

# Parent list field -> inferred struct type when a struct is anonymous.
FIELD_TO_TYPE = {
    "situations": "SituationDef", "milestones": "SituationMilestone", "resolutions": "SituationResolution",
    "graph_edge_deltas": "EdgeDelta", "events": "EventDef", "options": "EventOption",
    "decisions": "DecisionDef", "dispatches": "NewsDispatchDef", "nodes": "GraphNode",
    "era_profiles": "EraSnapshot", "edges": "GraphEdge",
}

TOP_LIST_TO_TYPE = {
    "situations": "SituationDef", "events": "EventDef", "decisions": "DecisionDef",
    "dispatches": "NewsDispatchDef", "nodes": "GraphNode", "edges": "GraphEdge",
}

L10N_KEY_FIELDS = {
    "title_key", "desc_key", "label_key", "headline_key", "body_key", "flavor_response_key",
    "name_key", "summary_key", "rationale_key", "description_key", "tooltip_key", "short_name_key",
}
NON_L10N_KEY_FIELDS = {"era_key", "region_key", "world_key", "continent_key", "trait_key"}

ERA_FIELDS = {"era_key", "era_keys", "era_start", "era_end", "era", "eras", "from_era", "to_era", "era_from", "era_to"}

ACTOR_FIELDS = {
    "actor", "actor_id", "actors", "relevant_actor", "relevant_actors", "origin_actor",
    "affected_actors", "actor_tags", "primary_actors", "source", "target", "node_id",
    "target_actor", "source_actor", "power_id", "offmap_power", "offmap_id", "member_nodes",
}

NONNEG_BP = {
    "weight_bp", "stability_bp", "base_power_bp", "ai_weight_bp", "economic_weight_bp",
    "military_weight_bp", "max_progress_bp", "threshold_bp", "ai_utility_base_bp",
    "expansion_bias_bp", "trade_priority_bp", "alliance_loyalty_bp", "deterrence_weight_bp",
    "infrastructure_bias_bp", "intervention_threshold_bp", "nuclear_veto_bp", "hysteresis_bonus_bp",
    "ripple_decay_bp", "decay_bp",
}
NONNEG_INT = {
    "cooldown_days", "weight", "cost_pp", "cost_money", "cost_material", "max_hops",
    "reference_year", "delay_days", "duration_days", "recovery_days", "day_index", "start_day_index",
}
# Multiplier-style *_bp fields may legitimately exceed 100% (e.g. research_cost_scale_bp: 25000).
SCALE_BP_SUFFIXES = ("_scale_bp", "_multiplier_bp")
BP_LIMIT = 10000
SCALE_BP_LIMIT = 100000

# Opcode whitelists (graph-architect #16, SCHEMA_SPEC.md sections 3-4).
TRIGGER_OPS = set("""AllOf AnyOf Not Always HasFlag HasGlobalFlag HasCapability IsActor EraIs EraAtLeast
 DateAtLeast ControlsState TreasuryAtLeast StabilityBelow StabilityBelowBp StabilityAtLeast AtWar AtWarWith
 WorldTensionAtLeast ChokepointDisrupted EdgeWeightAtLeast SituationProgressAtLeast""".split())
EFFECT_OPS = set("""SetFlag ClearFlag SetGlobalFlag ClearGlobalFlag AddMoney AddMaterial AddManpower
 AddPoliticalPower AddStability AddTension AddStateInfra ScheduleEvent StartSituation EndSituation
 AddSituationProgress AddGlobalModifier DisruptChokepoint ShiftEdge UnlockCapability""".split())
RIPPLE_OPS = {"EdgeDelta", "GraphRipple"}
TRIGGER_FIELDS = {"trigger", "triggers"}
EFFECT_FIELDS = {"effects", "monthly_effects"}
RIPPLE_FIELDS = {"graph_ripples", "graph_edge_deltas"}
# Positional bp arguments: opcode -> (min, max)
BP_OPS = {
    "AddStability": (-BP_LIMIT, BP_LIMIT), "AddTension": (-BP_LIMIT, BP_LIMIT),
    "StabilityBelow": (0, BP_LIMIT), "StabilityBelowBp": (0, BP_LIMIT), "StabilityAtLeast": (0, BP_LIMIT),
    "WorldTensionAtLeast": (0, BP_LIMIT),
}
EDGE_KIND_ARGS = {("EdgeWeightAtLeast", "kind"), ("ShiftEdge", "relation"), ("GraphRipple", "edge_kind")}

NODE_PREFIX_KIND = {
    "country": {"Country"}, "bloc": {"RegionalBloc"}, "state": {"SubnationalState"},
    "org": {"InternationalOrg"}, "chokepoint": {"Chokepoint"}, "corridor": {"ResourceCorridor"},
}
