//! Deterministic loader for `data/lore/graph/edges_mexico.ron` and
//! `data/lore/graph/ai_strategic_context.ron` (`T-19` & `T-21`, ADR-007/008).

use crate::KuroDataError;
use serde::{Deserialize, Serialize};

/// Geopolitical edge category from `data/lore/graph/edges_*.ron`.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LoreEdgeKind {
    Alliance,
    Rivalry,
    TerritorialDispute,
    InfrastructureLink,
    TradeDependency,
    EnergyDependency,
    MigrationCorridor,
    DiplomaticAlignment,
    ArmsSupply,
    SupplyChainDependency,
    FinancialExposure,
    ChokepointControl,
    ChokepointExposure,
    Membership,
    ProxySupport,
    #[serde(other)]
    Other,
}

impl LoreEdgeKind {
    /// Converts a geopolitical graph edge into an initial bilateral relation delta (`-40..=+40`).
    pub fn initial_relation_delta(self, weight_bp: u16) -> i16 {
        let w = i32::from(weight_bp.min(10_000));
        let delta = match self {
            Self::Rivalry | Self::TerritorialDispute | Self::ProxySupport => -(w / 200),
            Self::Alliance | Self::DiplomaticAlignment | Self::ArmsSupply => w / 250,
            Self::InfrastructureLink
            | Self::TradeDependency
            | Self::EnergyDependency
            | Self::SupplyChainDependency
            | Self::MigrationCorridor
            | Self::Membership => w / 350,
            Self::FinancialExposure
            | Self::ChokepointControl
            | Self::ChokepointExposure
            | Self::Other => 0,
        };
        delta.clamp(-40, 40) as i16
    }
}

/// Canonical geopolitical edge parsed from `data/lore/graph/edges_mexico.ron`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub kind: LoreEdgeKind,
    pub weight_bp: u16,
}

#[derive(Deserialize)]
struct EdgeShardFile {
    edges: Vec<GraphEdge>,
}

/// Canonical Dave Mark AI Doctrine Posture (`SCHEMA_SPEC.md §2`).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum AiPosture {
    HegemonicGuarantor,
    RevisionistChallenger,
    #[default]
    PragmaticBalancer,
    MercantileTrader,
    RegionalHegemon,
    NonAlignedHedger,
    FrontlineDefender,
    ResourceRentier,
    FortressIsolationist,
    FragileSurvivor,
    #[serde(other)]
    NonActor,
}

/// Dave Mark IAUS response curve (`ADR-008`, `SCHEMA_SPEC.md §2`).
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum ResponseCurve {
    #[default]
    Linear,
    Quadratic,
    SquareRoot,
    Step,
}

/// Base integer weights & hysteresis for one AI doctrine posture (`ai_strategic_context.ron`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DoctrineArchetype {
    pub posture: AiPosture,
    pub response_curve: ResponseCurve,
    pub expansion_bias_bp: u16,
    pub trade_priority_bp: u16,
    pub alliance_loyalty_bp: u16,
    pub deterrence_weight_bp: u16,
    pub infrastructure_bias_bp: u16,
    pub intervention_threshold_bp: u16,
    pub nuclear_veto_bp: u16,
    pub hysteresis_bonus_bp: u16,
}

impl Default for DoctrineArchetype {
    fn default() -> Self {
        Self {
            posture: AiPosture::PragmaticBalancer,
            response_curve: ResponseCurve::Linear,
            expansion_bias_bp: 4_500,
            trade_priority_bp: 7_500,
            alliance_loyalty_bp: 7_000,
            deterrence_weight_bp: 7_200,
            infrastructure_bias_bp: 7_500,
            intervention_threshold_bp: 6_000,
            nuclear_veto_bp: 9_600,
            hysteresis_bonus_bp: 1_200,
        }
    }
}

/// Bounded `O(N * k)` relevant actor link (`k <= 8`) for one nation (`ADR-008`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelevantActor {
    pub actor: String,
    pub relation: LoreEdgeKind,
    pub salience_bp: u16,
}

/// Geopolitical AI Strategic Profile for one nation/bloc (`ai_strategic_context.ron`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StrategicProfile {
    pub actor: String,
    pub posture: AiPosture,
    pub relevant_actor_cap: u8,
    #[serde(default)]
    pub relevant_actors: Vec<RelevantActor>,
    #[serde(default)]
    pub priorities: Vec<String>,
}

/// Off-Map External Market parameters parsed from `data/lore/graph/ai_strategic_context.ron` (`ADR-007`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExternalMarketConfig {
    pub market_id: String,
    pub base_liquidity_bp: u16,
    pub arms_price_spread_bp: u16,
    pub material_price_spread_bp: u16,
}

impl Default for ExternalMarketConfig {
    fn default() -> Self {
        Self {
            market_id: "v01_external_market".to_string(),
            base_liquidity_bp: 8_500,
            arms_price_spread_bp: 1_200,
            material_price_spread_bp: 900,
        }
    }
}

/// Complete parsed AI Strategic Context (`ExternalMarketConfig` + `DoctrineArchetype`s + `StrategicProfile`s).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct AiStrategicContext {
    pub v01_external_market: ExternalMarketConfig,
    #[serde(default)]
    pub posture_archetypes: Vec<DoctrineArchetype>,
    #[serde(default)]
    pub strategic_profiles: Vec<StrategicProfile>,
}

impl AiStrategicContext {
    pub fn profile_for_bloc(&self, bloc_key: &str) -> Option<&StrategicProfile> {
        self.strategic_profiles
            .iter()
            .find(|p| p.actor.strip_prefix("bloc:").is_some_and(|k| k == bloc_key))
    }

    pub fn archetype_for(&self, posture: AiPosture) -> DoctrineArchetype {
        self.posture_archetypes
            .iter()
            .find(|a| a.posture == posture)
            .cloned()
            .unwrap_or_default()
    }
}

/// Parses `data/lore/graph/edges_mexico.ron` into deterministic `GraphEdge` entries.
pub fn parse_mexico_graph_edges_str(
    path: &str,
    src: &str,
) -> Result<Vec<GraphEdge>, KuroDataError> {
    let parsed: EdgeShardFile = ron::from_str(src).map_err(|e| KuroDataError::RonParse {
        path: path.to_string(),
        line: e.span.start.line,
        col: e.span.start.col,
        message: e.code.to_string(),
    })?;
    Ok(parsed.edges)
}

/// Parses `v01_external_market`, `posture_archetypes`, and `strategic_profiles` from `ai_strategic_context.ron`.
pub fn parse_ai_strategic_context_str(
    path: &str,
    src: &str,
) -> Result<AiStrategicContext, KuroDataError> {
    ron::from_str(src).map_err(|e| KuroDataError::RonParse {
        path: path.to_string(),
        line: e.span.start.line,
        col: e.span.start.col,
        message: e.code.to_string(),
    })
}

/// Convenience helper returning `ExternalMarketConfig` from `ai_strategic_context.ron`.
pub fn parse_external_market_str(
    path: &str,
    src: &str,
) -> Result<ExternalMarketConfig, KuroDataError> {
    Ok(parse_ai_strategic_context_str(path, src)?.v01_external_market)
}
